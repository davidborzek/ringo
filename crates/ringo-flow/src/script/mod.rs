//! Scripting frontends over the neutral [`crate::engine`]. The QuickJS-backed `js`
//! frontend is the only one. A new language implements
//! [`crate::engine::ScriptHost`] and gets its own submodule here, reusing the same
//! engine, verbs, assertions and runner.

pub(crate) mod dotenv;
pub mod js;

use crate::engine::Filters;
use crate::runtime::Output;
use anyhow::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Which scripting frontend to use. Only `Js` exists; the `--lang` flag stays so
/// existing `definitions --lang js` invocations keep working.
#[derive(Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum Lang {
    #[default]
    Js,
}

/// Whether `path` names a Rhai scenario.
pub(crate) fn is_rhai(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "rhai")
}

/// Fail for a `.rhai` path with a pointer to the migration guide.
pub(crate) fn reject_rhai(path: &Path) -> Result<()> {
    if is_rhai(path) {
        anyhow::bail!(
            "{}: Rhai scenarios are no longer supported (removed in ringo-flow 0.15.0) \
             — port them to JavaScript: https://davidborzek.github.io/ringo/ringo-flow/rhai.html",
            path.display()
        );
    }
    Ok(())
}

/// Write the editor definition file for the selected frontend: the JS `.d.ts`,
/// derived from the `#[ts_global]`/`#[ts_export]`/`#[derive(Ts…)]` compile-time
/// metadata.
pub fn write_definitions(lang: Lang, out: &Path) -> Result<()> {
    match lang {
        Lang::Js => self::js::write_definitions(out),
    }
}

/// Scenario names for `--scenario` completion (empty for anything but a `.js` file).
pub fn scenario_names(path: &Path) -> Vec<String> {
    self::js::scenario_names(path)
}

/// Syntax-check a scenario file with the selected frontend.
pub fn check(lang: Lang, file: &Path) -> Result<()> {
    match lang {
        Lang::Js => self::js::check(file),
    }
}

/// Dispatch `run` to the selected frontend (`--set` overrides, `--env-file` layering).
pub fn run(
    lang: Lang,
    paths: &[PathBuf],
    output: Output,
    overrides: HashMap<String, String>,
    filters: Filters,
    env_files: &[PathBuf],
) -> Result<()> {
    match lang {
        Lang::Js => self::js::run(paths, output, overrides, filters, env_files),
    }
}
