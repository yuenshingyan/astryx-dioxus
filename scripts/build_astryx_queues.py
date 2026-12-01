#!/usr/bin/env python3
"""Generate the ten standalone queues from the current Astryx checklist."""

import argparse
import json
import re
import subprocess
from pathlib import Path

from index_astryx_tasks import AGENTS, PIN, PLAN, ROOT, build, inventory

QUEUE_DIR = ROOT / ".pi/agent-queues"
SETTINGS = ROOT / ".pi/agent-queues.json"
SETTINGS_CONTENT = {
    "version": 2,
    "checkConcurrency": 2,
    "integrationBatchSize": 2,
    "agents": AGENTS,
    "prepare": [["python3", "scripts/bundle_styles.py"]],
    "generated": ["assets/astryx.css"],
    "checks": [
        ["python3", "scripts/bundle_styles.py", "--check"],
        ["cargo", "fmt", "--check"],
        ["env", "CARGO_INCREMENTAL=0", "CARGO_BUILD_JOBS=2", "CARGO_PROFILE_DEV_DEBUG=0",
         "cargo", "check", "--locked", "--offline", "--target-dir", "target", "--target",
         "wasm32-unknown-unknown", "--examples"],
        ["python3", "scripts/verify_queue_contribution.py"],
    ],
    "cleanup": [["cargo", "clean", "--target-dir", "target"]],
}

# These are repository module locations, not changes to upstream API ownership.
FAMILIES = {
    "avatar": "AvatarStatusDot",
    "avatar_group": "AvatarGroupOverflow",
    "bottom_sheet": "BottomSheetSwitcher",
    "breadcrumbs": "BreadcrumbItem",
    "chat": "Chat",
    "checkbox_list": "CheckboxListItem",
    "collapsible": "CollapsibleGroup useCollapsible",
    "command_palette": "CommandPalette",
    "context_menu": "ContextMenu",
    "dialog": "DialogHeader useImperativeDialog",
    "drawer": "DrawerHeader",
    "dropdown_menu": "DropdownMenu",
    "field": "FieldLabel",
    "grid": "GridSpan",
    "i18n": "InternationalizationProvider useCollator useDirection useLocale useTranslator",
    "indicator": "CheckboxIndicator CheckIndicator RadioIndicator useIndicatorFocusRing",
    "input_group": "InputGroupText",
    "layer": "LayerProvider useLayer",
    "layout": "Layout",
    "link": "LinkProvider useLinkComponent useLinkify",
    "list": "ListItem",
    "metadata_list": "MetadataListItem",
    "mobile_nav": "MobileNavToggle",
    "nav_menu": "NavHeadingMenu",
    "radio_list": "RadioListItem",
    "resizable": "ResizeHandle useResizable",
    "rich_text": "RichText",
    "segmented_control": "SegmentedControlItem",
    "selector": "SelectorOption",
    "side_nav": "SideNav",
    "stack": "StackItem",
    "stepper": "Step",
    "tab_list": "Tab TabMenu",
    "table": "Table useTable",
    "theme": "MediaTheme SyntaxTheme useTheme useThemeName",
    "toggle_button": "ToggleButtonGroup",
    "top_nav": "TopNav",
    "typeahead": "BaseTypeahead TypeaheadItem useTypeahead",
}
SUPPORT_OWNERS = {
    "useAppShellMobile": "app_shell", "useCalendarConstraints": "calendar",
    "useCalendarDays": "calendar", "useCalendarNavigation": "calendar",
    "useImperativeAlertDialog": "alert_dialog", "useHoverCard": "hover_card",
    "useOutlineFromDOM": "outline", "useOutlineFromMarkdown": "outline",
    "useOverlay": "overlay", "usePopover": "popover", "useCombobox": "typeahead",
    "useToast": "toast", "useTooltip": "tooltip", "useIcon": "icon",
    "useLightbox": "lightbox", "useMultiCombobox": "multi_selector",
    "usePowerSearchConfig": "power_search", "useSnapPaging": "carousel",
    "useStreamingText": "markdown",
}
HOLDS = {
    "RichTextEditor": "The pinned Lexical runtime and Dioxus bridge need approval.",
    "RichTextEditorAutoLinkPlugin": "Requires the approved RichTextEditor runtime and composer.",
    "RichTextEditorToolbar": "Requires the approved RichTextEditor runtime and composer.",
}
# This sheet also references other components in cross-component selectors.
# Reserve it for its owners, not every component it references.
ITEM_TOOLBAR_CHAT_STYLE = "assets/styles/components/item-list-toolbar-chat.css"
STYLE_OWNERS = {ITEM_TOOLBAR_CHAT_STYLE: {"chat", "item", "list", "toolbar"}}
NOTES = {
    "RichTextView": "Review preserved RichTextView contributions before writing replacement code.",
    "Outline": "Review the preserved Outline contribution before writing replacement code.",
    "SideNav": "Do not import a submenu module until its owner supplies it and it compiles.",
    "SideNavItem": "Do not import a submenu module until its owner supplies it and it compiles.",
    "Calendar": "The first-weekday choice needs an approved compatible public API. Do not change that API.",
    "Carousel": "Hold the hook-valued paging and onboarding recipe until useSnapPaging and a compatible attachment API exist.",
    "BreadcrumbItem": "The missing menu trigger and sizing contracts require a shared More Menu decision.",
    "Toast": "Modal rehosting depends on a shared modal outlet registry. Do not implement a Toast-only substitute.",
}


def snake(name):
    name = re.sub(r"([A-Z]+)([A-Z][a-z])", r"\1_\2", name)
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", name).lower()


def source_scope(entry, tracked):
    ident = entry["id"]
    stem = snake(ident)
    local = f"src/{stem}/"
    if ident in SUPPORT_OWNERS:
        return f"src/{SUPPORT_OWNERS[ident]}/"
    if any(path.startswith(local) for path in tracked):
        return local
    matches = [(member, owner) for owner, family in FAMILIES.items()
               for member in family.split() if ident.startswith(member)]
    if matches:
        _, owner = max(matches, key=lambda match: len(match[0]))
        return f"src/{owner}/"
    if entry["kind"] == "support":
        return "src/hooks/"
    return local


def scope(entry, tracked, styles):
    stem = snake(entry["id"])
    owner = source_scope(entry, tracked)
    family = owner.split("/")[1]
    paths = {owner, f"tests/{stem}.rs", f"tests/{stem}.browser.mjs",
             f"docs/{stem.replace('_', '-')}-port.md", f"examples/showcase/{stem}.rs"}
    if not any(path.startswith(owner) for path in tracked) or entry["kind"] == "support" or stem.startswith("rich_text"):
        paths.add("src/lib.rs")
    if entry["kind"] == "support":
        for suffix in (".rs", ".js", "/"):
            paths.add(f"src/utils/{stem}{suffix}")
    for path in tracked:
        for prefix in ("tests/", "docs/", "examples/"):
            if not path.startswith(prefix):
                continue
            relative = Path(path).stem.replace("-", "_")
            if any(relative == name or relative.startswith((f"{name}_", f"{name}.")) for name in (stem, family)):
                paths.add(path)
    if entry["kind"] == "component" and f"examples/showcase/{stem}.rs" not in tracked:
        paths.add("examples/showcase.rs")
    selectors = {name.replace("_", "-") for name in (stem, family) if name not in ("hooks", "utils")}
    for path, content in styles.items():
        if path in STYLE_OWNERS:
            if stem in STYLE_OWNERS[path] or family in STYLE_OWNERS[path]:
                paths.add(path)
            continue
        if any(re.search(rf"\.astryx-{name}(?=--|__|[^a-z0-9_-]|$)", content) for name in selectors):
            paths.add(path)
    return sorted(paths)


def assignment(entry, paths):
    ident = entry["id"]
    tasks = entry["tasks"]
    instructions = [
        f"Own {entry['title']} ({ident}) and only the requirements below from COMPONENT_CHECKLIST.md.",
        f"Read AGENTS.md and the upstream source at {PIN} before changing behavior.",
        "Inspect existing code and saved work first. Do not reimplement behavior that already exists.",
        "Implement missing behavior and named examples. Record verification-only and blocked items separately.",
        "Keep the checklist open. Do not edit the checklist, shared README, task index, or queue plans.",
        "Add or extend focused regression tests for changed behavior. Use a browser test for behavior that requires a DOM or layout.",
        "Do not start a browser or Rust build. The coordinator runs the focused tests and regenerates assets/astryx.css.",
        "Report what the tests cover and which manual or visual checks remain open. Do not claim an unrun test passed.",
        "If a required file is outside your assigned paths, report the exact file. Do not edit it.",
    ]
    if ident in NOTES:
        instructions.append(NOTES[ident])
    instructions.extend(f"- {task['id']}: {task['text']}" for task in tasks)
    if not tasks:
        instructions.append("Review the unchecked parent entry and identify its remaining gate.")
    item = dict(id=ident, instructions="\n".join(instructions), paths=paths,
                requirements=[task["id"] for task in tasks])
    if reason := HOLDS.get(ident, entry.get("hold")):
        item["hold"] = reason
    return item


def render(value):
    return json.dumps(value, ensure_ascii=False, indent=2) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Check coverage without writing files.")
    args = parser.parse_args()
    if SETTINGS.exists() and json.loads(SETTINGS.read_text()).get("planPurpose") == "component-closure":
        parser.exit(1, "Closure plans are active. Use python3 -B scripts/build_astryx_closure_queues.py.\n")
    entries = inventory((ROOT / "COMPONENT_CHECKLIST.md").read_text())
    old_index = json.loads(PLAN.read_text())["agents"]
    previous = {
        agent: json.loads(path.read_text()) if (path := QUEUE_DIR / f"{agent}.json").exists() else []
        for agent in AGENTS
    }
    known = {item["id"] for queue in old_index.values() for item in queue}
    for agent, queue in previous.items():
        old_index[agent].extend(item for item in queue if item["id"] not in known and "requirements" in item)
    plan = build(entries, old_index)["agents"]
    tracked = set(subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT, text=True).split("\0"))
    styles = {path: (ROOT / path).read_text() for path in sorted(tracked)
              if path.startswith("assets/styles/components/") and path.endswith(".css")}
    generated = {SETTINGS: render(SETTINGS_CONTENT)}
    for agent, queue in plan.items():
        path = QUEUE_DIR / f"{agent}.json"
        prior = {item["id"]: item for item in previous[agent]}
        items = []
        for entry in queue:
            item = assignment(entry, scope(entry, tracked, styles))
            old = prior.get(item["id"], {})
            if old.get("result"):
                # Do not silently dispatch completed or failed work after a refresh.
                item["result"] = old["result"]
            items.append(item)
        generated[path] = render(items)
    stale = [str(path.relative_to(ROOT)) for path, text in generated.items()
             if not path.exists() or path.read_text() != text]
    if args.check and stale:
        parser.exit(1, "Queue plans are stale: " + ", ".join(stale) + "\n")
    if not args.check:
        QUEUE_DIR.mkdir(exist_ok=True)
        for path, text in generated.items():
            path.write_text(text)
    print(f"Assigned {len(entries)} entries and {sum(len(entry['tasks']) for entry in entries)} open requirements to {len(AGENTS)} agents.")


if __name__ == "__main__":
    main()
