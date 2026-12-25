use web_sys::js_sys::Reflect;
use web_sys::{
    Element, FocusOptions, HtmlElement, KeyboardEvent, MouseEvent, MouseEventInit, PointerEvent,
};

use crate::hooks::use_list_focus::menu_destination;

use super::menu_platform::{
    closest, computed, field, has_rects, html, matches, query_html, scroll_nearest,
};

pub(crate) const ACTION_ROW: &str = ".astryx-dropdown-menu-item--action[role=menuitem]";
pub(crate) const BRANCH: &str = "[data-dropdown-sub-menu-trigger]";
pub(crate) const ROW: &str = "[role=menuitem],[role=menuitemcheckbox],[role=menuitemradio]";
const SURFACE: &str = "[data-menu-list],.astryx-context-menu";

pub(crate) fn owns(surface: &Element, node: &Element) -> bool {
    closest(node, SURFACE).as_ref() == Some(surface)
}

pub(crate) fn row_of(surface: &Element, node: &Element) -> Option<Element> {
    owns(surface, node).then(|| closest(node, ROW)).flatten()
}

pub(crate) fn level_of(node: &Element) -> Option<Element> {
    closest(node, "[role=menu]")
}

pub(crate) fn disabled(node: &Element) -> bool {
    matches(node, ":disabled,[aria-disabled=true]")
}

pub(crate) fn visible(node: &Element, checks_aria_hidden: bool) -> bool {
    let hidden = if checks_aria_hidden {
        "[hidden],[inert],[aria-hidden=true]"
    } else {
        "[hidden],[inert]"
    };
    has_rects(node)
        && closest(node, hidden).is_none()
        && computed(node, "visibility").as_deref() == Some("visible")
}

pub(crate) fn rows(list: &Element, checks_aria_hidden: bool) -> Vec<HtmlElement> {
    query_html(list, ROW)
        .into_iter()
        .filter(|row| level_of(row).as_ref() == Some(list) && visible(row, checks_aria_hidden))
        .collect()
}

pub(crate) fn plain_label(row: &HtmlElement) -> String {
    row.get_attribute("aria-label")
        .or_else(|| row.text_content())
        .unwrap_or_default()
}

pub(crate) fn focus(node: &Element) {
    if let Some(node) = html(node) {
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = node.focus_with_options(&options);
    }
}

pub(crate) fn move_within(
    event: &KeyboardEvent,
    list: &Element,
    row: Option<&Element>,
    label: impl Fn(&HtmlElement) -> String,
) -> bool {
    if has_command_modifier(event) {
        return false;
    }
    let items = rows(list, true);
    let index = items.iter().position(|item| Some(item.as_ref()) == row);
    let Some(next) = menu_destination(list, &items, index, &event.key(), label) else {
        return false;
    };
    event.prevent_default();
    focus(next);
    scroll_nearest(next);
    true
}

pub(crate) fn has_command_modifier(event: &KeyboardEvent) -> bool {
    event.alt_key() || event.ctrl_key() || event.meta_key()
}

pub(crate) fn is_activation(event: &KeyboardEvent) -> bool {
    matches!(event.key().as_str(), "Enter" | " ")
}

pub(crate) fn activate_row(row: Option<&Element>, event: &KeyboardEvent) {
    if let Some(row) = row.filter(|row| matches(row, ACTION_ROW)) {
        activate_action(row, event);
        return;
    }
    let row = row.filter(|row| !disabled(row));
    if event.key() == "Enter" && !event.repeat() && row.is_some_and(|row| matches(row, "a[href]")) {
        return;
    }
    event.prevent_default();
    if !event.repeat()
        && let Some(row) = row.and_then(html)
    {
        row.click();
    }
}

pub(crate) fn activate_action(row: &Element, event: &KeyboardEvent) {
    event.prevent_default();
    if event.repeat() || disabled(row) {
        return;
    }
    let options = click_options();
    options.set_alt_key(event.alt_key());
    options.set_ctrl_key(event.ctrl_key());
    options.set_shift_key(event.shift_key());
    options.set_meta_key(event.meta_key());
    dispatch_click(row, &options);
}

fn click_options() -> MouseEventInit {
    let options = MouseEventInit::new();
    options.set_bubbles(true);
    options.set_cancelable(true);
    options.set_composed(true);
    options
}

fn dispatch_click(row: &Element, options: &MouseEventInit) {
    // Dispatch a native click so anchors keep their browser default action.
    if let Ok(event) = MouseEvent::new_with_mouse_event_init_dict("click", options) {
        let _ = row.dispatch_event(&event);
    }
}

pub(crate) fn release_click(row: &Element, event: &PointerEvent, includes_screen: bool) {
    let options = click_options();
    options.set_button(event.button());
    let copy_coordinate = |name: &str| {
        let _ = Reflect::set(options.as_ref(), &name.into(), &field(event.as_ref(), name));
    };
    copy_coordinate("clientX");
    copy_coordinate("clientY");
    options.set_alt_key(event.alt_key());
    options.set_ctrl_key(event.ctrl_key());
    options.set_shift_key(event.shift_key());
    options.set_meta_key(event.meta_key());
    if includes_screen {
        copy_coordinate("screenX");
        copy_coordinate("screenY");
    }
    dispatch_click(row, &options);
}

pub(crate) fn focus_on_hover(row: &Element, event: &PointerEvent) {
    if event.pointer_type() == "mouse"
        && !disabled(row)
        && row
            .owner_document()
            .and_then(|doc| doc.active_element())
            .as_ref()
            != Some(row)
    {
        focus(row);
    }
}
