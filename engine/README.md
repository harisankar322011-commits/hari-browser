# HARI Engine (experimental)

HARI Engine is a new, experimental browser-engine project being developed alongside Hari Browser. It is **not** the current production renderer and is not wired into the Android app.

## Implemented experimental pipeline

### Core input boundary (`engine/core/`)
A dependency-free Rust library that checks source byte length, UTF-8 validity, and forbidden control characters.

### HTML tokenizer/tree parser (`engine/html/`)
Ignores a leading UTF-8 BOM, supports nested elements, basic end-tag unwinding, bounded implicit end-tag recovery for repeated list items, scope-aware `li`/`dt`/`dd` end tags, definition-list items, current-node heading starts, current-option recovery before option/optgroup starts, direct-table row starts with one implied `tbody`, direct table-section cell starts with one implied `tr`, current-cell/current-row closure, and paragraph/block boundaries, initial-LF suppression after `pre`, `textarea`, and `listing` starts, comments (including incorrect `--!>` terminators, abrupt empty-comment endings, and preserved `?` in processing-instruction-style bogus comments), doctypes with bounded missing-whitespace recovery before the name, quote-aware PUBLIC/SYSTEM identifier terminators, and a structured read-only DOCTYPE metadata accessor, common void elements, quoted/unquoted/boolean attributes, script/style/iframe raw text, plaintext content through end-of-file, and title/textarea RCDATA. It decodes numeric references and the complete bundled 2,231-spelling HTML5 named-reference table in text, attributes, and RCDATA, including legacy semicolonless names and multi-codepoint replacements. It bounds document bytes, node count, nesting depth, and attributes per element.

### HARI DOM model (`engine/dom/`)
An arena-backed tree with stable node IDs, controlled append/reparent/remove operations, parent/child consistency checks, cycle prevention, a small document lifecycle (`Building`, `Ready`, `Closed`), resource limits, and preservation of the HTML parser's selected compatibility mode. Node relationships are private; mutations go through `DomDocument`.

### CSS subset and block-flow layout (`engine/layout/`)
A bounded stylesheet parser supports type, universal, class, ID, compound, descendant, and child selectors (for example, `p.note`, `main p`, and `main > p`). Selector input is limited to 1 KiB and at most 16 compounds; selector identifiers and compound parts have additional limits. Comma-separated selector lists are supported up to 16 members. Attribute selectors support only presence (`[name]`) and exact-value (`[name=value]`) matching; quoted values may contain spaces and commas. Attribute names use HTML ASCII-case-insensitive lookup, while exact values are case-sensitive. Attribute selectors count toward class-level specificity. Operators such as `~=`, `|=`, `^=`, `# HARI Engine (experimental)

HARI Engine is a new, experimental browser-engine project being developed alongside Hari Browser. It is **not** the current production renderer and is not wired into the Android app.

## Implemented experimental pipeline

### Core input boundary (`engine/core/`)
A dependency-free Rust library that checks source byte length, UTF-8 validity, and forbidden control characters.

### HTML tokenizer/tree parser (`engine/html/`)
Ignores a leading UTF-8 BOM, supports nested elements, basic end-tag unwinding, bounded implicit end-tag recovery for repeated list items, scope-aware `li`/`dt`/`dd` end tags, definition-list items, current-node heading starts, current-option recovery before option/optgroup starts, direct-table row starts with one implied `tbody`, direct table-section cell starts with one implied `tr`, current-cell/current-row closure, and paragraph/block boundaries, initial-LF suppression after `pre`, `textarea`, and `listing` starts, comments (including incorrect `--!>` terminators, abrupt empty-comment endings, and preserved `?` in processing-instruction-style bogus comments), doctypes with bounded missing-whitespace recovery before the name, quote-aware PUBLIC/SYSTEM identifier terminators, and a structured read-only DOCTYPE metadata accessor, common void elements, quoted/unquoted/boolean attributes, script/style/iframe raw text, plaintext content through end-of-file, and title/textarea RCDATA. It decodes numeric references and the complete bundled 2,231-spelling HTML5 named-reference table in text, attributes, and RCDATA, including legacy semicolonless names and multi-codepoint replacements. It bounds document bytes, node count, nesting depth, and attributes per element.

### HARI DOM model (`engine/dom/`)
An arena-backed tree with stable node IDs, controlled append/reparent/remove operations, parent/child consistency checks, cycle prevention, a small document lifecycle (`Building`, `Ready`, `Closed`), resource limits, and preservation of the HTML parser's selected compatibility mode. Node relationships are private; mutations go through `DomDocument`.

### CSS subset and block-flow layout (`engine/layout/`)
, and `*=`, selector flags, and CSS escapes are unsupported and rejected. Pseudo-classes and sibling combinators remain unsupported. The supported declarations are `display: block|inline|none`, `width: Npx`, `height: Npx`, `margin: Npx`, `color`, and `background-color`. Colors are opaque and limited to `#RGB`, `#RRGGBB`, and a small set of named colors. The specificity-aware cascade applies supported rules; ID and class selectors use ASCII case-insensitive matching only when the document is in Quirks mode, while NoQuirks and LimitedQuirks remain case-sensitive. Class matching still compares complete ASCII-whitespace-delimited tokens. Text color inherits through the tree, while element background color does not. The layout pass computes deterministic rectangles using configurable fixed-width text metrics and a viewport width, with limited inline flow and sibling line wrapping. Basic user-agent defaults suppress visible boxes for `base`, `head`, `link`, `meta`, `script`, `style`, `template`, and `title`. Inline `<style>` blocks with an absent or `text/css` type are extracted in document order; caller-provided CSS is appended last. The combined stylesheet remains subject to the 256 KiB CSS budget. On the screen-surface prototype, style blocks without a `media` attribute are applied. Comma-separated media lists are supported up to 16 entries; bare `all` and `screen` entries match. The bounded query subset also supports one or both of `min-width: Npx` and `max-width: Npx` joined to `screen` or `all` with `and`, evaluated against the viewport width. Print entries, unknown features, malformed expressions, and media attributes over 1 KiB are skipped. Unknown properties and unsupported values are rejected rather than silently ignored. Stylesheet input is limited to 256 KiB, 128 rules, and 64 declarations per rule; inputs exceeding these budgets are rejected.

### Software paint surface (`engine/paint/`)
A CPU-based painter consumes HARI layout boxes and fills a bounded RGBA8888 off-screen surface. It paints opaque CSS background rectangles before child content and draws text using a tiny built-in 5×7 bitmap glyph set. End-to-end tests run the HTML → DOM → CSS/layout → paint pipeline and check rendered color pixels. The rasterizer is deterministic and has an explicit pixel budget.

## Current limitations

This is an early prototype, not an HTML Living Standard implementation or production browser DOM. The parser's malformed-markup recovery remains limited: current bounded recovery covers repeated list-item and definition-list-item starts, `li`/`dt`/`dd` end tags within the parser's list/general scope boundaries, heading starts when a heading is the current node, option/optgroup starts that close only a current option, direct `tr` starts when the current node is `table` that create one implied `tbody`, direct `td`/`th` starts when the current node is a `tbody`, `thead`, or `tfoot` directly under a `table` that create one implied `tr`, and current-cell/current-row closure for elements in a `table` → section → row hierarchy when the next cell/row starts. These closures do not search through intervening descendants. Common paragraph/block boundaries are also supported, including paragraph closure before `center`, `listing`, `plaintext`, and `summary` start tags. The plaintext tokenizer state consumes all remaining input literally; tree-construction behavior for plaintext inside table, select, template, foreign-content, and frameset contexts remains unsupported. The full HTML insertion-mode or scope algorithms are not implemented. The named-reference matching algorithm is HARI-owned and uses bundled HTML5 reference data. It does not execute JavaScript or fetch website resources. CSS support is a deliberately bounded subset rather than the complete CSS cascade or selector model; attribute matching currently supports only presence and exact-value selectors, without operator variants, CSS escapes, or case-insensitive flags; the only quirks-specific selector behavior currently implemented is ASCII case-insensitive ID/class matching in Quirks mode; text uses fixed-width metrics with simplified whitespace and line-breaking behavior, and inline layout is not standards-complete. The painter does not decode images, shape real fonts, anti-alias text, composite alpha, apply transforms, or account for device scale. The tiny bitmap font is only a test renderer.

Successful parsing or layout is not a content-safety or malware verdict. Never render untrusted documents in a privileged context based on these components alone.

## Next stages

1. **Expand browser conformance and hostile-input testing** — fuzzing, malformed markup, CSS edge cases, Unicode, resource-limit stress, and reference comparisons.
2. **Graphics improvements** — image decoding, real text metrics/font rasterization, clipping, alpha blending, and display scaling.
3. **JavaScript** — decide explicitly whether a maintained external runtime is required; disclose any reused runtime.
4. **Networking and storage** — origin model, TLS policy, cache/cookie isolation, safe redirects and downloads.
5. **Android integration** — a separate opt-in prototype behind an explicit feature boundary after the parser, layout, and paint work matures.

## HTML tree-construction conformance

`engine/html/tests/wpt_tree_construction.rs` runs a deterministic v1 comparator against 50 vendored Web Platform Tests tree-construction fixtures. The selected `.dat` payloads are pinned to WPT revision `b4cd3d853150fb8e704a56f0099d6fbff2b9550f` and retain BSD 3-Clause attribution in `engine/html/tests/fixtures/wpt/`.

The v1.2 harness reports exact-tree passes, controlled body-projection passes, unsupported tree-model cases by reason, and a separate summary of WPT error metadata. Expected `#errors` and `#new-errors` metadata no longer automatically suppress tree comparison: document-mode cases reach comparison whenever their tree shape is otherwise supported. The pinned corpus contains 1,280 cases with expected error metadata, including 253 `#new-errors` markers. The test requires at least 50 expected-error cases to reach tree comparison and preserves the original 66-pass v1 baseline. Expected-error tree mismatches and cases that fail before comparison are reported separately, are never counted as passes, and are constrained by a pinned first-audit baseline of 227 evaluation gaps. The parser does not currently emit HTML parse-error diagnostics, so diagnostic-code comparison remains unavailable and is reported separately. A matching tree is not counted as diagnostic conformance. The parser also implements a bounded direct-select subset: `caption`, `tbody`, `tfoot`, `thead`, `tr`, `td`, and `th` start tags are ignored only when `select` is the current node and no table ancestor is open. The WPT comparator enables only the seven pinned minimal cases with exactly this shape; all other select-containing cases remain explicitly unsupported so partial select handling is not presented as general conformance. The harness also enables only standalone plaintext cases with an optional doctype and optional empty paragraph prefix; complex plaintext tree contexts remain unsupported.

Its reference-tree parser and serializer preserve literal newlines in WPT text nodes, allowing exact comparisons for supported preformatted-text fixtures; unterminated multiline dumps are treated as invalid fixture data. It compares exact trees when authored `html`, `head`, and `body` wrappers are all present. It uses body-content projection only when none of those wrappers was authored and the reference `head` is empty. It never strips authored wrappers. Fragment parsing, scripting modes, foreign namespaces, template contents, processing instructions, and unsupported wrapper synthesis remain unsupported. HARI retains the original bounded raw DOCTYPE string in each node and exposes a read-only `Node::doctype_info()` view containing the ASCII-lowercase name, optional PUBLIC and SYSTEM identifiers, and the tokenizer's `force_quirks` flag. `DoctypeInfo::compatibility_mode()` classifies a present token as no-quirks, limited-quirks, or quirks using the WHATWG initial-insertion-mode legacy identifier rules. The `parse_document_with_mode` API now applies that classification to a normal document preamble: only the first DOCTYPE in the initial insertion mode is retained and selects the mode; leading comments and ASCII whitespace preserve DOCTYPE eligibility; non-whitespace text, a start tag, an end tag, or EOF without a DOCTYPE selects quirks mode; and later DOCTYPE tokens are ignored. ASCII whitespace in the initial and before-html preamble is not retained as a text node. The existing `parse_document` API remains available and returns only the tree. `DomDocument::from_html` preserves the selected mode through `DomDocument::compatibility_mode()`, and `compute_layout_with_mode` returns a `LayoutResult` containing the same mode alongside the unchanged layout tree. This is metadata propagation only: CSS cascade, box-model calculations, and layout geometry remain mode-neutral; quirks-specific rendering, iframe `srcdoc`, and the parser-cannot-change-mode flag are not implemented. The v1 WPT tree comparator still projects only the doctype name; parse-error diagnostics remain unimplemented. Mismatches in cases without expected error metadata fail the existing HARI Engine Core test workflow; expected-error evaluation gaps remain separately visible and bounded as described above. This is a conformance baseline, not a claim of complete HTML Living Standard support. The v1.2 comparator milestone changed test infrastructure only; the bounded direct-select parser behavior is documented separately above.

## Coverage-guided fuzzing

The separate `engine/fuzz/` package provides a `cargo-fuzz` target for the HTML parser. It uses a 16 KiB input ceiling and tighter node, depth, and per-element attribute budgets so fuzz runs stay bounded. Successful parses are traversed iteratively to check tree invariants. This is useful for finding crashes and invariant violations, but it is not a substitute for HTML conformance tests, long-running fuzz campaigns, or security review.

Install the tools with nightly Rust active, then run from the repository root:

```sh
cargo install cargo-fuzz --locked
cargo fuzz run --fuzz-dir=engine/fuzz html_parser -- -max_total_time=30 -max_len=16384
```

The `HARI Engine Fuzz Smoke` GitHub Actions workflow runs a bounded 30-second smoke test for engine changes and also supports scheduled and manual runs.

## Safety and compatibility rules

- The existing Android System WebView path remains the production path until the new engine passes compatibility, security, performance, and regression gates.
- Do not split `BrowserActivity.java` as part of this project.
- Do not edit, upload, or commit the private HARI Constitution.
- Do not weaken protected browser features to accommodate the prototype.
- Rust memory safety reduces some bug classes; it does not by itself make a browser secure.
- Every stage must have tests, documented limitations, and review before advancing.

## Local checks

From the repository root:

```sh
cargo fmt --manifest-path engine/core/Cargo.toml -- --check
cargo test --manifest-path engine/core/Cargo.toml
cargo clippy --manifest-path engine/core/Cargo.toml --all-targets -- -D warnings

cargo fmt --manifest-path engine/html/Cargo.toml -- --check
cargo test --manifest-path engine/html/Cargo.toml
cargo clippy --manifest-path engine/html/Cargo.toml --all-targets -- -D warnings

cargo fmt --manifest-path engine/dom/Cargo.toml -- --check
cargo test --manifest-path engine/dom/Cargo.toml
cargo clippy --manifest-path engine/dom/Cargo.toml --all-targets -- -D warnings

cargo fmt --manifest-path engine/layout/Cargo.toml -- --check
cargo test --manifest-path engine/layout/Cargo.toml
cargo clippy --manifest-path engine/layout/Cargo.toml --all-targets -- -D warnings

cargo fmt --manifest-path engine/paint/Cargo.toml -- --check
cargo test --manifest-path engine/paint/Cargo.toml
cargo clippy --manifest-path engine/paint/Cargo.toml --all-targets -- -D warnings
```

A dedicated GitHub Actions workflow runs these checks for engine changes. Android app build and tests remain separate from these engine checks.
