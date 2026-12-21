use std::collections::BTreeSet;
use std::fmt::Debug;

use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::{Icon, IconFactory, IconRequest, IconSize, Theme, ThemeName};

const SOURCE: &str = include_str!("fixtures/neutral-icons/source.json");
const NAMES: [&str; 29] = [
    "close",
    "chevronDown",
    "chevronLeft",
    "chevronRight",
    "chevronsLeft",
    "chevronsRight",
    "check",
    "success",
    "error",
    "warning",
    "info",
    "calendar",
    "clock",
    "externalLink",
    "menu",
    "moreHorizontal",
    "search",
    "upload",
    "arrowUp",
    "arrowDown",
    "arrowsUpDown",
    "funnel",
    "eyeSlash",
    "viewColumns",
    "copy",
    "checkDouble",
    "wrench",
    "stop",
    "microphone",
];

type Attributes<'a> = Vec<(&'a str, &'a str)>;
type Node<'a> = (&'a str, Attributes<'a>);

#[derive(Default)]
struct SourceIcon<'a> {
    name: &'a str,
    svg_class: &'a str,
    nodes: Vec<Node<'a>>,
}

// This deliberately reads only the fixture's bounded, unescaped string fields,
// not arbitrary JSON. Each exact source node occupies one line; React keys are
// retained in the fixture but are not DOM attributes. No JSON dependency needed.
fn quoted_fields(line: &str) -> Vec<&str> {
    assert!(
        !line.contains('\\'),
        "fixture string escaping needs a parser"
    );
    line.split('"').skip(1).step_by(2).collect()
}

fn source() -> (Attributes<'static>, Vec<SourceIcon<'static>>) {
    let mut attributes = Vec::new();
    let mut icons: Vec<SourceIcon<'static>> = Vec::new();
    let mut is_svg_attributes = false;
    for line in SOURCE.lines().map(str::trim) {
        if line == "\"svg_attributes\": {" {
            is_svg_attributes = true;
        } else if is_svg_attributes && line == "}," {
            is_svg_attributes = false;
        } else if is_svg_attributes {
            let fields = quoted_fields(line);
            assert_eq!(fields.len(), 2);
            attributes.push((fields[0], fields[1]));
        } else if line.starts_with("\"semantic\":") {
            let fields = quoted_fields(line);
            icons.push(SourceIcon {
                name: fields[1],
                ..SourceIcon::default()
            });
        } else if line.starts_with("\"svg_class\":") {
            icons.last_mut().unwrap().svg_class = quoted_fields(line)[1];
        } else if line.starts_with("[\"") {
            let fields = quoted_fields(line);
            let (pairs, remainder) = fields[1..].as_chunks::<2>();
            assert!(
                remainder.is_empty(),
                "source attributes must be key/value pairs"
            );
            let mut attributes = pairs
                .iter()
                .filter(|pair| pair[0] != "key")
                .map(|pair| (pair[0], pair[1]))
                .collect::<Vec<_>>();
            attributes.sort_unstable();
            icons
                .last_mut()
                .unwrap()
                .nodes
                .push((fields[0], attributes));
        }
    }
    attributes.sort_unstable();
    (attributes, icons)
}

fn parse_tag(tag: &str) -> Node<'_> {
    let (name, mut rest) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
    let mut attributes = Vec::new();
    while !rest.trim().is_empty() {
        let (key, value) = rest.trim_start().split_once('=').unwrap();
        let value = value.strip_prefix('"').unwrap();
        let (value, remaining) = value.split_once('"').unwrap();
        attributes.push((key, value));
        rest = remaining;
    }
    attributes.sort_unstable();
    (name, attributes)
}

fn svg(html: &str) -> (Attributes<'_>, Vec<Node<'_>>) {
    assert_eq!(html.matches("<svg").count(), 1, "{html}");
    let start = html.find("<svg").unwrap() + 1;
    let (tag, rest) = html[start..].split_once('>').unwrap();
    let (_, attributes) = parse_tag(tag);
    let (children, _) = rest.split_once("</svg>").unwrap();
    let nodes = children
        .split('<')
        .filter(|part| !part.is_empty() && !part.starts_with('/') && !part.starts_with('!'))
        .map(|part| parse_tag(part.split_once('>').unwrap().0))
        .collect();
    (attributes, nodes)
}

fn render(theme: ThemeName, name: &str, size: IconSize) -> String {
    render_element(rsx! {
        Theme { theme,
            Icon { icon: name.to_owned(), size }
        }
    })
}

fn replacement(_: IconRequest) -> Element {
    rsx! { svg { "data-neutral-test": "replacement" } }
}

fn empty(_: IconRequest) -> Element {
    VNode::empty()
}

#[test]
fn all_29_neutral_icons_match_exact_versioned_source_nodes_at_every_size() {
    let (attributes, icons) = source();
    assert_eq!(icons.len(), 29);
    assert_eq!(
        icons.iter().map(|icon| icon.name).collect::<BTreeSet<_>>(),
        NAMES.into_iter().collect::<BTreeSet<_>>()
    );
    assert_eq!(attributes.len(), 10);
    for icon in icons {
        assert!(!icon.nodes.is_empty(), "{}", icon.name);
        let mut expected_attributes = attributes.clone();
        expected_attributes.push(("class", icon.svg_class));
        expected_attributes.sort_unstable();
        for size in [
            IconSize::ExtraSmall,
            IconSize::Small,
            IconSize::Medium,
            IconSize::Large,
        ] {
            let html = render(ThemeName::NEUTRAL, icon.name, size);
            let (actual_attributes, actual_nodes) = svg(&html);
            assert_eq!(
                actual_attributes, expected_attributes,
                "{} {size:?}",
                icon.name
            );
            assert_eq!(actual_nodes, icon.nodes, "{} {size:?}", icon.name);
            assert!(html.contains(&format!("data-size=\"{}\"", size.as_str())));
            assert!(html.contains(&format!("var(--_icon-width, {})", size.dimension())));
        }
    }
}

#[test]
fn explicit_neutral_factory_replaces_catalog_and_empty_artwork_is_final() {
    let theme = ThemeName::NEUTRAL
        .with_icon_factories([("check".into(), replacement as IconFactory)])
        .unwrap();
    let html = render(theme, "check", IconSize::Large);
    assert!(html.contains("data-neutral-test=\"replacement\""));
    assert!(!html.contains("stroke-width"));

    let theme = ThemeName::NEUTRAL
        .with_icon_factories([("check".into(), empty as IconFactory)])
        .unwrap();
    let html = render(theme, "check", IconSize::Small);
    assert!(!html.contains("<svg"));
    assert!(!html.contains("astryx-icon"));
}

#[test]
fn explicit_map_has_replacement_semantics_including_an_empty_map() {
    for entries in [
        vec![("check".into(), replacement as IconFactory)],
        Vec::new(),
    ] {
        let theme = ThemeName::NEUTRAL.with_icon_factories(entries).unwrap();
        let html = render(theme, "success", IconSize::Medium);
        let core = render(ThemeName::CORE, "success", IconSize::Medium);
        assert_eq!(svg(&html), svg(&core));
        assert_ne!(
            svg(&html),
            svg(&render(ThemeName::NEUTRAL, "success", IconSize::Medium))
        );
    }
}

#[test]
fn nearest_neutral_provider_does_not_inherit_outer_runtime_artwork() {
    let outer = ThemeName::NEUTRAL
        .with_icon_factories([("check".into(), replacement as IconFactory)])
        .unwrap();
    let html = render_element(rsx! {
        Theme { theme: outer,
            Theme { theme: ThemeName::NEUTRAL, Icon { icon: "check" } }
        }
    });
    let neutral = render(ThemeName::NEUTRAL, "check", IconSize::Medium);
    assert_eq!(svg(&html), svg(&neutral));
    assert!(!html.contains("data-neutral-test"));
}

#[test]
fn core_and_default_artwork_remain_unchanged_and_unknown_names_stay_empty() {
    for name in NAMES {
        let default = render_element(rsx! { Icon { icon: name } });
        let core = render(ThemeName::CORE, name, IconSize::Medium);
        assert_eq!(svg(&default), svg(&core), "{name}");
        let neutral = render(ThemeName::NEUTRAL, name, IconSize::Medium);
        assert_ne!(svg(&neutral), svg(&core), "{name}");
    }
    let html = render(ThemeName::NEUTRAL, "neutral-test:unknown", IconSize::Medium);
    assert!(!html.contains("<svg"));
}

#[test]
fn builtin_neutral_preserves_theme_name_thread_safety_and_value_traits() {
    fn assert_traits<T: Send + Sync + Debug + Eq>() {}
    assert_traits::<ThemeName>();
    assert_eq!(ThemeName::NEUTRAL, ThemeName::NEUTRAL.clone());
}
