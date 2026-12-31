//! QuickJS (`rquickjs`) scripting frontend: compiles `.js`/`.ts` scenarios and drives
//! them through the neutral [`crate::engine`] via [`JsHost`](host::JsHost). The
//! whole script runs on a `spawn_blocking` thread (verbs `block_on`); QuickJS is
//! single-threaded/sync, which fits exactly. A minimal spike — see the crate-level
//! spike notes — covering enough of the DSL for one real scenario.

mod bindings;
mod convert;
mod dsl;
mod host;
mod ts;
mod tsgen;

/// Banner prepended to the generated `.d.ts`, explaining where it comes from.
const DTS_HEADER: &str = "\
// Type definitions for the ringo-flow scenario DSL (JS/TS frontend).
// GENERATED — do not edit. Interface methods + globals are derived from the Rust
// binding signatures (#[ts_export] / #[ts_global]); data-shape types from
// #[derive(TsInterface|TsEnum)] / declare!. Regenerate with
// `ringo-flow definitions --lang js`.";

/// Render and write the `.d.ts` for the JS frontend, derived from the bindings'
/// compile-time metadata (collected via `inventory`).
pub fn write_definitions(out: &std::path::Path) -> Result<()> {
    let dts = tsgen::dts(&tsgen::Api::collect(), DTS_HEADER);
    std::fs::write(out, dts).with_context(|| format!("write {}", out.display()))?;
    Ok(())
}

use crate::engine::{self, Ctx};
use crate::runtime::Output;
use crate::runtime::report::{Human, Level, Reporter};
use crate::script::{is_rhai, reject_rhai};
use anyhow::{Context as _, Result, bail};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Built-in `until` timeout when no per-call argument sets one.
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

/// Names registered via `scenario("name", …)` in a `.js`/`.ts` file, for `--scenario`
/// shell completion (empty for any other extension). A lightweight regex scan — no
/// JS eval, so it never starts baresip.
pub fn scenario_names(path: &Path) -> Vec<String> {
    if !ts::is_scenario(path) {
        return Vec::new();
    }
    let Ok(src) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let re = regex::Regex::new(r#"\bscenario\s*\(\s*["']([^"']+)["']"#).expect("valid regex");
    re.captures_iter(&src).map(|c| c[1].to_string()).collect()
}

/// Syntax-check a `.js`/`.ts` scenario without running it (no baresip). Evals the
/// top-level against the full context: `scenario(...)` bodies are only registered
/// (not called), so a scenario file starts no agents. Reports parse/runtime
/// errors in the top-level pass.
pub fn check(path: &Path) -> Result<()> {
    reject_rhai(path)?;
    ts::reject_declaration(path)?;
    let src = read_scenario(path)?;
    let rt = tokio::runtime::Builder::new_current_thread().build()?;
    let reporter: Box<dyn Reporter + Send> = Box::new(Human::new(Level::Quiet));
    let ctx = Arc::new(Ctx::new(rt.handle().clone(), reporter, DEFAULT_TIMEOUT));
    let host = host::JsHost::new(
        ctx,
        src,
        path.display().to_string(),
        Arc::new(Mutex::new(HashMap::new())),
        HashMap::new(),
        base_dir(path),
    )?;
    let err = host.check_syntax().err();
    match err {
        None => {
            println!("{}: syntax ok", path.display());
            Ok(())
        }
        Some(e) => bail!("{e}"),
    }
}

/// Run `.js`/`.ts` scenario files. Each file is its own program (own runtime/context,
/// own scenarios), run in sequence with sessions reset between them. `overrides`
/// (`--set`) apply to every file; `env_files` (`--env-file`, later wins) plus a
/// per-file sibling `<stem>.env` feed `env(...)`.
pub fn run(
    paths: &[PathBuf],
    output: Output,
    overrides: HashMap<String, String>,
    filters: engine::Filters,
    env_files: &[PathBuf],
) -> Result<()> {
    let Collected {
        js: files,
        skipped_rhai,
    } = collect_files(paths)?;
    if let Some(warning) = skipped_rhai_warning(&skipped_rhai) {
        eprintln!("{warning}");
    }
    let shared_env = crate::script::dotenv::load_env_files(env_files)?;
    let programs: Vec<(String, _)> = files
        .into_iter()
        .map(|path| {
            let label = path.display().to_string();
            let label2 = label.clone();
            let overrides = overrides.clone();
            // Per-file env = shared `--env-file`s + sibling `<stem>.env` (latter wins).
            let mut env = shared_env.clone();
            let sibling = path.with_extension("env");
            let sibling = (sibling != path && sibling.is_file()).then_some(sibling);
            let build = move |ctx: Arc<Ctx>| -> Result<host::JsHost> {
                if let Some(sibling) = &sibling {
                    crate::script::dotenv::merge_dotenv(sibling, &mut env)?;
                }
                let source = read_scenario(&path)?;
                host::JsHost::new(
                    ctx,
                    source,
                    label2.clone(),
                    Arc::new(Mutex::new(env)),
                    overrides,
                    base_dir(&path),
                )
            };
            (label, build)
        })
        .collect();
    engine::run(programs, output, DEFAULT_TIMEOUT, filters)
}

/// The directory `import`/`loadEnv` paths resolve against: the scenario file's
/// parent, or `.` when it has none.
fn base_dir(path: &Path) -> PathBuf {
    path.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// A scenario's source as QuickJS runs it: `.ts` is type-stripped, the rest as-is.
fn read_scenario(path: &Path) -> Result<String> {
    let source =
        std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    Ok(ts::to_js(path, &source)?.into_owned())
}

/// What a set of CLI paths expands to.
struct Collected {
    /// The `.js`/`.ts` scenario files to run, sorted and deduplicated.
    js: Vec<PathBuf>,
    /// `.rhai` files found while walking directories; skipped, not run.
    skipped_rhai: Vec<PathBuf>,
}

/// Expand paths into `.js`/`.ts` files (a directory is walked recursively).
fn collect_files(paths: &[PathBuf]) -> Result<Collected> {
    let mut files = Vec::new();
    let mut skipped_rhai = Vec::new();
    for p in paths {
        if p.is_dir() {
            collect_dir(p, &mut files, &mut skipped_rhai)?;
        } else {
            reject_rhai(p)?;
            ts::reject_declaration(p)?;
            files.push(p.clone());
        }
    }
    files.sort();
    files.dedup();
    skipped_rhai.sort();
    if files.is_empty() {
        if let Some(first) = skipped_rhai.first() {
            reject_rhai(first)?;
        }
        bail!("no .js or .ts scenario files found");
    }
    Ok(Collected {
        js: files,
        skipped_rhai,
    })
}

fn collect_dir(dir: &Path, out: &mut Vec<PathBuf>, skipped_rhai: &mut Vec<PathBuf>) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_dir(&path, out, skipped_rhai)?;
        } else if ts::is_scenario(&path) {
            out.push(path);
        } else if is_rhai(&path) {
            skipped_rhai.push(path);
        }
    }
    Ok(())
}

/// The stderr warning for `.rhai` files skipped in a directory that also holds `.js`
/// scenarios; `None` when nothing was skipped.
fn skipped_rhai_warning(skipped: &[PathBuf]) -> Option<String> {
    if skipped.is_empty() {
        return None;
    }
    let list = skipped
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Some(format!(
        "warning: skipping Rhai scenarios (no longer supported): {list}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{ScenarioResult, ScriptHost, TopLevel};

    /// A unique temp dir for one test (no external tempfile dep).
    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ringo-js-{tag}-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn err_of(r: Result<Collected>) -> String {
        match r {
            Ok(_) => panic!("expected an error"),
            Err(e) => e.to_string(),
        }
    }

    #[test]
    fn collect_files_rejects_explicit_rhai_file() {
        let dir = temp_dir("explicit-rhai");
        let file = dir.join("x.rhai");
        std::fs::write(&file, "").unwrap();

        let err = err_of(collect_files(std::slice::from_ref(&file)));
        assert!(err.contains(&file.display().to_string()), "{err}");
        assert!(err.contains("removed in ringo-flow 0.15.0"), "{err}");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_files_rejects_dir_with_only_rhai_files() {
        let dir = temp_dir("only-rhai");
        std::fs::write(dir.join("a.rhai"), "").unwrap();

        let err = err_of(collect_files(std::slice::from_ref(&dir)));
        assert!(err.contains("a.rhai"), "{err}");
        assert!(err.contains("removed in ringo-flow 0.15.0"), "{err}");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_files_keeps_js_and_reports_skipped_rhai_in_mixed_dir() {
        let dir = temp_dir("mixed");
        std::fs::write(dir.join("a.js"), "").unwrap();
        std::fs::write(dir.join("b.rhai"), "").unwrap();

        let collected = collect_files(std::slice::from_ref(&dir)).unwrap();
        assert_eq!(collected.js, vec![dir.join("a.js")]);
        assert_eq!(collected.skipped_rhai, vec![dir.join("b.rhai")]);
        let warning = skipped_rhai_warning(&collected.skipped_rhai).unwrap();
        assert!(warning.contains("b.rhai"), "{warning}");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_dir_picks_up_ts_and_skips_declaration_files() {
        let dir = temp_dir("collect-ts");
        std::fs::write(dir.join("a.js"), "").unwrap();
        std::fs::write(dir.join("b.ts"), "").unwrap();
        // A `.d.ts` sitting next to the scenarios is editor types, not a scenario.
        std::fs::write(dir.join("ringo-flow.d.ts"), "").unwrap();

        let collected = collect_files(std::slice::from_ref(&dir)).unwrap();
        assert_eq!(collected.js, vec![dir.join("a.js"), dir.join("b.ts")]);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn collect_files_rejects_explicit_declaration_file() {
        let dir = temp_dir("collect-dts");
        let dts = dir.join("ringo-flow.d.ts");
        std::fs::write(&dts, "declare const x: number;").unwrap();

        let err = collect_files(std::slice::from_ref(&dts))
            .err()
            .expect("explicit .d.ts must be rejected")
            .to_string();
        assert!(err.contains("declaration file"), "{err}");
        let err = check(&dts).unwrap_err().to_string();
        assert!(err.contains("declaration file"), "{err}");

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn ts_entry_runs_sibling_helpers_ts_imported_via_js_specifier() {
        let dir = temp_dir("ts-import");
        std::fs::write(
            dir.join("helpers.ts"),
            "export const answer = (): number => 42;\n",
        )
        .unwrap();
        std::fs::write(
            dir.join("main.ts"),
            "import { answer } from \"./helpers.js\";\n\
             scenario(\"helpers import\", () => {\n\
               if (answer() !== 42) throw new Error(\"helpers.ts did not run\");\n\
             });\n",
        )
        .unwrap();

        // The full run path: type-stripped entry + FsResolver/FsLoader importing the
        // sibling `helpers.ts` through the tsc-style `./helpers.js` specifier.
        let entry = dir.join("main.ts");
        let rt = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let reporter: Box<dyn Reporter + Send> = Box::new(Human::new(Level::Quiet));
        let ctx = Arc::new(Ctx::new(rt.handle().clone(), reporter, DEFAULT_TIMEOUT));
        let mut host = host::JsHost::new(
            ctx,
            read_scenario(&entry).unwrap(),
            entry.display().to_string(),
            Arc::new(Mutex::new(HashMap::new())),
            HashMap::new(),
            base_dir(&entry),
        )
        .unwrap();
        match host.run_top_level() {
            TopLevel::Suite {
                scenarios,
                top_error,
            } => {
                assert!(top_error.is_none(), "top-level error: {top_error:?}");
                assert_eq!(scenarios.len(), 1);
            }
            other => panic!("expected Suite, got {other:?}"),
        }
        assert!(
            matches!(host.run_scenario("helpers import"), ScenarioResult::Passed),
            "scenario should pass — the imported helpers.ts actually ran"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn skipped_rhai_warning_is_none_without_skipped_files() {
        assert!(skipped_rhai_warning(&[]).is_none());
    }

    #[test]
    fn check_rejects_rhai_file() {
        let err = check(Path::new("x.rhai")).unwrap_err().to_string();
        assert!(err.contains("x.rhai"), "{err}");
        assert!(err.contains("removed in ringo-flow 0.15.0"), "{err}");
    }

    #[test]
    fn scenario_names_is_empty_for_rhai_file() {
        let dir = temp_dir("names-rhai");
        let file = dir.join("x.rhai");
        std::fs::write(&file, "scenario(\"a\", || {});").unwrap();

        assert!(scenario_names(&file).is_empty());

        std::fs::remove_dir_all(&dir).ok();
    }
}
