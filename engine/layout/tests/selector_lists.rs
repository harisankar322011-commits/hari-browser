//! Integration tests for comma-separated CSS selector lists in HARI Engine.

use hari_engine_dom::{DomDocument, DomLimits};
use hari_engine_layout::{BoxKind, LayoutBox, LayoutOptions, StyleSheet, compute_layout};

fn text_color(layout: &LayoutBox, target: &str) -> Option<[u8; 4]> {
    if let BoxKind::Text(value) = &layout.kind {
        if value == target {
            return layout.text_color;
        }
    }

    layout
        .children
        .iter()
        .find_map(|child| text_color(child, target))
}

fn render(source: &[u8], css: &str) -> LayoutBox {
    let document = DomDocument::from_html(source, &DomLimits::default()).unwrap();
    let stylesheet = StyleSheet::parse(css).unwrap();
    compute_layout(&document, &stylesheet, &LayoutOptions::default()).unwrap()
}

#[test]
fn selector_lists_apply_the_rule_to_each_matching_member() {
    let layout = render(
        b"<main><p>paragraph</p><span class='notice'>notice</span><div>untouched</div></main>",
        "p, .notice { color: red; }",
    );

    assert_eq!(text_color(&layout, "paragraph"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "notice"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "untouched"), None);
}

#[test]
fn selector_list_specificity_comes_from_a_member_that_matches() {
    let layout = render(
        b"<p class='notice'>target</p>",
        "#missing, p { color: red; } .notice { color: blue; }",
    );

    // The unmatched #missing selector must not raise the specificity of p.
    assert_eq!(text_color(&layout, "target"), Some([0, 0, 255, 255]));
}

#[test]
fn highest_specificity_matching_member_controls_the_rule_cascade() {
    let layout = render(
        b"<p id='target' class='notice'>target</p>",
        "p, #target { color: red; } p.notice { color: blue; }",
    );

    // Both list members match, so the matching ID selector wins over p.notice.
    assert_eq!(text_color(&layout, "target"), Some([255, 0, 0, 255]));
}

#[test]
fn selector_lists_reject_empty_members_and_excessive_member_counts() {
    for invalid in [", p", "p,", "p,, .notice"] {
        assert!(
            StyleSheet::parse(&format!("{invalid} {{ color: red; }}")).is_err(),
            "selector list should be rejected: {invalid}"
        );
    }

    let excessive = vec!["p"; 17].join(", ");
    assert!(
        StyleSheet::parse(&format!("{excessive} {{ color: red; }}")).is_err(),
        "selector lists above the member budget must be rejected"
    );
}
