use std::process::Command;

use dioxus::core::Runtime;
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    Avatar, AvatarPixelSize, AvatarShape, AvatarSize, AvatarStatusDot, AvatarTooltip, LinkProvider,
    LinkRenderProps,
};

#[test]
fn avatar_skips_empty_image_sources() {
    let fallback = render_element(rsx! { Avatar { src: "", fallback_src: "/fallback.png" } });
    assert_eq!(fallback.matches("<img ").count(), 1, "{fallback}");
    assert!(fallback.contains("src=\"/fallback.png\""), "{fallback}");

    let icon = render_element(rsx! { Avatar { src: "", fallback_src: "" } });
    assert!(!icon.contains("<img "), "{icon}");
    assert!(icon.contains("<svg "), "{icon}");
}

#[test]
fn static_avatar_renders_identity_and_explicit_status() {
    let html = render_element(rsx! { Avatar {
        name: "Jane Doe", alt: "Jane's profile", status_label: "Online",
        shape: AvatarShape::Rounded, size: AvatarSize::Pixels(AvatarPixelSize::Px72),
        tooltip: AvatarTooltip::None,
    } });
    for expected in [
        "role=\"img\"",
        "Jane&#39;s profile, Online",
        "data-shape=\"rounded\"",
        "data-size=\"72\"",
    ] {
        assert!(html.contains(expected), "{html}");
    }
    assert!(!html.contains("tabindex="));
}

#[test]
fn anonymous_avatar_is_decorative_and_caller_name_takes_precedence() {
    let anonymous = render_element(rsx! { Avatar {} });
    assert!(
        anonymous.contains("role=\"presentation\"") && anonymous.contains("aria-hidden=\"true\"")
    );
    let named =
        render_element(rsx! { Avatar { name: "Jane Doe", "aria-labelledby": "caller-name" } });
    assert!(named.contains("aria-labelledby=\"caller-name\"") && !named.contains("aria-label="));
}

fn avatar_root<'a>(html: &'a str, id: &str) -> &'a str {
    let attr = format!(" id=\"{id}\"");
    html.split('<')
        .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
        .find(|tag| tag.contains(&attr))
        .unwrap_or_else(|| panic!("missing avatar {id}: {html}"))
}

#[test]
fn avatar_reflects_the_named_and_numeric_size_scale() {
    for (size, selector, pixels) in [
        (AvatarSize::ExtraSmall, "xsm", 20),
        (AvatarSize::Small, "sm", 24),
        (AvatarSize::Medium, "md", 36),
        (AvatarSize::Large, "lg", 48),
        (AvatarSize::ExtraLarge, "xl", 128),
    ] {
        assert_size_markup(size, selector, pixels);
    }
    for (size, pixels) in [
        (AvatarPixelSize::Px16, 16),
        (AvatarPixelSize::Px20, 20),
        (AvatarPixelSize::Px24, 24),
        (AvatarPixelSize::Px32, 32),
        (AvatarPixelSize::Px36, 36),
        (AvatarPixelSize::Px40, 40),
        (AvatarPixelSize::Px48, 48),
        (AvatarPixelSize::Px60, 60),
        (AvatarPixelSize::Px64, 64),
        (AvatarPixelSize::Px72, 72),
        (AvatarPixelSize::Px96, 96),
        (AvatarPixelSize::Px128, 128),
        (AvatarPixelSize::Px144, 144),
        (AvatarPixelSize::Px180, 180),
    ] {
        assert_size_markup(AvatarSize::Pixels(size), &pixels.to_string(), pixels);
    }
    let html = render_element(rsx! { Avatar { id: "default" } });
    let root = avatar_root(&html, "default");
    assert!(root.contains("data-size=\"md\""), "{root}");
    assert!(root.contains("data-shape=\"circle\""), "{root}");
}

fn assert_size_markup(size: AvatarSize, selector: &str, pixels: u32) {
    let html = render_element(rsx! { Avatar { id: "sized", size } });
    let root = avatar_root(&html, "sized");
    assert!(
        root.contains(&format!("data-size=\"{selector}\"")),
        "{root}"
    );
    assert!(
        root.contains(&format!("--_avatar-size:{pixels}px;")),
        "{root}"
    );
}

fn routed_avatar(props: LinkRenderProps) -> Element {
    rsx! { a {
        href: props.href, target: props.target, rel: props.rel, "data-router": "provider",
        onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
        ..props.attributes, {props.children}
    } }
}

fn explicit_avatar_link(props: LinkRenderProps) -> Element {
    rsx! { a {
        href: props.href, target: props.target, rel: props.rel, "data-router": "explicit",
        onclick: props.onclick, onkeydown: props.onkeydown, onmounted: props.onmounted,
        ..props.attributes, {props.children}
    } }
}

#[test]
fn links_and_actions_keep_native_roles_and_accessible_names() {
    // Creating callback props requires an active Dioxus runtime.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Avatar { id: "native", name: "Jane Doe", href: "/jane", on_click: |_| {},
                target: "_blank", rel: "noopener noreferrer" }
            LinkProvider { component: routed_avatar,
                Avatar { id: "provider", name: "Jane Doe", href: "/jane" }
                Avatar { id: "explicit", name: "Jane Doe", alt: "Jane profile", href: "/jane",
                    target: "_blank", rel: "noopener", render_link: explicit_avatar_link }
                Avatar { id: "action", name: "Jane Doe", on_click: |_| {}, shape: AvatarShape::Square }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for id in ["native", "provider", "explicit"] {
        let root = avatar_root(&html, id);
        assert!(
            root.starts_with("a ") && root.contains("href=\"/jane\""),
            "{root}"
        );
        assert!(
            root.contains("data-avatar-item") && !root.contains("role=\"img\""),
            "{root}"
        );
    }
    let native = avatar_root(&html, "native");
    assert!(native.contains("target=\"_blank\""), "{native}");
    assert!(native.contains("rel=\"noopener noreferrer\""), "{native}");
    assert!(avatar_root(&html, "provider").contains("data-router=\"provider\""));
    let explicit = avatar_root(&html, "explicit");
    for expected in [
        "data-router=\"explicit\"",
        "target=\"_blank\"",
        "rel=\"noopener\"",
        "aria-label=\"Jane profile\"",
    ] {
        assert!(explicit.contains(expected), "{explicit}");
    }
    let action = avatar_root(&html, "action");
    assert!(!action.contains("href="), "{action}");
    assert!(
        action.starts_with("button ") && action.contains("type=\"button\""),
        "{action}"
    );
    assert!(
        action.contains("aria-label=\"Jane Doe\"") && action.contains("data-shape=\"square\""),
        "{action}"
    );
}

#[test]
fn tooltip_defaults_to_name_but_only_custom_text_describes_the_avatar() {
    let html = render_element(rsx! {
        Avatar { id: "default-tip", name: "Jane Doe", alt: "Jane profile" }
        Avatar { id: "custom-tip", name: "John Doe", tooltip: AvatarTooltip::Text(" Design lead ".into()),
            "aria-describedby": "caption" }
        Avatar { id: "off-tip", name: "Disabled tooltip", tooltip: AvatarTooltip::None }
        Avatar { id: "no-name", alt: "Alt only" }
        Avatar { id: "blank-tip", name: "Blank tooltip", tooltip: AvatarTooltip::Text("   ".into()) }
        p { id: "caption", "Caller description" }
    });
    let default = avatar_root(&html, "default-tip");
    assert!(
        default.contains("tabindex=\"0\"") && !default.contains("aria-describedby="),
        "{default}"
    );
    assert!(html.contains(">Jane Doe</div>"), "{html}");
    let custom = avatar_root(&html, "custom-tip");
    let (_, suffix) = custom.split_once("aria-describedby=\"caption ").unwrap();
    let (tooltip_id, _) = suffix.split_once('"').unwrap();
    assert!(custom.contains("tabindex=\"0\""), "{custom}");
    let tooltip = avatar_root(&html, tooltip_id);
    assert!(tooltip.contains("role=\"tooltip\""), "{tooltip}");
    assert!(html.contains(">Design lead</div>"), "{html}");
    assert_eq!(html.matches("role=\"tooltip\"").count(), 2, "{html}");
    for id in ["off-tip", "no-name", "blank-tip"] {
        assert!(!avatar_root(&html, id).contains("tabindex="), "{html}");
    }
}

#[test]
fn explicit_status_names_the_ssr_root_and_respects_caller_aria() {
    let html = render_element(rsx! {
        Avatar { id: "status-only", name: "  ", status_label: "Online",
            status: rsx! { AvatarStatusDot { label: "Waiting" } }
        }
        Avatar { id: "caller", name: "Jane", status_label: "Online", "aria-labelledby": "caption",
            status: rsx! { AvatarStatusDot { label: "Waiting" } }
        }
        span { id: "caption", "Caller name" }
    });
    let root = avatar_root(&html, "status-only");
    assert!(
        root.contains("role=\"img\"") && root.contains("aria-label=\"Online\""),
        "{root}"
    );
    assert!(!root.contains("aria-hidden="), "{root}");
    let root = avatar_root(&html, "caller");
    assert!(
        root.contains("aria-labelledby=\"caption\"") && !root.contains("aria-label="),
        "{root}"
    );
}

#[component]
fn WrappedStatus(status: Signal<Option<&'static str>>) -> Element {
    rsx! { span { if let Some(label) = status() { AvatarStatusDot { label } } } }
}

fn status_lifecycle() -> Element {
    let status = use_signal(|| Some("Online"));
    use_context_provider(|| status);
    rsx! {
        Avatar { id: "direct", name: "Jane", alt: "Profile",
            status: rsx! { if let Some(label) = status() { AvatarStatusDot { label } } }
        }
        Avatar { id: "wrapped", status: rsx! { WrappedStatus { status } } }
        Avatar { id: "override", "aria-label": "Caller name",
            status: rsx! { WrappedStatus { status } }
        }
    }
}

#[test]
fn reported_status_names_follow_mount_change_clear_removal_and_remount() {
    let mut dom = VirtualDom::new(status_lifecycle);
    dom.rebuild_in_place();
    let mut status = dom.in_runtime(|| {
        Runtime::current()
            .consume_context::<Signal<Option<&'static str>>>(ScopeId::APP)
            .unwrap()
    });
    for (label, expected_status) in [
        (Some("Online"), Some("Online")),
        (Some("Away"), Some("Away")),
        (Some("  "), None),
        (Some("Busy"), Some("Busy")),
        (None, None),
        (Some("Online"), Some("Online")),
    ] {
        dom.in_runtime(|| status.set(label));
        // Apply the child update, then let each of the three reporting effects
        // schedule its Avatar render. Dioxus can defer later effects when a scope becomes dirty.
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        let direct = avatar_root(&html, "direct");
        let name =
            expected_status.map_or_else(|| "Profile".into(), |label| format!("Profile, {label}"));
        assert!(
            direct.contains(&format!("aria-label=\"{name}\"")),
            "{direct}"
        );
        let wrapped = avatar_root(&html, "wrapped");
        if let Some(label) = expected_status {
            assert!(
                wrapped.contains(&format!("aria-label=\"{label}\"")),
                "{wrapped}"
            );
            assert!(
                wrapped.contains("role=\"img\"") && !wrapped.contains("aria-hidden="),
                "{wrapped}"
            );
        } else {
            assert!(!wrapped.contains("aria-label="), "{wrapped}");
            assert!(
                wrapped.contains("role=\"presentation\"")
                    && wrapped.contains("aria-hidden=\"true\""),
                "{wrapped}"
            );
        }
        let caller = avatar_root(&html, "override");
        assert!(caller.contains("aria-label=\"Caller name\""), "{caller}");
    }
}

#[test]
fn initials_are_decorative_for_static_link_and_button_roots() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Avatar { id: "static", name: "Jane Doe", tooltip: AvatarTooltip::None }
            Avatar { id: "link", name: "Jane Doe", href: "/jane" }
            Avatar { id: "button", name: "Jane Doe", alt: "Jane profile", on_click: |_| {} }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for (id, tag, name) in [
        ("static", "div ", "Jane Doe"),
        ("link", "a ", "Jane Doe"),
        ("button", "button ", "Jane profile"),
    ] {
        let root = avatar_root(&html, id);
        assert!(root.starts_with(tag), "{root}");
        assert!(root.contains(&format!("aria-label=\"{name}\"")), "{root}");
    }
    assert_eq!(
        html.matches("class=\"astryx-avatar__content\" aria-hidden=\"true\"")
            .count(),
        3,
        "{html}"
    );
    assert_eq!(
        html.matches("class=\"astryx-avatar-fallback\"").count(),
        3,
        "{html}"
    );
    assert!(
        !html.contains(">JD<"),
        "initials must not be a text node: {html}"
    );
    let decoded = html.replace("&#34;", "\"").replace("&quot;", "\"");
    assert_eq!(
        decoded.matches("--_avatar-initials:\"JD\"").count(),
        3,
        "{html}"
    );
}

#[test]
fn development_warning_requires_identity_not_just_status_and_fires_once() {
    const CHILD: &str = "ASTRYX_AVATAR_WARNING_TEST_CHILD";
    const WARNING: &str =
        "Avatar: an interactive avatar needs a meaningful accessible name. Pass alt or name.";
    if std::env::var_os(CHILD).is_some() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Avatar { href: "/unnamed" }
                Avatar { on_click: |_| {}, name: "  ", alt: " ", status_label: "Online",
                    status: rsx! { AvatarStatusDot { label: "Online" } } }
                Avatar { on_click: |_| {}, name: "Named" }
                Avatar { href: "/alt", alt: "Alt identity" }
                Avatar { on_click: |_| {}, "aria-label": "Caller identity" }
                Avatar { href: "/labelled", "aria-labelledby": "caption" }
                Avatar {}
                span { id: "caption", "Caller identity" }
            }
        });
        dom.rebuild_in_place();
        for _ in 0..6 {
            dom.render_immediate_to_vec();
        }
        return;
    }
    // Capture the actual development diagnostic without replacing global stderr
    // or depending on the test runner's parallel execution order.
    let output = Command::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            "development_warning_requires_identity_not_just_status_and_fires_once",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .output()
        .expect("run isolated warning fixture");
    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8(output.stderr).expect("UTF-8 diagnostics");
    assert_eq!(
        stderr.matches(WARNING).count(),
        if cfg!(debug_assertions) { 2 } else { 0 },
        "{stderr}"
    );
}
