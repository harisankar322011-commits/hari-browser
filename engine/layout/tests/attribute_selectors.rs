//! Integration tests for bounded CSS attribute selectors in HARI Engine.

use hari_engine_dom::{DomDocument, DomLimits};
use hari_engine_layout::{BoxKind, LayoutBox, LayoutOptions, StyleSheet, compute_layout};

fn text_color(layout: &LayoutBox, target: &str) -> Option<[u8; 4]> {
    if let BoxKind::Text(value) = &layout.kind
        && value == target
    {
        return layout.text_color;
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
fn attribute_presence_and_exact_unquoted_values_match() {
    let layout = render(
        b"<main><p disabled>present</p><p type='text'>plain</p><p type='email'>other</p></main>",
        "[disabled] { color: red; } [type=text] { color: blue; }",
    );
    assert_eq!(text_color(&layout, "present"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "plain"), Some([0, 0, 255, 255]));
    assert_eq!(text_color(&layout, "other"), None);
}

#[test]
fn quoted_attribute_values_preserve_spaces_and_commas() {
    let layout = render(
        b"<p data-label='hello, world'>target</p><p data-label='hello'>other</p>",
        "[data-label=\"hello, world\"] { color: green; }",
    );

    assert_eq!(text_color(&layout, "target"), Some([0, 128, 0, 255]));
    assert_eq!(text_color(&layout, "other"), None);
}

#[test]
fn attribute_value_matching_is_case_sensitive_and_attributes_count_as_class_specificity() {
    let layout = render(
        b"<p data-kind='Feature' class='target'>exact</p><p data-kind='feature' class='target'>different-case</p>",
        "p[data-kind='Feature'] { color: red; } .target { color: blue; }",
    );

    // Type + attribute specificity outranks a class selector for the exact match.
    assert_eq!(text_color(&layout, "exact"), Some([255, 0, 0, 255]));
    // The exact value comparison does not fold case; the later class rule applies.
    assert_eq!(
        text_color(&layout, "different-case"),
        Some([0, 0, 255, 255])
    );
}

#[test]
fn attribute_selectors_work_in_descendant_chains_and_selector_lists() {
    let layout = render(
        b"<main data-area='news'><p data-kind='feature'>selected</p><p>unselected</p></main><section><p data-kind='feature'>outside</p></section>",
        "main[data-area=news] > p[data-kind=feature], section.notice { color: purple; }",
    );

    assert_eq!(text_color(&layout, "selected"), Some([128, 0, 128, 255]));
    assert_eq!(text_color(&layout, "unselected"), None);
    assert_eq!(text_color(&layout, "outside"), None);
}

#[test]
fn unsupported_attribute_operators_and_malformed_selectors_are_rejected() {
    for invalid in [
        "p[disabled",
        "p[]",
        "p[data-kind~=feature]",
        "p[data-kind^=feature]",
        "p[data-kind|=feature]",
        "p[data-kind=]",
        "p[data-kind='unterminated]",
        "p[data-kind=feature i]",
    ] {
        assert!(
            StyleSheet::parse(&format!("{invalid} {{ color: red; }}")).is_err(),
            "unsupported or malformed selector should be rejected: {invalid}"
        );
    }
}

#[test]
fn attribute_names_and_values_obey_the_selector_identifier_budget() {
    let long_name = format!("[{}]", "a".repeat(129));
    assert!(StyleSheet::parse(&format!("{long_name} {{ color: red; }}")).is_err());

    let long_value = format!("[data-value=\"{}\"]", "a".repeat(129));
    assert!(StyleSheet::parse(&format!("{long_value} {{ color: red; }}")).is_err());
}
