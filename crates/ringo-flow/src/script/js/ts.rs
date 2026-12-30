//! TypeScript support by type stripping: erasable syntax (annotations, interfaces,
//! `type`, `as`, generics, `import type`) is blanked out and the rest runs as JS.
//! Nothing is type-checked here — that's `tsc --noEmit` against `ringo-flow.d.ts`.
//! Stripping is fixed-width, so line and column numbers in errors still point
//! into the `.ts` source without source maps.

use std::borrow::Cow;
use std::path::Path;

use anyhow::{Result, bail};
use swc_next_allocator::Allocator;
use swc_next_ecma_ast::{Lang, SourceType, Span};
use swc_next_ecma_parser::{CommentMode, NoTokenParserConfig, Options, Parser};
use swc_next_type_strip::strip_types;

/// File extensions treated as scenarios: plain JS and type-stripped TS.
pub(super) const SCENARIO_EXTENSIONS: [&str; 2] = ["js", "ts"];

/// Declaration files (`ringo-flow.d.ts` often sits next to scenarios for the
/// editor) are types only, never scenarios.
pub(super) fn is_scenario(path: &Path) -> bool {
    !is_declaration(path)
        && path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| SCENARIO_EXTENSIONS.contains(&e))
}

/// Declaration files are types for `tsc` and the editor; running one would
/// silently pass as an empty scenario, so naming one explicitly is an error.
pub(super) fn reject_declaration(path: &Path) -> Result<()> {
    if is_declaration(path) {
        bail!(
            "{}: a .d.ts declaration file holds types only and can't run as a scenario",
            path.display()
        );
    }
    Ok(())
}

fn is_declaration(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.ends_with(".d.ts"))
}

pub(super) fn is_typescript(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "ts")
}

/// The source as QuickJS should see it: unchanged for JS, type-stripped for TS.
pub(super) fn to_js<'a>(path: &Path, source: &'a str) -> Result<Cow<'a, str>> {
    if !is_typescript(path) {
        return Ok(Cow::Borrowed(source));
    }
    let allocator = Allocator::default();
    let options = Options {
        source_type: SourceType::Module,
        lang: Lang::Ts,
        // Required by `strip_types` so parenthesised type assertions erase cleanly.
        preserve_parens: true,
        comments: CommentMode::None,
        ..Options::default()
    };
    let parsed = Parser::init(&allocator, source, options, NoTokenParserConfig).parse();
    if let Some(d) = parsed.diagnostics.first() {
        bail!("{}: {}", location(path, source, d.span), d.message);
    }
    let stripped = strip_types(&parsed.ast);
    if let Some(unsupported) = stripped.unsupported_syntax {
        bail!(
            "{}: {} (only erasable TypeScript syntax is supported — see `erasableSyntaxOnly`)",
            location(path, source, unsupported.span),
            unsupported.kind.message()
        );
    }
    Ok(Cow::Owned(stripped.code.into_owned()))
}

/// `path:line:col` for a span start (1-based). Span offsets are UTF-8 bytes;
/// columns count UTF-16 units, like editors and QuickJS stack traces do.
fn location(path: &Path, source: &str, span: Span) -> String {
    let mut line = 1;
    let mut col = 1;
    for (byte, ch) in source.char_indices() {
        if byte >= span.start as usize {
            break;
        }
        if ch == '\n' {
            line += 1;
            col = 1;
        } else {
            col += ch.len_utf16();
        }
    }
    format!("{}:{line}:{col}", path.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_passes_through_untouched() {
        let src = "const a: number = 1;";
        assert!(matches!(to_js(Path::new("a.js"), src).unwrap(), Cow::Borrowed(s) if s == src));
    }

    #[test]
    fn ts_types_are_blanked_keeping_layout() {
        let src = "interface O { t: string }\nconst n: number = 3;\nexport const f = (v: string): string => v as string;\n";
        let js = to_js(Path::new("a.ts"), src).unwrap();
        assert_eq!(js.lines().count(), src.lines().count());
        assert_eq!(js.encode_utf16().count(), src.encode_utf16().count());
        assert!(!js.contains("interface"));
        assert!(!js.contains(": number"));
        assert!(js.contains("const n"));
        assert!(js.contains("=> v"));
    }

    #[test]
    fn non_erasable_syntax_is_rejected_with_location() {
        let err = to_js(Path::new("s.ts"), "const a = 1;\nenum Color { Red }\n")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("s.ts:2:1: "), "{err}");
        assert!(err.contains("enum"), "{err}");
        assert!(err.contains("erasableSyntaxOnly"), "{err}");
    }

    #[test]
    fn location_counts_utf8_spans_past_non_ascii() {
        // "ä" is 2 bytes / 1 UTF-16 unit, "📞" 4 bytes / 2 units.
        let err = to_js(Path::new("s.ts"), "const s = \"ä📞\"; enum E { A }\n")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("s.ts:1:18: "), "{err}");
        let err = to_js(Path::new("s.ts"), "// äää\nconst a: = 1;\n")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("s.ts:2:"), "{err}");
    }

    #[test]
    fn parse_errors_carry_location() {
        let err = to_js(Path::new("s.ts"), "const a: = 1;\n")
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("s.ts:1:"), "{err}");
    }

    #[test]
    fn scenario_extensions() {
        assert!(is_scenario(Path::new("a.js")));
        assert!(is_scenario(Path::new("a.ts")));
        assert!(!is_scenario(Path::new("ringo-flow.d.ts")));
        assert!(!is_scenario(Path::new("a.d.rhai")));
        assert!(!is_scenario(Path::new("a")));
    }
}
