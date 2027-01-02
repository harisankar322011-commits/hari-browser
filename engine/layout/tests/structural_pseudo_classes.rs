//! Integration tests for bounded CSS structural pseudo-classes in HARI Engine.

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
fn first_child_matches_first_element_child_ignoring_text_nodes() {
    let layout = render(
        b"<div>text before<p>first</p>text between<p>second</p></div>",
        "p:first-child { color: red; }",
    );

    assert_eq!(text_color(&layout, "first"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "second"), None);
}

#[test]
fn last_child_matches_last_element_child_ignoring_text_nodes() {
    let layout = render(
        b"<div><p>first</p>text between<p>last</p>text after</div>",
        "p:last-child { color: blue; }",
    );

    assert_eq!(text_color(&layout, "first"), None);
    assert_eq!(text_color(&layout, "last"), Some([0, 0, 255, 255]));
}

#[test]
fn only_child_matches_when_exactly_one_element_sibling_exists() {
    let layout = render(
        b"<div><p>solo</p></div><div><p>first</p><p>second</p></div><div>text only</div>",
        "p:only-child { color: green; }",
    );

    assert_eq!(text_color(&layout, "solo"), Some([0, 128, 0, 255]));
    assert_eq!(text_color(&layout, "first"), None);
    assert_eq!(text_color(&layout, "second"), None);
}

#[test]
fn only_child_ignores_non_element_siblings() {
    let layout = render(
        b"<div>text<!-- comment --><p>solo</p>more text</div>",
        "p:only-child { color: red; }",
    );

    assert_eq!(text_color(&layout, "solo"), Some([255, 0, 0, 255]));
}

#[test]
fn structural_pseudo_classes_handle_nested_elements_independently() {
    // Use background-color (non-inherited) so a matched ancestor's style
    // does not mask nested element results through color inheritance.
    let layout = render(
        b"<div><p>outer<span>a</span><span>b</span></p><p>last</p></div>",
        "p:first-child { background-color: red; } span:last-child { background-color: blue; }",
    );

    // Collect background colors of all elements of a given tag, in document order.
    fn backgrounds_of_tag(layout: &LayoutBox, tag: &str, out: &mut Vec<Option<[u8; 4]>>) {
        if matches!(&layout.kind, BoxKind::Element { tag_name } if tag_name == tag) {
            out.push(layout.background_color);
        }
        for child in &layout.children {
            backgrounds_of_tag(child, tag, out);
        }
    }

    let mut p_backgrounds = Vec::new();
    backgrounds_of_tag(&layout, "p", &mut p_backgrounds);
    assert_eq!(
        p_backgrounds,
        vec![Some([255, 0, 0, 255]), None],
        "first p should have red background, second p should have none"
    );

    let mut span_backgrounds = Vec::new();
    backgrounds_of_tag(&layout, "span", &mut span_backgrounds);
    assert_eq!(
        span_backgrounds,
        vec![None, Some([0, 0, 255, 255])],
        "first span should have no background, last span should have blue background"
    );
}

#[test]
fn pseudo_classes_compose_with_type_class_id_and_attribute_selectors() {
    let layout = render(
        b"<main><p class='notice' id='first-p' data-kind='a'>first</p><p class='notice' data-kind='b'>second</p></main>",
        "p.notice:first-child { color: red; } #first-p:last-child { color: blue; } p[data-kind=b]:last-child { color: green; }",
    );

    assert_eq!(text_color(&layout, "first"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "second"), Some([0, 128, 0, 255]));
}

#[test]
fn pseudo_classes_work_with_descendant_and_child_combinators() {
    let layout = render(
        b"<main><section><p>nested-first</p><p>nested-last</p></section></main><main><p>direct-only</p></main>",
        "main section p:first-child { color: red; } main > p:only-child { color: blue; }",
    );

    assert_eq!(text_color(&layout, "nested-first"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "nested-last"), None);
    assert_eq!(text_color(&layout, "direct-only"), Some([0, 0, 255, 255]));
}

#[test]
fn pseudo_classes_work_in_comma_separated_selector_lists() {
    let layout = render(
        b"<div><p>first</p><p>middle</p><p>last</p></div>",
        "p:first-child, p:last-child { color: red; }",
    );

    assert_eq!(text_color(&layout, "first"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "middle"), None);
    assert_eq!(text_color(&layout, "last"), Some([255, 0, 0, 255]));
}

#[test]
fn pseudo_classes_count_as_class_level_specificity() {
    let layout = render(
        b"<div><p class='notice'>target</p><p>other</p></div>",
        "p:first-child { color: red; } .notice { color: blue; }",
    );

    // p:first-child has specificity (0,1,1) which beats .notice (0,1,0).
    assert_eq!(text_color(&layout, "target"), Some([255, 0, 0, 255]));
}

#[test]
fn pseudo_class_specificity_combines_with_other_compound_parts() {
    let layout = render(
        b"<div><p id='target' class='notice'>target</p><p>other</p></div>",
        "p.notice:first-child { color: red; } #target { color: blue; }",
    );

    // #target (1,0,0) beats p.notice:first-child (0,2,1).
    assert_eq!(text_color(&layout, "target"), Some([0, 0, 255, 255]));
}

#[test]
fn unsupported_and_malformed_pseudo_classes_are_rejected() {
    for invalid in [
        "p:hover",
        "p:active",
        "p:visited",
        "p:nth-child(2)",
        "p:nth-child(2n+1)",
        "p:first-of-type",
        "p:last-of-type",
        "p:only-of-type",
        "p::first-child",
        "p::before",
        "p:first-child(",
        "p:first-child)",
        "p:FIRST-CHILD()",
        "p:",
        "p::",
    ] {
        assert!(
            StyleSheet::parse(&format!("{invalid} {{ color: red; }}")).is_err(),
            "unsupported or malformed pseudo-class should be rejected: {invalid}"
        );
    }
}

#[test]
fn pseudo_class_names_are_ascii_case_insensitive() {
    let layout = render(
        b"<div><p>first</p><p>last</p></div>",
        "p:FIRST-CHILD { color: red; } p:Last-Child { color: blue; }",
    );

    assert_eq!(text_color(&layout, "first"), Some([255, 0, 0, 255]));
    assert_eq!(text_color(&layout, "last"), Some([0, 0, 255, 255]));
}

#[test]
fn structural_pseudo_classes_on_root_element_do_not_match() {
    // Per CSS, structural pseudo-classes require the parent to be an element.
    // The html element's parent is the document node, not an element.
    let document = DomDocument::from_html(
        b"<html><body><p>content</p></body></html>",
        &DomLimits::default(),
    )
    .unwrap();
    let stylesheet = StyleSheet::parse(
        "html:first-child { color: red; } html:last-child { color: green; } html:only-child { color: blue; }",
    )
    .unwrap();
    let layout = compute_layout(&document, &stylesheet, &LayoutOptions::default()).unwrap();

    let html_box = layout
        .children
        .iter()
        .find(|child| matches!(&child.kind, BoxKind::Element { tag_name } if tag_name == "html"))
        .expect("expected html element box");
    assert_eq!(html_box.text_color, None);
}

#[test]
fn root_pseudo_class_matches_only_the_document_element() {
    let layout = render(
        b"<!doctype html><!--leading comment--><html><body><p>content</p></body></html>",
        "html { background-color: blue; } html:ROOT { background-color: red; } body:root { background-color: green; }",
    );

    fn background_of_tag(layout: &LayoutBox, tag: &str) -> Option<[u8; 4]> {
        if matches!(&layout.kind, BoxKind::Element { tag_name } if tag_name == tag) {
            return layout.background_color;
        }
        layout
            .children
            .iter()
            .find_map(|child| background_of_tag(child, tag))
    }

    assert_eq!(background_of_tag(&layout, "html"), Some([255, 0, 0, 255]));
    assert_eq!(background_of_tag(&layout, "body"), None);
}

#[test]
fn root_pseudo_class_counts_toward_class_level_specificity() {
    let layout = render(
        b"<html><body><p>content</p></body></html>",
        "html { background-color: blue; } html:root { background-color: red; }",
    );

    let html = layout
        .children
        .iter()
        .find(|child| matches!(&child.kind, BoxKind::Element { tag_name } if tag_name == "html"))
        .expect("expected document element");
    assert_eq!(html.background_color, Some([255, 0, 0, 255]));
}

#[test]
fn empty_pseudo_class_matches_elements_without_element_or_text_children() {
    let layout = render(
        b"<main><p id='empty'></p><p id='comment'><!-- ignored --></p><p id='text'>x</p><p id='space'> </p><p id='child'><span></span></p></main>",
        "p:empty { background-color: red; }",
    );

    fn element_backgrounds(layout: &LayoutBox, out: &mut Vec<Option<[u8; 4]>>) {
        if matches!(&layout.kind, BoxKind::Element { tag_name } if tag_name == "p") {
            out.push(layout.background_color);
        }
        for child in &layout.children {
            element_backgrounds(child, out);
        }
    }

    let mut backgrounds = Vec::new();
    element_backgrounds(&layout, &mut backgrounds);
    assert_eq!(
        backgrounds,
        vec![
            Some([255, 0, 0, 255]),
            Some([255, 0, 0, 255]),
            None,
            None,
            None,
        ]
    );
}

#[test]
fn empty_pseudo_class_counts_toward_class_level_specificity() {
    let layout = render(
        b"<main><p></p></main>",
        "p { background-color: blue; } p:empty { background-color: red; }",
    );
    fn first_tag<'a>(layout: &'a LayoutBox, tag: &str) -> Option<&'a LayoutBox> {
        if matches!(&layout.kind, BoxKind::Element { tag_name } if tag_name == tag) {
            return Some(layout);
        }
        layout.children.iter().find_map(|child| first_tag(child, tag))
    }
    let paragraph = first_tag(&layout, "p").expect("paragraph element");
    assert_eq!(paragraph.background_color, Some([255, 0, 0, 255]));
}

#[test]
fn empty_pseudo_class_is_case_insensitive_and_rejects_functional_forms() {
    let layout = render(
        b"<main><p></p><p>text</p></main>",
        "p:EMPTY { background-color: red; }",
    );
    fn element_backgrounds(layout: &LayoutBox, out: &mut Vec<Option<[u8; 4]>>) {
        if matches!(&layout.kind, BoxKind::Element { tag_name } if tag_name == "p") {
            out.push(layout.background_color);
        }
        for child in &layout.children {
            element_backgrounds(child, out);
        }
    }
    let mut backgrounds = Vec::new();
    element_backgrounds(&layout, &mut backgrounds);
    assert_eq!(backgrounds, vec![Some([255, 0, 0, 255]), None]);
    assert!(StyleSheet::parse("p:empty(1) { color: red; }").is_err());
}
