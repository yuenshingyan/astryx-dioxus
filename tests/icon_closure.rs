use astryx_dioxus::{Icon, IconButton, IconDefaultSizeProvider, IconSize};
use dioxus::prelude::*;

#[path = "../examples/showcase/icon.rs"]
mod icon_showcase;

use icon_showcase::IconExamples;

fn render(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

// Independent expectations from Icon.tsx colorStyles at
// meta/astryx@476a3153417dbf75c565f7df05b0784e94ddd59e.
const COLORS: [(&str, &str); 20] = [
    (
        "primary",
        "var(--color-icon-primary,var(--color-text-primary))",
    ),
    ("secondary", "var(--color-icon-secondary)"),
    ("tertiary", "var(--color-icon-secondary)"),
    ("disabled", "var(--color-icon-disabled)"),
    ("accent", "var(--color-accent)"),
    ("info", "var(--color-icon-info,var(--color-text-blue))"),
    ("success", "var(--color-icon-success)"),
    ("error", "var(--color-icon-error)"),
    ("warning", "var(--color-icon-warning)"),
    ("inherit", "inherit"),
    ("blue", "var(--color-icon-blue,blue)"),
    ("red", "var(--color-icon-red,red)"),
    ("green", "var(--color-icon-green,green)"),
    ("gray", "var(--color-icon-gray,gray)"),
    ("cyan", "var(--color-icon-cyan,cyan)"),
    ("teal", "var(--color-icon-teal,teal)"),
    ("yellow", "var(--color-icon-yellow,yellow)"),
    ("orange", "var(--color-icon-orange,orange)"),
    ("pink", "var(--color-icon-pink,pink)"),
    ("purple", "var(--color-icon-purple,purple)"),
];

// Render the actual catalog, not a test-only reconstruction of its props.
#[test]
fn assigned_showcase_recipes_preserve_palette_roles_glyphs_and_size_order() {
    let html = render(IconExamples);
    let recipe = |id: &str| {
        html.split(&format!("id=\"{id}\""))
            .nth(1)
            .expect("assigned recipe is mounted")
            .split("<h2")
            .next()
            .expect("recipe content")
    };
    let hues = recipe("IconNonSemanticColors");
    let palette = [
        "blue", "red", "green", "gray", "cyan", "teal", "yellow", "orange", "pink", "purple",
    ];
    let color_order = |markup: &str| -> Vec<String> {
        markup
            .split("<span")
            .filter_map(|part| {
                let tag = part.split('>').next()?;
                if !tag.contains("class=\"astryx-icon ") {
                    return None;
                }
                Some(tag.split("color:").nth(1)?.split(';').next()?.to_owned())
            })
            .collect()
    };
    let expected_colors = |colors: &[&str]| -> Vec<String> {
        colors
            .iter()
            .map(|color| {
                COLORS
                    .iter()
                    .find(|(name, _)| name == color)
                    .expect("documented color")
                    .1
                    .to_owned()
            })
            .collect()
    };
    assert_eq!(color_order(hues), expected_colors(&palette));
    assert_eq!(hues.matches("<svg").count(), 10);
    assert_eq!(hues.matches("M21 21l-4.35-4.35").count(), 10);
    for color in palette {
        assert!(hues.contains(&format!(">{color}</")), "{color}: {hues}");
    }

    let roles = recipe("IconSemanticColors");
    let semantic = [
        "primary",
        "secondary",
        "tertiary",
        "disabled",
        "accent",
        "success",
        "error",
        "warning",
    ];
    assert_eq!(color_order(roles), expected_colors(&semantic));
    assert_eq!(roles.matches("<svg").count(), 8);
    for color in semantic {
        assert!(roles.contains(&format!(">{color}</")), "{color}: {roles}");
    }
    // Independent pinned artwork markers, ordered as in IconSemanticColors.tsx.
    let mut remainder = roles;
    for marker in [
        "M21 21l-4.35-4.35",
        "M4 6h16M4 12h16M4 18h16",
        "M12 3a9 9 0 100 18 9 9 0 000-18zm0 4",
        "M12 7v5l3 3",
        "M16 2v4M8 2v4M3 10h18",
        "M12 3a9 9 0 100 18 9 9 0 000-18zm4.06",
        "M12 3a9 9 0 100 18 9 9 0 000-18zm-2.47",
        "M10.29 3.86L2.07 19.05",
    ] {
        remainder = remainder
            .split_once(marker)
            .expect("ordered semantic glyph")
            .1;
    }

    let showcase = recipe("IconShowcase");
    assert_eq!(showcase.matches("<svg").count(), 1);
    assert!(showcase.contains("M21 21l-4.35-4.35"));
    assert_eq!(color_order(showcase), expected_colors(&["primary"]));
    assert!(showcase.contains("data-size=\"md\""));

    let sizes = recipe("IconSizes");
    let size_order: Vec<_> = sizes
        .split("data-size=\"")
        .skip(1)
        .map(|part| part.split('"').next().expect("size value"))
        .collect();
    assert_eq!(size_order, ["xsm", "sm", "md", "lg"]);
    assert_eq!(sizes.matches("M21 21l-4.35-4.35").count(), 4);
    for size in size_order {
        assert!(sizes.contains(&format!(">{size}</")), "{size}: {sizes}");
    }
}

// IconStatusIcons.tsx at the pinned revision: sm decorative glyphs beside body text.
#[test]
fn status_indicator_recipe_preserves_order_labels_colors_and_small_decorative_glyphs() {
    let html = render(IconExamples);
    let statuses = html
        .split_once("id=\"IconStatusIcons\"")
        .expect("actual status recipe is mounted")
        .1
        .split("id=\"use-icon-raw-glyph\"")
        .next()
        .expect("status recipe content");
    assert_eq!(statuses.matches("<svg").count(), 4, "{statuses}");
    assert_eq!(statuses.matches("data-size=\"sm\"").count(), 4);
    assert_eq!(statuses.matches("data-gap=\"2\"").count(), 4);
    let stack_root = html
        .split_once("id=\"IconStatusIcons\"")
        .expect("status stack")
        .0
        .rsplit('<')
        .next()
        .expect("status stack opening tag");
    assert!(stack_root.contains("data-gap=\"3\""));
    assert!(!statuses.contains("role=\"img\""));
    assert!(!statuses.contains("aria-label="));
    let roots: Vec<_> = statuses
        .split("<span class=\"astryx-icon ")
        .skip(1)
        .collect();
    assert_eq!(roots.len(), 4);
    for (row, (color, artwork, label)) in roots.iter().zip([
        (
            "var(--color-icon-success)",
            "M12 3a9 9 0 100 18 9 9 0 000-18zm4.06",
            "Deployed successfully",
        ),
        (
            "var(--color-icon-warning)",
            "M10.29 3.86L2.07 19.05",
            "Build has warnings",
        ),
        (
            "var(--color-icon-error)",
            "M12 3a9 9 0 100 18 9 9 0 000-18zm-2.47",
            "Pipeline failed",
        ),
        (
            "var(--color-accent)",
            "M12 3a9 9 0 100 18 9 9 0 000-18zm0 4",
            "New version available",
        ),
    ]) {
        let tag = row.split('>').next().expect("icon root");
        assert!(tag.contains(&format!("color:{color};")), "{row}");
        assert!(tag.contains("aria-hidden=\"true\""), "{row}");
        assert!(row.contains(artwork), "{row}");
        assert!(row.contains(label), "{row}");
    }
}

#[test]
fn direct_artwork_composes_base_styles_before_xstyle_and_inline_style() {
    let html = render(|| {
        rsx! {
            Icon {
                icon: rsx! { CallerSvg {} },
                size: IconSize::Large,
                color: "success",
                class: "caller-class",
                xstyle: "opacity:0.5;color:red",
                style: "opacity:0.75;color:blue",
            }
        }
    });
    let root = html.split('>').next().expect("icon root");
    assert!(root.contains("astryx-icon caller-class"), "{html}");
    assert!(root.contains("width:var(--_icon-width, 1.5rem)"), "{html}");
    assert!(
        root.contains("height:var(--_icon-height, 1.5rem)"),
        "{html}"
    );
    assert!(
        root.contains(
            "color:var(--color-icon-success);opacity:0.5;color:red;opacity:0.75;color:blue"
        ),
        "{html}"
    );
    assert_eq!(
        html.matches("data-caller-svg=\"true\"").count(),
        1,
        "{html}"
    );
}

#[test]
fn every_documented_color_selects_its_icon_token_and_default_inherits() {
    let html = render(|| {
        rsx! {
            for (color, _) in COLORS {
                Icon { key: "{color}", icon: "search", color: color.to_owned(), label: color.to_owned() }
            }
        }
    });
    assert_eq!(html.matches("<svg").count(), COLORS.len(), "{html}");
    for (color, expected) in COLORS {
        let marker = format!("aria-label=\"{color}\"");
        let root = html
            .split("<span")
            .find(|part| {
                part.split('>')
                    .next()
                    .is_some_and(|tag| tag.contains(&marker))
            })
            .expect("each color has its own labeled root")
            .split('>')
            .next()
            .expect("root opening tag");
        assert!(
            root.contains(&format!("color:{expected};")),
            "{color}: {root}"
        );
    }
    let default = render(|| rsx! { Icon { icon: "search" } });
    assert!(default.contains("color:inherit;"), "{default}");
}

#[component]
fn CallerSvg() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", "data-caller-svg": "true",
            path { d: "M2 2L22 22" }
        }
    }
}

#[test]
fn svg_component_artwork_and_named_artwork_share_size_precedence() {
    let html = render(|| {
        rsx! {
            IconDefaultSizeProvider { size: IconSize::Small,
                Icon { icon: rsx! { CallerSvg {} } }
                Icon { icon: rsx! { CallerSvg {} }, size: IconSize::ExtraSmall }
                Icon { icon: "search" }
                Icon { icon: "search", size: IconSize::Large }
            }
            Icon { icon: rsx! { CallerSvg {} } }
        }
    });
    let sizes: Vec<_> = html
        .split("data-size=\"")
        .skip(1)
        .map(|tail| tail.split('"').next().expect("size attribute"))
        .collect();
    assert_eq!(sizes, ["sm", "xsm", "sm", "lg", "md"], "{html}");
    assert_eq!(
        html.matches("data-caller-svg=\"true\"").count(),
        3,
        "{html}"
    );
    assert_eq!(html.matches("<svg").count(), 5, "{html}");
    for dimension in ["0.75rem", "1rem", "1.25rem", "1.5rem"] {
        assert!(
            html.contains(&format!("width:var(--_icon-width, {dimension})")),
            "{html}"
        );
        assert!(
            html.contains(&format!("height:var(--_icon-height, {dimension})")),
            "{html}"
        );
    }
}

#[test]
fn named_and_direct_icons_apply_the_label_contract_to_the_exposed_root() {
    for is_direct in [false, true] {
        for label in [None, Some(""), Some("Completed")] {
            let mut dom = VirtualDom::new_with_props(
                |(is_direct, label): (bool, Option<&'static str>)| {
                    let label = label.map(str::to_owned);
                    if is_direct {
                        rsx! { Icon { icon: rsx! { CallerSvg {} }, label } }
                    } else {
                        rsx! { Icon { icon: "success", label } }
                    }
                },
                (is_direct, label),
            );
            dom.rebuild_in_place();
            let html = dioxus_ssr::render(&dom);
            let root = html.split('>').next().expect("icon root");
            if let Some("Completed") = label {
                assert!(root.contains("role=\"img\""), "{html}");
                assert!(root.contains("aria-label=\"Completed\""), "{html}");
                assert!(!root.contains("aria-hidden="), "{html}");
                assert_eq!(html.matches("role=\"img\"").count(), 1, "{html}");
            } else {
                assert!(root.contains("aria-hidden=\"true\""), "{html}");
                assert!(!html.contains("role=\"img\""), "{html}");
                assert!(!html.contains("aria-label="), "{html}");
            }
        }
    }
}

#[test]
fn interactive_parents_name_the_control_without_naming_the_decorative_icon() {
    let html = render(|| {
        rsx! {
            button { "aria-label": "Find items", Icon { icon: "search" } }
            a { href: "/details", "aria-label": "Open details", Icon { icon: rsx! { CallerSvg {} } } }
            IconButton { label: "Close panel", icon: rsx! { Icon { icon: rsx! { CallerSvg {} } } } }
        }
    });
    for label in ["Find items", "Open details", "Close panel"] {
        assert_eq!(
            html.matches(&format!("aria-label=\"{label}\"")).count(),
            1,
            "{html}"
        );
    }
    assert!(!html.contains("role=\"img\""), "{html}");
    assert!(html.matches("astryx-icon ").count() >= 2, "{html}");
    for root in html.split("<span").filter(|part| {
        part.split('>')
            .next()
            .is_some_and(|tag| tag.contains("astryx-icon "))
    }) {
        assert!(
            root.split('>')
                .next()
                .expect("icon root")
                .contains("aria-hidden=\"true\""),
            "{html}"
        );
    }
}
