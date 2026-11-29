use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::{AppShellMobileProvider, AppShellMobileState};
use crate::hooks::use_scroll_region_props::use_scroll_region;
use crate::utils::is_renderable::is_renderable;
use crate::{
    Layout, LayoutContent, LayoutHeader, LayoutHeight, LayoutPanel, MobileNav, MobileNavToggle,
    SpacingStep, TopNavRenderMode, TopNavRenderProvider,
};

/// Navigation and content surface treatment.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum AppShellVariant {
    Wash,
    Surface,
    Section,
    #[default]
    Elevated,
}

/// Exclusive upper edge for the shell's mobile layout.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum AppShellBreakpoint {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    TwoXl,
    /// Always use the wider layout, including on the server.
    None,
}

impl AppShellBreakpoint {
    fn width(self) -> Option<u16> {
        match self {
            Self::Sm => Some(640),
            Self::Md => Some(768),
            Self::Lg => Some(1024),
            Self::Xl => Some(1280),
            Self::TwoXl => Some(1536),
            Self::None => None,
        }
    }
}

/// Overrides the automatically generated mobile navigation content.
#[derive(Clone, PartialEq)]
pub enum AppShellMobileContent {
    /// Children to place inside the shell-managed `MobileNav` drawer.
    Children(Element),
    /// A replacement drawer, normally a `MobileNav` reading AppShell context.
    Drawer(Element),
}

/// Configuration of the shell-managed mobile drawer.
#[derive(Clone, PartialEq)]
pub struct AppShellMobileConfig {
    /// Include the shell's mobile navigation toggle (default true).
    pub has_toggle: bool,
    /// Open state for a controlled drawer; omit to let the shell manage it.
    pub is_open: Option<bool>,
    /// Receives requests to change the open state.
    pub on_open_change: Option<EventHandler<bool>>,
    /// Optional replacement for the automatic nav slot content.
    pub content: Option<AppShellMobileContent>,
    /// Named breakpoint for mobile layout (default `Md`).
    pub breakpoint: AppShellBreakpoint,
    /// Initial mobile-layout hint before browser measurement.
    pub default_is_mobile: bool,
}

impl Default for AppShellMobileConfig {
    fn default() -> Self {
        Self {
            has_toggle: true,
            is_open: None,
            on_open_change: None,
            content: None,
            breakpoint: AppShellBreakpoint::default(),
            default_is_mobile: false,
        }
    }
}

/// Determines who renders and controls the mobile drawer.
#[derive(Clone, Default, PartialEq)]
pub enum AppShellMobileNav {
    /// Disable the generated drawer and toggle.
    Disabled,
    /// Use the nav slots and the default mobile configuration.
    #[default]
    Auto,
    /// Use the shell-managed state with customized mobile behavior.
    Config(AppShellMobileConfig),
    /// Supply a drawer with caller-owned state, independent of the breakpoint.
    Custom(Element),
}

/// Composes application navigation and a main landmark. Supply the page h1 in `children`.
#[component]
pub fn AppShell(
    children: Element,
    #[props(default)] top_nav: Option<Element>,
    #[props(default)] side_nav: Option<Element>,
    #[props(default)] banner: Option<Element>,
    #[props(default)] variant: AppShellVariant,
    #[props(default = LayoutHeight::Fill)] height: LayoutHeight,
    #[props(default)] content_padding: Option<SpacingStep>,
    #[props(default = "Skip to content".to_owned())] skip_label: String,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] mobile_nav: AppShellMobileNav,
) -> Element {
    let owner = use_hook(|| format!("astryx-app-shell-{}", current_scope_id().0));
    let main_id = format!("astryx-app-shell-main-{}", current_scope_id().0);
    let drawer_id = format!("{owner}-drawer");
    let skip_href = format!("#{main_id}");
    let top_nav = top_nav.filter(is_renderable);
    let banner = banner.filter(is_renderable);
    let side_nav = side_nav.filter(is_renderable);
    let has_top_nav = top_nav.is_some();
    let is_fill = height == LayoutHeight::Fill;
    let has_dividers = variant == AppShellVariant::Section;
    let config = match &mobile_nav {
        AppShellMobileNav::Config(config) => config.clone(),
        _ => AppShellMobileConfig::default(),
    };
    let width = config.breakpoint.width();
    let browser_mobile = use_signal(|| None::<(u16, bool)>);
    let is_mobile = width.is_some_and(|width| {
        browser_mobile()
            .filter(|(measured_width, _)| *measured_width == width)
            .map_or(config.default_is_mobile, |(_, matches)| matches)
    });
    let mobile_enabled = matches!(
        mobile_nav,
        AppShellMobileNav::Auto | AppShellMobileNav::Config(_)
    ) && (has_top_nav || side_nav.is_some() || config.content.is_some());
    let show_toggle = is_mobile && mobile_enabled && config.has_toggle;
    let mut internal_open = use_signal(|| false);
    let open = config.is_open.unwrap_or_else(|| internal_open());
    let request_open_change = use_callback(move |next: bool| {
        if !mobile_enabled || !is_mobile || next == open {
            return;
        }
        if config.is_open.is_none() {
            internal_open.set(next);
        }
        if let Some(handler) = config.on_open_change {
            handler.call(next);
        }
    });
    let toggle = use_callback(move |()| request_open_change.call(!open));
    let mobile_state = AppShellMobileState {
        is_mobile,
        is_mobile_nav_enabled: mobile_enabled,
        is_mobile_nav_open: is_mobile && mobile_enabled && open,
        mobile_nav_id: mobile_enabled.then_some(drawer_id),
        toggle_mobile_nav: mobile_enabled.then_some(toggle),
    };

    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let mount = {
        let owner = owner.clone();
        move |_: MountedEvent| {
            if let Some(eval) = *controller.peek() {
                let _ = eval.send(());
            }
            let mut eval = document::eval(concat!(
                include_str!("../utils/shared_resize_observer.js"),
                "\n",
                include_str!("../hooks/scroll_keyboard_delegation.js"),
                "\n",
                include_str!("app_shell.js"),
            ));
            let _ = eval.send(owner.clone());
            controller.set(Some(eval));
            let mut browser_mobile = browser_mobile;
            spawn(async move {
                while let Ok(result) = eval.recv::<(u16, bool)>().await {
                    browser_mobile.set(Some(result));
                }
            });
        }
    };
    let main_overflows =
        use_scroll_region("data-astryx-shell-scroll", owner.clone(), false, is_fill);

    let drawer = match mobile_nav {
        AppShellMobileNav::Custom(drawer) => Some(drawer),
        _ if mobile_enabled && is_mobile => Some(match config.content {
            Some(AppShellMobileContent::Drawer(drawer)) => drawer,
            Some(AppShellMobileContent::Children(content)) => rsx! { MobileNav { {content} } },
            None => {
                let drawer_top = top_nav.clone();
                let drawer_side = side_nav.clone();
                rsx! {
                    MobileNav {
                        div { class: "astryx-app-shell-drawer-slots",
                            TopNavRenderProvider { mode: TopNavRenderMode::Drawer, {drawer_top} }
                            {drawer_side}
                        }
                    }
                }
            }
        }),
        _ => None,
    };
    let mobile_identity = (show_toggle && !has_top_nav)
        .then(|| side_nav.clone())
        .flatten();
    let header = (has_top_nav || banner.is_some() || show_toggle).then(|| rsx! {
        LayoutHeader { role: "banner", class: "astryx-app-shell-header", padding: SpacingStep::Zero,
            has_divider: has_dividers && (has_top_nav || show_toggle),
            {banner}
            if has_top_nav || show_toggle {
                div { class: "astryx-app-shell-top-bar", "data-auto-mobile": (is_mobile && mobile_enabled).then_some("true"),
                    if show_toggle { MobileNavToggle {} }
                    if let Some(top_nav) = top_nav {
                        div { class: "astryx-app-shell-top-nav",
                            TopNavRenderProvider {
                                mode: if is_mobile && mobile_enabled { TopNavRenderMode::MobileBar } else { TopNavRenderMode::Default },
                                {top_nav}
                            }
                        }
                    } else if let Some(identity) = mobile_identity {
                        div { class: "astryx-app-shell-mobile-identity", {identity} }
                    }
                }
            }
        }
    });
    let start = side_nav.filter(|_| !is_mobile).map(|slot| rsx! {
        LayoutPanel { class: "astryx-app-shell-side", padding: SpacingStep::Zero, has_divider: has_dividers,
            {slot}
        }
    });
    let has_corner = variant == AppShellVariant::Elevated && has_top_nav && start.is_some();
    let variant = match variant {
        AppShellVariant::Wash => "wash",
        AppShellVariant::Surface => "surface",
        AppShellVariant::Section => "section",
        AppShellVariant::Elevated => "elevated",
    };
    let scroll_owner = owner.clone();
    rsx! {
        AppShellMobileProvider { state: mobile_state,
            div { class: format!("astryx-app-shell astryx-layout-root {class}"), style,
                "data-astryx-shell": owner, "data-mobile-width": width,
                "data-variant": variant, "data-height": if is_fill { "fill" } else { "auto" },
                "data-content-corner": has_corner.then_some("true"), onmounted: mount,
                a { class: "astryx-app-shell-skip", href: skip_href, "{skip_label}" }
                Layout { height, padding: SpacingStep::Zero, default_has_dividers: false, header, start,
                    LayoutContent { class: "astryx-app-shell-main", id: main_id, role: "main",
                        "data-astryx-shell-scroll": scroll_owner,
                        tabindex: if main_overflows { 0 } else { -1 },
                        is_scrollable: is_fill, padding: content_padding.unwrap_or(SpacingStep::Zero),
                        {children}
                    }
                }
                {drawer}
            }
        }
    }
}
