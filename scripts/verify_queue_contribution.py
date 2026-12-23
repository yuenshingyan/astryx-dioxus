#!/usr/bin/env python3
"""Run focused tests against the staged queue contribution."""

import argparse
import json
import os
import shutil
import signal
import socket
import subprocess
import tempfile
import time
from contextlib import ExitStack, contextmanager
from pathlib import Path
from urllib.error import URLError
from urllib.request import urlopen


BROWSER_TARGETS = {
    "create_animator": ("create_animator", "CREATE_ANIMATOR_URL"),
    "create_animator_model": ("create_animator", "CREATE_ANIMATOR_URL"),
    "create_animator_appearance": ("showcase", "SHOWCASE_URL"),
    "rust_animator": ("rust_animator", "RUST_ANIMATOR_URL"),
    "create_animator_reduction": ("create_animator", "CREATE_ANIMATOR_URL"),
    "create_animator_deck": ("create_animator", "CREATE_ANIMATOR_URL"),
    "progress_bar": ("progress_bar_patterns", "SHOWCASE_URL"),
    "progress_bar_motion": ("progress_bar_patterns", "SHOWCASE_URL"),
    "motion_foundation": ("motion_foundation", "MOTION_FOUNDATION_URL"),
    "motion_foundation_reduction": ("motion_foundation", "MOTION_FOUNDATION_URL"),
    "motion_foundation_compositor": ("motion_foundation", "MOTION_FOUNDATION_URL"),
    "resizable_keyboard_lifecycle": ("resizable_keyboard_lifecycle", "RESIZABLE_KEYBOARD_URL"),
    "resizable_gesture_basis": ("resizable_gesture_basis", "RESIZABLE_GESTURE_BASIS_URL"),
    "use_resizable_single": ("use_resizable_single", "RESIZABLE_SINGLE_URL"),
    "resizable_selection_lifecycle": ("resizable_selection_lifecycle", "RESIZABLE_SELECTION_URL"),
    "resizable_sizing": ("resizable_sizing", "RESIZABLE_SIZING_URL"),
    "resize_basis_measurement": ("resize_basis_measurement", "RESIZE_BASIS_URL"),
    "chat_message_list_acceptance": ("chat_message_list_acceptance", "CHAT_LIST_ACCEPTANCE_URL"),
    "aspect_ratio": ("aspect_ratio", "ASPECT_RATIO_URL"),
    "code": ("code_patterns", "CODE_URL"),
    "create_static_source": ("static_source", "STATIC_SOURCE_URL"),
    "command_palette_with_options": ("command_palette_source", "COMMAND_PALETTE_SOURCE_URL"),
    "heading": ("heading_patterns", "HEADING_URL"),
    "layer_dismissal": ("layer_dismissal", "LAYER_DISMISSAL_URL"),
    "layer_anchor_names": ("text_patterns", "TEXT_URL"),
    "layer_host": ("layer_hosts", "LAYER_HOST_URL"),
    "popover_operations": ("layer_hosts", "LAYER_HOST_URL"),
    "layer_click_boundary": ("layer_click_boundary", "LAYER_CLICK_BOUNDARY_URL"),
    "dialog_layer_boundary": ("dialog_layer_boundary", "DIALOG_LAYER_BOUNDARY_URL"),
    "interactive_card_boundaries": ("interactive_card_boundaries", "INTERACTIVE_CARD_BOUNDARIES_URL"),
    "selectable_card_forced_colors": ("interactive_card_boundaries", "INTERACTIVE_CARD_BOUNDARIES_URL"),
    "spinner": ("spinner", "SPINNER_URL"),
    "stack": ("stack", "STACK_URL"),
    "stack_patterns": ("stack", "STACK_URL"),
    "stack_raster": ("stack", "STACK_URL"),
    "stack_toast": ("stack", "STACK_URL"),
    "text": ("text_patterns", "TEXT_URL"),
    "use_media_query_lifecycle": ("media_query", "USE_MEDIA_QUERY_URL"),
    "use_image_mode_lifecycle": ("image_mode", "IMAGE_MODE_URL"),
    "use_grid_focus_lifecycle": ("grid_focus", "GRID_FOCUS_URL"),
    "use_indicator_focus_ring_lifecycle": ("indicator_focus_ring", "INDICATOR_FOCUS_RING_URL"),
    "use_container_reveal_lifecycle": ("container_reveal", "CONTAINER_REVEAL_URL"),
    "use_table_sticky_columns_lifecycle": ("table_sticky_columns", "TABLE_STICKY_COLUMNS_URL"),
    "use_table_pagination_lifecycle": ("table_pagination", "TABLE_PAGINATION_URL"),
    "use_table_row_status_lifecycle": ("table_row_status", "TABLE_ROW_STATUS_URL"),
    "use_icon_lifecycle": ("use_icon", "USE_ICON_URL"),
    "use_streaming_text": ("markdown_patterns", "USE_STREAMING_TEXT_EXAMPLE_URL"),
}
MANUAL_SUITES = {"stack_published", "tooltip_safari"}
EVIDENCE_DIR = "docs/closure-evidence/"
QUEUE_DIR = ".pi/agent-queues/"


def selection(changed, candidates):
    owners = set()
    implementation = False
    browser_required = False
    for file in changed:
        path = Path(file)
        parts = path.parts
        if parts[0] in {"src", "examples"}:
            implementation = True
            browser_required |= path.suffix == ".js"
            if path.stem not in {"component", "mod", "lib", "showcase"}:
                owners.add(path.stem)
            if len(parts) > 2 and parts[1] != "showcase":
                owners.add(parts[1])
            if parts[:3] == ("src", "table", "plugins") and len(parts) > 4:
                owner = "use_table_" + parts[3]
                owners.update((owner, owner + "_lifecycle"))
        if (file in {"src/layer/layer_host.js", "src/layer/layer_host.rs", "src/layer/mod.rs",
                     "src/private_attributes/layer_portal_boundary.js", "src/private_attributes/layer_root.js",
                     "src/private_attributes/layer_root.rs", "src/private_attributes/mod.rs", "examples/layer_hosts.rs",
                     "src/layer/layer_click_boundary.rs", "examples/layer_click_boundary.rs",
                     "src/layer/popover_operations.js", "src/utils/shared_realm.js",
                     "src/utils/shared_realm_module.js", "scripts/bundle_runtime_modules.py"}
                or parts[:2] == ("src", "hover_card")
                or parts[:3] in {("tests", "fixtures", "layer-host"), ("tests", "fixtures", "layer-click-boundary")}):
            implementation = True
            browser_required = True
            owners.update({"layer_host", "popover_operations", "layer_click_boundary", "dialog", "dialog_layer_boundary", "hover_card", "hover_card_closure",
                           "use_hover_card", "use_hover_card_closure", "selectable_card_layer"})
        if file in {"src/layer/anchor_name.js", "src/layer/truncation_presentation.js",
                    "src/layer/truncation_presentation_module.js", "src/tooltip/use_tooltip.rs",
                    "src/tooltip/pattern_tooltip.rs", "scripts/bundle_runtime_modules.py"}:
            implementation = True
            browser_required = True
            owners.update({"layer_anchor_names", "tooltip_presentation", "text_tooltip", "text",
                           "heading", "button", "icon_button", "link"})
        if (parts[:2] == ("src", "layer") or parts[:2] == ("src", "dialog")
                or parts[:3] == ("src", "hooks", "use_focus_trap")
                or file in {"src/utils/shared_realm.js", "src/utils/shared_realm_module.js", "src/utils/ime.js"}
                or parts[:3] == ("tests", "fixtures", "layer-dismissal")):
            implementation = True
            browser_required = True
            owners.update({"layer_depth", "layer_dismissal", "use_focus_trap", "dialog",
                           "dialog_layer_boundary", "layer_click_boundary",
                           "use_imperative_dialog", "use_imperative_dialog_closure",
                           "use_imperative_alert_dialog_closure", "command_palette", "command_palette_with_options",
                           "alert_dialog", "lightbox", "power_search", "tokenizer", "input_stream",
                           "input_hold_interaction", "dialog_entrance_input", "dialog_naming", "dialog_header_closure"})
        if file in {"examples/dialog_layer_boundary.rs", "tests/dialog_layer_boundary.browser.mjs"}:
            implementation = True
            browser_required = True
            owners.update({"dialog_layer_boundary", "layer_click_boundary", "dialog"})
        if (parts[:2] == ("src", "animator")
                or file in {"examples/create_animator.rs", "examples/rust_animator.rs", "examples/create_animator.js",
                            "examples/showcase/create_animator.js", "examples/showcase/create_animator.rs",
                            "examples/showcase/create_animator_mount.js", "scripts/generate_animator_factory.mjs",
                            "scripts/animator_factory_sources.json"}
                or parts[:3] == ("tests", "fixtures", "animator-factory")):
            implementation = True
            browser_required = True
            owners.update({"create_animator_appearance", "rust_animator", "create_animator", "create_animator_model", "create_animator_reduction", "create_animator_deck",
                           "motion_foundation", "motion_foundation_reduction", "motion_foundation_compositor",
                           "progress_bar", "progress_bar_motion", "typography_animation", "theme",
                           "use_entry_animation", "use_entry_animation_closure"})
        if (parts[:2] == ("src", "motion")
                or file in {"src/utils/dev_warning.js", "src/utils/node_type_module.js",
                            "src/utils/flat_tree_module.js", "src/private_attributes/reduced_motion.js",
                            "examples/motion_foundation.rs", "examples/motion_foundation.js",
                            "examples/progress_bar_patterns.rs",
                            "scripts/generate_motion_foundation.mjs", "scripts/motion_foundation_sources.json"}
                or parts[:2] == ("examples", "motion_foundation")
                or parts[:3] == ("tests", "fixtures", "motion-foundation")):
            implementation = True
            browser_required = True
            owners.update({"create_animator_appearance", "rust_animator", "create_animator", "create_animator_model", "create_animator_reduction", "create_animator_deck",
                           "motion_foundation", "motion_foundation_reduction", "motion_foundation_compositor",
                           "progress_bar", "progress_bar_motion", "typography_animation", "theme",
                           "use_entry_animation", "use_entry_animation_closure"})
        if (parts[:2] == ("src", "resizable")
                or parts[:3] in {("tests", "fixtures", "resizable-basis"),
                                 ("tests", "fixtures", "resizable-sizing"),
                                 ("tests", "fixtures", "resizable-selection"),
                                 ("tests", "fixtures", "resizable-single"),
                                 ("tests", "fixtures", "resizable-gesture"),
                                 ("tests", "fixtures", "resizable-keyboard")}
                or file in {"examples/resize_basis_measurement.rs", "examples/resizable_sizing.rs",
                            "examples/resizable_selection_lifecycle.rs", "examples/use_resizable_single.rs",
                            "examples/resizable_gesture_basis.rs", "examples/resizable_keyboard_lifecycle.rs"}):
            implementation = True
            browser_required = True
            owners.update({"resizable_keyboard_lifecycle", "resizable_gesture_basis", "use_resizable_single", "resizable_selection_lifecycle", "resizable_sizing", "resize_basis_measurement", "resize_handle", "layout_panel"})
        if (parts[:2] == ("src", "list") or file == "examples/showcase/list_item.rs"):
            implementation = True
            browser_required = True
            owners.update({"list", "list_closure", "list_item", "list_item_closure",
                           "list_item_actions", "item", "item_closure"})
        if file.startswith("src/themes/neutral/") or file == "src/theme/component.rs":
            implementation = True
            browser_required = True
            owners.update({"neutral_icons", "theme", "theme_icon_factories", "use_icon",
                           "use_icon_closure", "use_icon_lifecycle", "icon", "icon_button",
                           "code_block", "code_block_closure", "chat_message_list_acceptance_paint"})
        if file in {"src/chat/chat_context.rs", "src/chat/chat_message.rs",
                    "src/chat/chat_message_context.rs", "src/chat/chat_message_list.rs",
                    "src/chat/chat_message_bubble.rs", "src/chat/chat_message_metadata.rs",
                    "examples/showcase/chat_message_list.rs"}:
            implementation = True
            browser_required = True
            owners.update({"chat_message", "chat_message_closure", "chat_message_bubble", "chat_message_metadata",
                           "chat_message_list", "chat_message_list_closure", "chat_message_list_density",
                           "chat_message_list_acceptance", "chat_message_list_acceptance_paint",
                           "chat_layout", "chat_system_message"})
        if (file in {"src/command_palette/command_palette_item.rs", "src/command_palette/command_palette_item.js",
                     "src/command_palette/command_palette_context.rs", "src/command_palette/component.rs",
                     "src/command_palette/with_options.rs", "src/command_palette/source_list.js",
                     "examples/showcase/command_palette_item.rs", "assets/styles/components/command-palette.css"}
                or parts[:3] == ("tests", "fixtures", "command-palette-item")):
            implementation = True
            browser_required = True
            owners.update({"command_palette_item", "command_palette_item_acceptance", "command_palette_item_closure",
                           "command_palette", "command_palette_with_options", "command_palette_group",
                           "command_palette_group_closure", "use_press_feedback"})
        if file in {"src/command_palette/source_list.js", "src/command_palette/with_options.rs",
                    "src/typeahead/base_typeahead/search.rs", "src/typeahead/create_static_source.rs"}:
            owners.add("command_palette_with_options")
        if file in {"src/hooks/use_announce_rendered_text/mod.rs",
                    "src/hooks/use_announce_rendered_text/use_announce_rendered_text.js"}:
            owners.update({"command_palette_with_options", "announcement", "spinner", "text"})
        if file in {"src/theme/component.rs", "src/theme/define_theme.rs", "src/theme/use_theme.rs",
                    "src/icon/global_icon_registry.rs", "src/icon/icon.rs", "src/icon/use_icon.rs",
                    "assets/styles/theme/tokens.css"}:
            owners.update({"theme_icon_factories", "use_table_row_status_closure",
                           "use_table_row_status", "use_table_row_status_lifecycle"})
        if file in {"src/theme/theme_registry.rs", "src/theme/use_theme.rs", "src/theme/root_theme_name.js",
                    "src/icon/use_icon.rs", "src/icon/icon.rs", "src/icon/global_icon_registry.rs"}:
            owners.update({"use_icon", "use_icon_closure", "use_icon_lifecycle"})
        if file in {"src/command_palette/command_palette_group.rs", "examples/showcase/command_palette_group.rs",
                    "assets/styles/components/command-palette.css"}:
            owners.update({"command_palette_group", "command_palette_group_closure"})
        if parts[:3] == ("tests", "fixtures", "command-palette-group-closure"):
            implementation = True
            browser_required = True
            owners.update({"command_palette_group", "command_palette_group_closure"})
        if parts[:3] in {("tests", "fixtures", "row-status"), ("tests", "fixtures", "use-icon")}:
            implementation = True
            browser_required = True
            owners.update({"use_icon", "use_icon_closure", "use_icon_lifecycle"})
        if parts[:3] == ("tests", "fixtures", "row-status"):
            implementation = True
            browser_required = True
            owners.update({"use_table_row_status", "use_table_row_status_closure",
                           "use_table_row_status_lifecycle"})
        if file == "assets/styles/theme/tokens.css":
            implementation = True
            browser_required = True
        if parts[:3] == ("assets", "styles", "components"):
            implementation = True
            browser_required = True
            owners.add(path.stem.replace("-", "_"))
        if parts[:3] == ("assets", "styles", "hooks"):
            implementation = True
            browser_required = True
            owner = "use_" + path.stem.replace("-", "_")
            owners.update((owner, owner + "_lifecycle"))

    rust, browser = set(), set()
    for file in candidates:
        path = Path(file)
        if path.parent != Path("tests") or not file.endswith((".rs", ".browser.mjs")):
            continue
        name = path.name.removesuffix(".rs").removesuffix(".browser.mjs")
        if file not in changed and name not in owners:
            continue
        if file.endswith(".rs"):
            rust.add(name)
        elif name not in MANUAL_SUITES:
            browser.add(name)
    return implementation, browser_required, sorted(rust), sorted(browser)


def probe(url):
    try:
        with urlopen(url, timeout=1) as response:
            return response.status == 200
    except (OSError, URLError):
        return False


def wait_for(process, url, log, marker=None, timeout=240):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline and process.poll() is None:
        if (marker is None or marker in log.read_text(errors="replace")) and probe(url):
            return
        time.sleep(1)
    raise RuntimeError(f"Preview or browser did not start: {url}\n{log.read_text(errors='replace')[-4000:]}")


def stop(process):
    if process.poll() is not None:
        return
    os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait()


@contextmanager
def preview(example, env, temp):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    url = f"http://127.0.0.1:{port}"
    log = temp / "preview.log"
    with log.open("w") as output:
        server = subprocess.Popen(
            ["dx", "serve", "--example", example, "--web", "--locked", "--offline",
             "--addr", "127.0.0.1", "--port", str(port), "--open", "false", "--watch", "false"],
            stdout=output, stderr=subprocess.STDOUT, env=env, start_new_session=True,
        )
        try:
            wait_for(server, url, log, "Build completed")
            yield url
        finally:
            stop(server)


def wait_for_chrome(process, profile, log, timeout=30):
    active_port = profile / "DevToolsActivePort"
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline and process.poll() is None:
        try:
            port_line, newline, _ = active_port.read_bytes().partition(b"\n")
        except FileNotFoundError:
            pass
        else:
            # An incomplete write must not send the probe to a partial port number.
            port = int(port_line) if newline and port_line.isdigit() else 0
            if 0 < port <= 65535:
                cdp_url = f"http://127.0.0.1:{port}"
                if probe(f"{cdp_url}/json/version"):
                    return cdp_url
        time.sleep(0.1)
    raise RuntimeError(
        f"Chrome CDP did not become ready via {active_port}\n{log.read_text(errors='replace')[-4000:]}"
    )


@contextmanager
def launch_chrome(temp, env):
    executable = env.get("CHROME_BIN") or shutil.which("google-chrome") or (
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    )
    profile = temp / "chrome"
    log = temp / "chrome.log"
    with log.open("w") as output:
        chrome = subprocess.Popen(
            [executable, "--headless=new", "--remote-debugging-address=127.0.0.1",
             "--remote-debugging-port=0", f"--user-data-dir={profile}", "about:blank"],
            stdout=output, stderr=subprocess.STDOUT, start_new_session=True,
        )
        try:
            yield wait_for_chrome(chrome, profile, log)
        finally:
            stop(chrome)


def run_browser_suite(name, example, env):
    print(f"Browser: {name} ({example})", flush=True)
    # This static matrix performs 104 compositor captures. Its process resource
    # budget is not a product latency assertion; keep every pixel check intact.
    timeout = 120 if name == "table_header_cell_closure" else 75
    subprocess.run(["node", f"tests/{name}.browser.mjs"], check=True, timeout=timeout, env=env)


def run_browser(suites, env):
    groups = {}
    for name in suites:
        example, variable = BROWSER_TARGETS.get(name, ("showcase", "SHOWCASE_URL"))
        groups.setdefault(example, []).append((name, variable))
    with tempfile.TemporaryDirectory() as directory, ExitStack() as browser_stack:
        temp = Path(directory)
        cdp_url = None
        for example, tests in groups.items():
            with preview(example, env, temp) as url:
                if cdp_url is None:
                    cdp_url = browser_stack.enter_context(launch_chrome(temp, env))
                for name, variable in tests:
                    run_browser_suite(name, example, {**env, variable: url, "CDP_URL": cdp_url})


def git_paths(command, *args):
    return set(subprocess.check_output(["git", command, "-z", *args], text=True).split("\0")) - {""}


def verify_selection(changed, tracked, name="staged contribution", explicit=((), ())):
    implementation, browser_required, rust, browser = selection(changed, tracked)
    rust = sorted(set(rust).union(explicit[0]))
    browser = sorted(set(browser).union(explicit[1]))
    if browser_required and not browser:
        raise ValueError(f"No focused browser suite selected for JS or CSS changes in {name}. Add a browser regression test.")
    if implementation and not rust and not browser:
        raise ValueError(f"No focused suite selected for {name}. Add a Rust or browser regression test.")
    return rust, browser


def git_text(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def merge_tips():
    merge_head = Path(git_text("rev-parse", "--git-path", "MERGE_HEAD"))
    return merge_head.read_text().split() if merge_head.is_file() else []


def tip_changes(tip):
    base = git_text("merge-base", "HEAD", tip)
    return git_paths("diff", "--no-renames", "--name-only", base, tip)


def verify_batch_coverage(tracked):
    tips = merge_tips()
    if len(tips) < 2:
        return
    # A neighbor's test must not make an untested assignment eligible.
    for tip in tips:
        verify_selection(tip_changes(tip), tracked, f"batch contribution {tip[:8]}")


def git_blob(ref):
    try:
        return subprocess.check_output(["git", "show", ref])
    except subprocess.CalledProcessError as error:
        raise ValueError(f"Cannot read {ref}; expected a Git blob.") from error


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"duplicate key {key!r}")
        result[key] = value
    return result


def invalid_json_constant(value):
    raise ValueError(f"invalid constant {value}")


def read_json(blob, source):
    try:
        return json.loads(blob.decode("utf-8"), object_pairs_hook=unique_object,
                          parse_constant=invalid_json_constant)
    except ValueError as error:
        raise ValueError(f"Invalid JSON in {source}: {error}") from error


def string_list(value):
    return isinstance(value, list) and all(isinstance(item, str) and item.strip() for item in value)


def queue_requirements():
    assignments = {}
    for path in sorted(git_paths("ls-tree", "-r", "--name-only", "HEAD", "--", QUEUE_DIR)):
        if Path(path).parent != Path(QUEUE_DIR) or not Path(path).match("agent-*.json"):
            continue
        ref = f"HEAD:{path}"
        plan = read_json(git_blob(ref), ref)
        if not isinstance(plan, list):
            raise ValueError(f"Expected an assignment array in {ref}.")
        for entry in plan:
            assignment = entry.get("id") if isinstance(entry, dict) else None
            if not isinstance(assignment, str) or not assignment.strip():
                raise ValueError(f"Expected an assignment ID in {ref}.")
            requirements = entry.get("requirements")
            if not string_list(requirements) or len(set(requirements)) != len(requirements):
                raise ValueError(f"Expected unique requirement IDs for {assignment} in {ref}.")
            if assignment in assignments:
                raise ValueError(f"Duplicate assignment ID {assignment!r} in committed queue plans.")
            assignments[assignment] = set(requirements)
    return assignments


def evidence_paths(changed):
    return {path for path in changed if path.startswith(EVIDENCE_DIR) and path.endswith(".json")}


def evidence_suites(blob, path, assignments, tracked):
    report = read_json(blob, path)
    if not isinstance(report, dict) or report.keys() != {"assignment", "requirements", "rust", "browser"}:
        raise ValueError(f"{path}: expected exactly the assignment, requirements, rust, and browser fields.")
    assignment = report["assignment"]
    if Path(path).parent != Path(EVIDENCE_DIR) or assignment != Path(path).name.removesuffix(".json"):
        raise ValueError(f"{path}: assignment must match the evidence filename.")
    if assignment not in assignments:
        raise ValueError(f"{path}: unknown assignment {assignment!r} in committed queue plans.")
    summaries = report["requirements"]
    if not isinstance(summaries, dict) or any(
        not isinstance(summary, str) or not summary.strip() for summary in summaries.values()
    ):
        raise ValueError(f"{path}: requirements must map IDs to nonempty evidence summaries.")
    missing = assignments[assignment] - summaries.keys()
    unexpected = summaries.keys() - assignments[assignment]
    if missing or unexpected:
        raise ValueError(f"{path}: requirement IDs differ from the committed queue plan "
                         f"(missing: {', '.join(sorted(missing)) or 'none'}; "
                         f"unexpected: {', '.join(sorted(unexpected)) or 'none'}).")
    for kind, suffix in (("rust", ".rs"), ("browser", ".browser.mjs")):
        if not string_list(report[kind]):
            raise ValueError(f"{path}: {kind} must be an array of suite names.")
        for name in report[kind]:
            if name in MANUAL_SUITES:
                raise ValueError(f"{path}: {name!r} is a manual suite.")
            if "/" in name or f"tests/{name}{suffix}" not in tracked:
                raise ValueError(f"{path}: unknown tracked {kind} suite {name!r}.")
    if not report["rust"] and not report["browser"]:
        raise ValueError(f"{path}: declare at least one executable suite.")
    return report["rust"], report["browser"]


def verify_closure_selection(changed, tracked):
    tips = merge_tips()
    contributions = ((tip, tip_changes(tip)) for tip in tips) if tips else [(None, changed)]
    staged_reports = evidence_paths(changed)
    seen = set()
    assignments = None
    rust, browser = set(), set()
    for tip, paths in contributions:
        if not paths:
            continue
        name = f"merge contribution {tip[:8]}" if tip else "staged contribution"
        reports = evidence_paths(paths)
        if len(reports) != 1:
            raise ValueError(f"{name}: expected exactly one changed {EVIDENCE_DIR}<assignment_id>.json "
                             f"(found {len(reports)}).")
        path = reports.pop()
        if path in seen or path not in staged_reports:
            raise ValueError(f"{name}: {path} must be a distinct staged closure evidence report.")
        blob = git_blob(f":{path}")
        # Validate what the worker supplied and what will be committed, not the working tree.
        if tip and git_blob(f"{tip}:{path}") != blob:
            raise ValueError(f"{name}: {path} differs from the worker's closure evidence report.")
        if assignments is None:
            assignments = queue_requirements()
        worker_rust, worker_browser = evidence_suites(blob, path, assignments, tracked)
        verify_selection(paths, tracked, name, (worker_rust, worker_browser))
        seen.add(path)
        rust.update(worker_rust)
        browser.update(worker_browser)
    if staged_reports - seen:
        raise ValueError(f"Unexpected staged closure evidence: {', '.join(sorted(staged_reports - seen))}.")
    return verify_selection(changed, tracked, explicit=(rust, browser))


def run_native_suites(rust, browser, env):
    # The boundary's private composition tests are library tests, not integration
    # binaries. A --test-only command would silently omit this required proof.
    if "layer_click_boundary" in browser:
        subprocess.run(["cargo", "test", "--locked", "--offline", "--lib",
                        "layer::layer_click_boundary::tests"], check=True, env=env)
    if "command_palette_item_acceptance" in browser:
        subprocess.run(["cargo", "test", "--locked", "--offline", "--lib",
                        "command_palette::command_palette_item::tests"], check=True, env=env)
    if rust:
        subprocess.run(["cargo", "test", "--locked", "--offline", *(
            arg for name in rust for arg in ("--test", name)
        )], check=True, env=env)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List selected suites without running them.")
    parser.add_argument("--require-closure-evidence", action="store_true",
                        help="Require a complete staged closure evidence report per contribution.")
    args = parser.parse_args()
    changed = git_paths("diff", "--cached", "--no-renames", "--name-only")
    tracked = git_paths("ls-files", "tests")
    try:
        if args.require_closure_evidence:
            rust, browser = verify_closure_selection(changed, tracked)
        else:
            verify_batch_coverage(tracked)
            rust, browser = verify_selection(changed, tracked)
    except ValueError as error:
        parser.exit(1, f"{error}\n")
    print(f"Focused Rust: {', '.join(rust) or 'none'}; browser: {', '.join(browser) or 'none'}", flush=True)
    if "layer_click_boundary" in browser:
        print("Focused library unit filter: layer::layer_click_boundary::tests", flush=True)
    if "command_palette_item_acceptance" in browser:
        print("Focused library unit filter: command_palette::command_palette_item::tests", flush=True)
    if args.list:
        return
    env = {**os.environ, "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": "2",
           "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
           "CARGO_TARGET_DIR": str(Path.cwd() / "target")}
    run_native_suites(rust, browser, env)
    if browser:
        run_browser(browser, env)


if __name__ == "__main__":
    def interrupted(_signal, _frame):
        raise SystemExit("Verification interrupted.")

    signal.signal(signal.SIGTERM, interrupted)
    main()
