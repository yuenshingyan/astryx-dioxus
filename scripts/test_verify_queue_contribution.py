import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, call, patch

from verify_queue_contribution import (
    BROWSER_TARGETS, evidence_suites, launch_chrome, run_browser, run_browser_suite, run_native_suites,
    selection, verify_batch_coverage, wait_for_chrome,
)


class SelectionTests(unittest.TestCase):
    def test_motion_foundation_keeps_native_and_browser_consumer_union(self):
        names = sorted(["create_animator_appearance", "rust_animator", "create_animator", "create_animator_model", "create_animator_reduction", "create_animator_deck",
                        "motion_foundation", "motion_foundation_reduction", "motion_foundation_compositor",
                        "progress_bar", "progress_bar_motion", "typography_animation", "theme",
                        "use_entry_animation", "use_entry_animation_closure"])
        native = ["create_animator", "progress_bar", "theme", "typography_animation", "use_entry_animation"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {
            f"tests/{name}.rs" for name in native}
        for path in ["src/animator/create_animator.js", "src/animator/create_animator.rs", "src/motion/runtime_modules.rs", "examples/rust_animator.rs", "scripts/generate_animator_factory.mjs",
                     "scripts/animator_factory_sources.json", "examples/create_animator.rs",
                     "examples/create_animator.js", "examples/showcase/create_animator.js",
                     "examples/showcase/create_animator.rs", "examples/showcase/create_animator_mount.js",
                     "tests/fixtures/animator-factory/server-contract.mjs",
                     "src/motion/animator.js", "src/motion/uikit/timing.js",
                     "src/motion/uikit/timing_module.js", "src/utils/dev_warning.js",
                     "src/utils/flat_tree_module.js", "src/utils/node_type_module.js",
                     "src/private_attributes/reduced_motion.js", "examples/motion_foundation.rs",
                     "examples/motion_foundation.js", "examples/progress_bar_patterns.rs",
                     "scripts/motion_foundation_sources.json",
                     "scripts/generate_motion_foundation.mjs", "examples/motion_foundation/runtime_modules.rs",
                     "tests/fixtures/motion-foundation/upstream/motion/spring.ts"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, native, names))
        for name in ["create_animator", "create_animator_model", "create_animator_reduction", "create_animator_deck"]:
            self.assertEqual(BROWSER_TARGETS[name], ("create_animator", "CREATE_ANIMATOR_URL"))
        self.assertEqual(BROWSER_TARGETS["rust_animator"], ("rust_animator", "RUST_ANIMATOR_URL"))
        self.assertEqual(BROWSER_TARGETS["create_animator_appearance"], ("showcase", "SHOWCASE_URL"))
        self.assertEqual(BROWSER_TARGETS["progress_bar"], ("progress_bar_patterns", "SHOWCASE_URL"))
        self.assertEqual(BROWSER_TARGETS["progress_bar_motion"], ("progress_bar_patterns", "SHOWCASE_URL"))
        for name in ["motion_foundation", "motion_foundation_reduction", "motion_foundation_compositor"]:
            self.assertEqual(BROWSER_TARGETS[name], ("motion_foundation", "MOTION_FOUNDATION_URL"))

    def test_resizable_keyboard_runs_keyboard_and_existing_consumers(self):
        names = ["layout_panel", "resizable_gesture_basis", "resizable_keyboard_lifecycle",
                 "resizable_selection_lifecycle", "resizable_sizing", "resize_basis_measurement",
                 "resize_handle", "use_resizable_single"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/use_resizable_single.rs"}
        for path in ["src/resizable/resize_gesture.rs", "src/resizable/use_resizable.rs",
                     "examples/resizable_keyboard_lifecycle.rs", "tests/fixtures/resizable-keyboard/source.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["use_resizable_single"], names))
        self.assertEqual(BROWSER_TARGETS["resizable_keyboard_lifecycle"],
                         ("resizable_keyboard_lifecycle", "RESIZABLE_KEYBOARD_URL"))

    def test_resizable_gesture_runs_both_entry_points_and_existing_consumers(self):
        names = ["layout_panel", "resizable_gesture_basis", "resizable_selection_lifecycle",
                 "resizable_sizing", "resize_basis_measurement", "resize_handle", "use_resizable_single"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/use_resizable_single.rs"}
        for path in ["src/resizable/create_resizable.rs", "src/resizable/use_resizable.rs",
                     "examples/resizable_gesture_basis.rs", "tests/fixtures/resizable-gesture/source.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["use_resizable_single"], names))
        self.assertEqual(BROWSER_TARGETS["resizable_gesture_basis"],
                         ("resizable_gesture_basis", "RESIZABLE_GESTURE_BASIS_URL"))

    def test_resizable_single_runs_configuration_and_existing_consumers(self):
        names = ["layout_panel", "resizable_selection_lifecycle", "resizable_sizing",
                 "resize_basis_measurement", "resize_handle", "use_resizable_single"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/use_resizable_single.rs"}
        for path in ["src/resizable/use_resizable.rs", "src/resizable/resizable_model_storage.js",
                     "examples/use_resizable_single.rs", "tests/fixtures/resizable-single/storage-corpus.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["use_resizable_single"], names))
        self.assertEqual(BROWSER_TARGETS["use_resizable_single"],
                         ("use_resizable_single", "RESIZABLE_SINGLE_URL"))

    def test_resizable_selection_runs_lifecycle_and_existing_consumers(self):
        names = ["layout_panel", "resizable_selection_lifecycle", "resizable_sizing",
                 "resize_basis_measurement", "resize_handle"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/resizable_sizing.rs"}
        for path in ["src/resizable/create_resizable.rs", "src/resizable/use_resizable.rs",
                     "examples/resizable_selection_lifecycle.rs",
                     "tests/fixtures/resizable-selection/source.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["resizable_sizing"], names))
        self.assertEqual(BROWSER_TARGETS["resizable_selection_lifecycle"],
                         ("resizable_selection_lifecycle", "RESIZABLE_SELECTION_URL"))

    def test_resizable_sizing_runs_public_utils_and_all_existing_consumers(self):
        names = ["layout_panel", "resizable_sizing", "resize_basis_measurement", "resize_handle"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/resizable_sizing.rs"}
        for path in ["src/resizable/utils.rs", "src/resizable/resizable_model.rs",
                     "src/resizable/use_resizable.rs", "examples/resizable_sizing.rs",
                     "tests/fixtures/resizable-sizing/source.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["resizable_sizing"], names))
        self.assertEqual(BROWSER_TARGETS["resizable_sizing"], ("resizable_sizing", "RESIZABLE_SIZING_URL"))

    def test_resizable_basis_requires_compiled_measurement_and_existing_consumers(self):
        browsers = ["layout_panel", "resize_basis_measurement", "resize_handle"]
        candidates = {f"tests/{name}.browser.mjs" for name in browsers} | {
            "tests/resize_basis_measurement.rs"}
        for path in ["src/resizable/use_resizable.rs", "src/resizable/resizable_model.js",
                     "src/resizable/measure_resize_basis.js", "examples/resize_basis_measurement.rs",
                     "tests/fixtures/resizable-basis/reference.mjs"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["resize_basis_measurement"], browsers))
        self.assertEqual(BROWSER_TARGETS["resize_basis_measurement"],
                         ("resize_basis_measurement", "RESIZE_BASIS_URL"))

    def test_component_changes_select_existing_suites(self):
        self.assertEqual(
            selection({"src/popover/component.rs", "src/popover/popover.js"},
                      {"tests/popover.rs", "tests/popover.browser.mjs", "tests/outline.rs"}),
            (True, True, ["popover"], ["popover"]),
        )

    def test_shared_dismissal_requires_compiled_owners_and_legacy_consumers(self):
        browsers = ["command_palette", "command_palette_with_options", "dialog", "layer_dismissal",
                    "use_focus_trap", "use_imperative_dialog"]
        candidates = {f"tests/{name}.browser.mjs" for name in browsers} | {"tests/layer_depth.rs"}
        for path in ["src/layer/layer_stack.js", "src/layer/layer_depth_context.rs",
                     "src/dialog/dialog_dismissal.rs", "src/hooks/use_focus_trap/dom.rs",
                     "src/utils/shared_realm.js", "src/utils/shared_realm_module.js",
                     "tests/fixtures/layer-dismissal/module_url.mjs"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, ["layer_depth"], browsers))
        self.assertEqual(BROWSER_TARGETS["layer_dismissal"], ("layer_dismissal", "LAYER_DISMISSAL_URL"))

    def test_shared_dismissal_selects_all_direct_dialog_and_eval_consumers(self):
        names = ["alert_dialog", "dialog_entrance_input", "dialog_header_closure", "dialog_naming",
                 "input_hold_interaction", "input_stream", "lightbox", "power_search", "tokenizer",
                 "use_imperative_alert_dialog_closure", "use_imperative_dialog_closure"]
        candidates = {f"tests/{name}.browser.mjs" for name in names}
        self.assertEqual(selection({"src/layer/layer_stack.js"}, candidates),
                         (True, True, [], names))

    def test_anchor_sources_and_generator_require_real_presentation_consumers(self):
        names = ["button", "heading", "icon_button", "layer_anchor_names", "link", "text",
                 "text_tooltip", "tooltip_presentation"]
        candidates = {f"tests/{name}.browser.mjs" for name in names}
        for path in ["src/layer/anchor_name.js", "src/layer/truncation_presentation.js",
                     "src/layer/truncation_presentation_module.js", "src/tooltip/use_tooltip.rs",
                     "src/tooltip/pattern_tooltip.rs", "scripts/bundle_runtime_modules.py"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, [], names))
        self.assertEqual(BROWSER_TARGETS["layer_anchor_names"], ("text_patterns", "TEXT_URL"))

    def test_host_resolver_and_protocol_select_compiled_hover_consumers(self):
        names = ["hover_card", "hover_card_closure", "layer_host", "selectable_card_layer", "use_hover_card", "use_hover_card_closure"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/layer_host.rs"}
        for path in ["src/layer/layer_host.js", "src/layer/layer_host.rs",
                     "src/private_attributes/layer_portal_boundary.js", "src/private_attributes/layer_root.js",
                     "src/private_attributes/layer_root.rs", "src/private_attributes/mod.rs", "examples/layer_hosts.rs",
                     "src/hover_card/hover_card.js", "tests/fixtures/layer-host/source_unsafe.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, ["layer_host"], names))
        self.assertEqual(BROWSER_TARGETS["layer_host"], ("layer_hosts", "LAYER_HOST_URL"))

    def test_layer_press_boundary_example_and_inventory_select_actual_consumers(self):
        names = ["hover_card", "hover_card_closure", "layer_click_boundary", "layer_host",
                 "selectable_card_layer", "use_hover_card", "use_hover_card_closure"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/layer_host.rs"}
        for path in ["src/layer/layer_click_boundary.rs", "examples/layer_click_boundary.rs",
                     "tests/fixtures/layer-click-boundary/source_events.json"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, ["layer_host"], names))
        self.assertEqual(BROWSER_TARGETS["layer_click_boundary"], ("layer_click_boundary", "LAYER_CLICK_BOUNDARY_URL"))

    def test_boundary_focus_runs_private_library_tests_before_integration_suites(self):
        env = {"CARGO_BUILD_JOBS": "2"}
        with patch("verify_queue_contribution.subprocess.run") as run:
            run_native_suites(["layer_host"], ["layer_click_boundary"], env)
        self.assertEqual(run.call_args_list, [
            call(["cargo", "test", "--locked", "--offline", "--lib", "layer::layer_click_boundary::tests"], check=True, env=env),
            call(["cargo", "test", "--locked", "--offline", "--test", "layer_host"], check=True, env=env),
        ])

    def test_other_focus_preserves_test_only_command_and_empty_selection(self):
        env = {}
        with patch("verify_queue_contribution.subprocess.run") as run:
            run_native_suites(["button"], ["button"], env)
            run_native_suites([], [], env)
        run.assert_called_once_with(["cargo", "test", "--locked", "--offline", "--test", "button"], check=True, env=env)

    def test_dialog_boundary_consumers_and_example_select_compiled_callback_proof(self):
        names = ["dialog", "dialog_layer_boundary", "layer_click_boundary"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {
            "tests/dialog.rs", "tests/dialog_layer_boundary.rs"}
        for path in ["src/dialog/component.rs", "src/layer/layer_click_boundary.rs",
                     "examples/dialog_layer_boundary.rs", "tests/dialog_layer_boundary.browser.mjs",
                     "tests/fixtures/layer-click-boundary/upstream.ts"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["dialog", "dialog_layer_boundary"], names))
        self.assertEqual(BROWSER_TARGETS["dialog_layer_boundary"],
                         ("dialog_layer_boundary", "DIALOG_LAYER_BOUNDARY_URL"))

    def test_popover_ledger_and_weak_helper_changes_select_compiled_consumers(self):
        names = ["dialog", "dialog_layer_boundary", "hover_card", "hover_card_closure",
                 "layer_click_boundary", "layer_host", "popover_operations", "selectable_card_layer",
                 "use_hover_card", "use_hover_card_closure"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/layer_host.rs"}
        for path in ["src/layer/popover_operations.js", "src/utils/shared_realm.js",
                     "src/utils/shared_realm_module.js", "scripts/bundle_runtime_modules.py",
                     "src/hover_card/use_hover_card.rs", "src/hover_card/hover_card.js"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True, ["layer_host"], names))
        self.assertEqual(BROWSER_TARGETS["popover_operations"], ("layer_hosts", "LAYER_HOST_URL"))

    def test_palette_item_gate_selects_context_template_and_paint_proof(self):
        names = ["command_palette", "command_palette_group", "command_palette_group_closure",
                 "command_palette_item", "command_palette_item_acceptance", "command_palette_item_closure",
                 "command_palette_with_options", "use_press_feedback"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/command_palette_item_acceptance.rs"}
        for path in ["src/command_palette/command_palette_item.rs", "src/command_palette/command_palette_context.rs",
                     "src/command_palette/with_options.rs", "examples/showcase/command_palette_item.rs",
                     "assets/styles/components/command-palette.css", "tests/fixtures/command-palette-item/reference.html"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["command_palette_item_acceptance"], names))
        with patch("verify_queue_contribution.subprocess.run") as run:
            run_native_suites([], ["command_palette_item_acceptance"], {})
        run.assert_called_once_with(["cargo", "test", "--locked", "--offline", "--lib",
                                     "command_palette::command_palette_item::tests"], check=True, env={})

    def test_list_item_forwarding_selects_native_adapter_and_shared_consumers(self):
        names = ["item", "item_closure", "list", "list_closure", "list_item", "list_item_actions"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {"tests/list_item_closure.rs"}
        for path in ["src/list/list_item.rs", "src/list/list_context.rs", "examples/showcase/list_item.rs"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["list_item_closure"], names))

    def test_neutral_catalog_selects_provider_lookup_and_composed_paint(self):
        candidates = {"tests/neutral_icons.rs", "tests/theme_icon_factories.rs", "tests/use_icon_closure.rs",
                      "tests/code_block.browser.mjs", "tests/icon.browser.mjs",
                      "tests/use_icon_lifecycle.browser.mjs", "tests/chat_message_list_acceptance_paint.browser.mjs"}
        for path in ["src/themes/neutral/icons.rs", "src/themes/neutral/mod.rs", "src/theme/component.rs"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates), (True, True,
                    ["neutral_icons", "theme_icon_factories", "use_icon_closure"],
                    ["chat_message_list_acceptance_paint", "code_block", "icon", "use_icon_lifecycle"]))

    def test_chat_density_selects_inheritance_closure_and_enclosing_consumers(self):
        self.assertEqual(BROWSER_TARGETS["chat_message_list_acceptance"],
                         ("chat_message_list_acceptance", "CHAT_LIST_ACCEPTANCE_URL"))
        names = ["chat_layout", "chat_message", "chat_message_bubble", "chat_message_list",
                 "chat_message_list_acceptance", "chat_message_list_acceptance_paint",
                 "chat_message_list_closure", "chat_message_list_density", "chat_system_message"]
        candidates = {f"tests/{name}.browser.mjs" for name in names} | {
            "tests/chat_message_closure.rs", "tests/chat_message_list.rs",
            "tests/chat_message_list_acceptance.rs", "tests/chat_message_metadata.rs"}
        for path in ["src/chat/chat_context.rs", "src/chat/chat_message.rs",
                     "src/chat/chat_message_list.rs", "src/chat/chat_message_context.rs",
                     "src/chat/chat_message_bubble.rs", "src/chat/chat_message_metadata.rs",
                     "examples/showcase/chat_message_list.rs"]:
            with self.subTest(path=path):
                self.assertEqual(selection({path}, candidates),
                                 (True, True, ["chat_message_closure", "chat_message_list", "chat_message_list_acceptance",
                                               "chat_message_metadata"], names))

    def test_staged_suite_can_cover_shared_styles(self):
        suite = "tests/metadata_list.browser.mjs"
        self.assertEqual(
            selection({"assets/styles/components/timer-empty-state-metadata-list.css", suite}, {suite}),
            (True, True, [], ["metadata_list"]),
        )

    def test_hook_styles_require_compiled_hook_and_lifecycle_suites(self):
        suites = {"tests/use_container_reveal.rs", "tests/use_container_reveal.browser.mjs",
                  "tests/use_container_reveal_lifecycle.browser.mjs"}
        self.assertEqual(
            selection({"assets/styles/hooks/container_reveal.css"}, suites),
            (True, True, ["use_container_reveal"],
             ["use_container_reveal", "use_container_reveal_lifecycle"]),
        )

    def test_nested_table_plugin_selects_its_hook_and_lifecycle_suites(self):
        suites = {"tests/use_table_pagination.rs", "tests/use_table_pagination.browser.mjs",
                  "tests/use_table_pagination_lifecycle.browser.mjs"}
        self.assertEqual(
            selection({"src/table/plugins/pagination/mod.rs"}, suites),
            (True, False, ["use_table_pagination"],
             ["use_table_pagination", "use_table_pagination_lifecycle"]),
        )

    def test_nested_row_status_owner_selects_existing_and_lifecycle_suites(self):
        suites = {"tests/use_table_row_status.rs", "tests/use_table_row_status.browser.mjs",
                  "tests/use_table_row_status_lifecycle.browser.mjs"}
        self.assertEqual(
            selection({"src/table/plugins/row_status/use_table_row_status.rs"}, suites),
            (True, False, ["use_table_row_status"],
             ["use_table_row_status", "use_table_row_status_lifecycle"]),
        )

    def test_row_status_pinned_artwork_requires_compiled_consumers(self):
        suites = {"tests/use_table_row_status_closure.rs", "tests/use_table_row_status.browser.mjs",
                  "tests/use_table_row_status_lifecycle.browser.mjs"}
        self.assertEqual(
            selection({"tests/fixtures/row-status/default-icons.tsx"}, suites),
            (True, True, ["use_table_row_status_closure"],
             ["use_table_row_status", "use_table_row_status_lifecycle"]),
        )

    def test_theme_factories_and_palette_select_their_consumers(self):
        suites = {"tests/theme_icon_factories.rs", "tests/use_table_row_status_closure.rs",
                  "tests/use_table_row_status.browser.mjs", "tests/use_table_row_status_lifecycle.browser.mjs"}
        for owner in ["src/theme/component.rs", "src/icon/global_icon_registry.rs", "assets/styles/theme/tokens.css"]:
            self.assertEqual(
                selection({owner}, suites),
                (True, owner.endswith(".css") or owner == "src/theme/component.rs", ["theme_icon_factories", "use_table_row_status_closure"],
                 ["use_table_row_status", "use_table_row_status_lifecycle"]),
            )

    def test_root_theme_registry_and_recipe_fixture_select_icon_suites(self):
        suites = {"tests/use_icon.rs", "tests/use_icon_closure.rs", "tests/use_icon.browser.mjs", "tests/use_icon_lifecycle.browser.mjs"}
        for path in ["src/theme/theme_registry.rs", "src/theme/root_theme_name.js", "tests/fixtures/use-icon/CheckBadgeIcon.js", "tests/fixtures/row-status/default-icons.tsx"]:
            self.assertEqual(selection({path}, suites),
                (True, not path.endswith(".rs"), ["use_icon", "use_icon_closure"], ["use_icon", "use_icon_lifecycle"]))

    def test_static_source_owner_selects_its_isolated_compiled_consumer(self):
        suites = {"tests/create_static_source.rs", "tests/create_static_source.browser.mjs"}
        self.assertEqual(selection({"src/typeahead/create_static_source.rs"}, suites),
                         (True, False, ["create_static_source"], ["create_static_source"]))
        self.assertEqual(BROWSER_TARGETS["create_static_source"],
                         ("static_source", "STATIC_SOURCE_URL"))

    def test_source_palette_and_shared_search_select_the_additive_consumer(self):
        suites = {"tests/command_palette_with_options.rs", "tests/command_palette_with_options.browser.mjs"}
        for path in ["src/command_palette/with_options.rs", "src/command_palette/source_list.js",
                     "src/typeahead/base_typeahead/search.rs", "src/typeahead/create_static_source.rs"]:
            self.assertEqual(selection({path}, suites),
                             (True, path.endswith(".js") or path == "src/command_palette/with_options.rs", ["command_palette_with_options"], ["command_palette_with_options"]))
        self.assertEqual(BROWSER_TARGETS["command_palette_with_options"],
                         ("command_palette_source", "COMMAND_PALETTE_SOURCE_URL"))

    def test_rendered_occasion_hook_selects_existing_and_new_consumers(self):
        suites = {f"tests/{name}.browser.mjs" for name in
                  ["announcement", "command_palette_with_options", "spinner", "text"]}
        for path in ["src/hooks/use_announce_rendered_text/mod.rs",
                     "src/hooks/use_announce_rendered_text/use_announce_rendered_text.js"]:
            self.assertEqual(selection({path}, suites),
                             (True, path.endswith(".js"), [],
                              ["announcement", "command_palette_with_options", "spinner", "text"]))

    def test_spinner_preview_isolates_the_existing_example_from_live_timer_siblings(self):
        suites = {"tests/spinner.rs", "tests/spinner.browser.mjs"}
        self.assertEqual(selection({"examples/spinner.rs"}, suites),
                         (True, False, ["spinner"], ["spinner"]))
        self.assertEqual(BROWSER_TARGETS["spinner"], ("spinner", "SPINNER_URL"))

    def test_group_owner_and_reference_select_exact_source_replay(self):
        suites = {"tests/command_palette_group.rs", "tests/command_palette_group.browser.mjs",
                  "tests/command_palette_group_closure.browser.mjs"}
        for path in ["src/command_palette/command_palette_group.rs", "examples/showcase/command_palette_group.rs",
                     "assets/styles/components/command-palette.css",
                     "tests/fixtures/command-palette-group-closure/reference.html"]:
            self.assertEqual(selection({path}, suites),
                             (True, path.endswith((".css", ".html")), ["command_palette_group"],
                              ["command_palette_group", "command_palette_group_closure"]))

    def test_docs_only_do_not_need_a_build(self):
        self.assertEqual(selection({"docs/popover-port.md"}, {"tests/popover.rs"}),
                         (False, False, [], []))

    def test_manual_browser_suites_do_not_count(self):
        suites = {"tests/tooltip_safari.browser.mjs", "tests/stack_published.browser.mjs"}
        self.assertEqual(selection({"src/tooltip/use_tooltip.js", *suites}, suites),
                         (True, True, [], []))

    def test_explicitly_staged_rust_suite_runs_for_shared_changes(self):
        suite = "tests/chat_composer.rs"
        self.assertEqual(selection({"src/lib.rs", suite}, {suite}),
                         (True, False, ["chat_composer"], []))


class BatchTests(unittest.TestCase):
    def test_a_neighboring_browser_test_does_not_cover_an_unrelated_script(self):
        with tempfile.TemporaryDirectory() as directory:
            merge_head = Path(directory) / "MERGE_HEAD"
            merge_head.write_text("aaaaaaaa\nbbbbbbbb\n")
            with patch("verify_queue_contribution.git_text", side_effect=[str(merge_head), "base", "base"]), \
                    patch("verify_queue_contribution.git_paths", side_effect=[
                        {"src/popover/popover.js"}, {"src/unique_client/behavior.js"},
                    ]):
                with self.assertRaisesRegex(ValueError, "batch contribution bbbbbbbb"):
                    verify_batch_coverage({"tests/popover.browser.mjs"})


class ClosureEvidenceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.repo = Path(directory.name)
        self.git("init", "-b", "base")
        self.git("config", "user.name", "Queue test")
        self.git("config", "user.email", "queue@example.invalid")
        self.git("config", "commit.gpgsign", "false")
        self.git("config", "core.hooksPath", str(self.repo / "no-hooks"))
        self.git("config", "rerere.enabled", "false")
        self.plan_path = ".pi/agent-queues/agent-01.json"
        self.stage(self.plan_path, json.dumps([
            {"id": "Popover", "requirements": ["Popover:01", "Popover:02"]},
            {"id": "Stack", "requirements": ["Stack:01"]},
        ]))
        for path in ("tests/popover.rs", "tests/stack.rs", "tests/stack.browser.mjs",
                     "tests/stack_published.browser.mjs"):
            self.stage(path, "\n")
        self.git("commit", "-m", "Base")

    def git(self, *args):
        return subprocess.run(["git", *args], cwd=self.repo, check=True, capture_output=True, text=True).stdout

    def stage(self, path, content):
        file = self.repo / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(content, encoding="utf-8")
        self.git("add", "--", path)

    def report(self, assignment, requirements, rust=(), browser=()):
        self.stage(f"docs/closure-evidence/{assignment}.json", json.dumps({
            "assignment": assignment, "requirements": dict.fromkeys(requirements, "Covered by a focused test"),
            "rust": list(rust), "browser": list(browser),
        }))

    def check_gate(self):
        script = Path(__file__).resolve().with_name("verify_queue_contribution.py")
        return subprocess.run([sys.executable, str(script), "--list", "--require-closure-evidence"],
                              cwd=self.repo, capture_output=True, text=True)

    def test_clean_base_needs_no_evidence(self):
        result = self.check_gate()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Focused Rust: none; browser: none", result.stdout)

    def test_docs_only_staged_evidence_selects_tests_and_ignores_worktree(self):
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"], browser=["stack"])
        (self.repo / "docs/closure-evidence/Popover.json").write_text("not staged")
        result = self.check_gate()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Focused Rust: popover; browser: stack", result.stdout)

    def test_explicit_suites_are_unioned_with_automatic_suites(self):
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"], browser=["stack"])
        self.stage("src/stack/component.rs", "\n")
        result = self.check_gate()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Focused Rust: popover, stack; browser: stack", result.stdout)

    def test_single_merge_parent_cannot_use_a_report_added_only_to_the_index(self):
        self.git("checkout", "-b", "worker")
        self.stage("docs/popover-port.md", "Worker changes")
        self.git("commit", "-m", "Worker without evidence")
        self.git("checkout", "base")
        self.git("merge", "--no-ff", "--no-commit", "worker")
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn("found 0", result.stderr)
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"])
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn("merge contribution", result.stderr)
        self.assertIn("found 0", result.stderr)

    def test_single_merge_parent_must_supply_the_same_report_that_is_staged(self):
        self.git("checkout", "-b", "worker")
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"])
        self.git("commit", "-m", "Worker evidence")
        self.git("checkout", "base")
        self.report("Stack", ["Stack:01"], rust=["stack"])
        self.git("commit", "-m", "An unrelated closure landed on the base")
        self.git("merge", "--no-ff", "--no-commit", "worker")
        result = self.check_gate()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Focused Rust: popover; browser: none", result.stdout)

        self.report("Popover", ["Popover:01", "Popover:02"], rust=["stack"])
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn("differs from the worker's closure evidence report", result.stderr)

    def test_staged_fallback_rejects_two_reports(self):
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"])
        self.report("Stack", ["Stack:01"], rust=["stack"])
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn("found 2", result.stderr)

    def test_partial_report_cannot_change_the_committed_requirements(self):
        self.stage(self.plan_path, json.dumps([{"id": "Popover", "requirements": ["Popover:01"]}]))
        self.report("Popover", ["Popover:01"], rust=["popover"])
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn("missing: Popover:02", result.stderr)

    def test_each_worker_needs_its_own_focused_coverage(self):
        self.git("checkout", "-b", "first")
        self.report("Popover", ["Popover:01", "Popover:02"], rust=["popover"], browser=["stack"])
        self.git("commit", "-m", "First worker")
        self.git("checkout", "-b", "second", "base")
        self.stage("src/standalone/behavior.js", "\n")
        self.report("Stack", ["Stack:01"], rust=["stack"])
        self.git("commit", "-m", "Second worker")
        self.git("checkout", "base")
        self.git("merge", "--no-ff", "--no-commit", "first", "second")
        second_tip = self.git("rev-parse", "second")[:8]
        result = self.check_gate()
        self.assertEqual(result.returncode, 1)
        self.assertIn(f"No focused browser suite selected for JS or CSS changes in merge contribution {second_tip}",
                      result.stderr)

        self.git("merge", "--abort")
        self.git("checkout", "second")
        self.report("Stack", ["Stack:01"], rust=["stack"], browser=["stack"])
        self.git("commit", "--amend", "--no-edit")
        self.git("checkout", "base")
        self.git("merge", "--no-ff", "--no-commit", "first", "second")
        result = self.check_gate()
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("Focused Rust: popover, stack; browser: stack", result.stdout)


class EvidenceSchemaTests(unittest.TestCase):
    def test_rejects_strict_schema_and_suite_violations(self):
        path = "docs/closure-evidence/Popover.json"
        valid = {"assignment": "Popover", "requirements": {"Popover:01": "Evidence"},
                 "rust": ["popover"], "browser": []}
        tracked = {"tests/popover.rs", "tests/stack_published.browser.mjs"}
        cases = [
            (b'{"assignment":"Popover","assignment":"Popover"}', "duplicate key"),
            (b'{"assignment":NaN}', "invalid constant"),
            ({**valid, "extra": True}, "expected exactly"),
            ({**valid, "assignment": "Stack"}, "must match"),
            ({**valid, "requirements": {"Popover:01": "  "}}, "nonempty evidence"),
            ({**valid, "requirements": {"Stack:01": "Evidence"}}, "unexpected: Stack:01"),
            ({**valid, "rust": "popover"}, "must be an array"),
            ({**valid, "rust": ["not_tracked"]}, "unknown tracked rust suite"),
            ({**valid, "browser": ["stack_published"]}, "manual suite"),
            ({**valid, "rust": []}, "at least one executable suite"),
        ]
        for report, error in cases:
            with self.subTest(error=error):
                blob = json.dumps(report).encode() if isinstance(report, dict) else report
                with self.assertRaisesRegex(ValueError, error):
                    evidence_suites(blob, path, {"Popover": {"Popover:01"}}, tracked)


class BrowserTests(unittest.TestCase):
    def test_static_matrix_has_a_bounded_resource_budget_without_changing_other_suites(self):
        env = {"CDP_URL": "http://127.0.0.1:49152"}
        for name, budget in [("table_header_cell_closure", 120), ("table_header_cell", 75)]:
            with self.subTest(name=name), patch("verify_queue_contribution.subprocess.run") as run:
                run_browser_suite(name, "showcase", env)
                run.assert_called_once_with(
                    ["node", f"tests/{name}.browser.mjs"], check=True, timeout=budget, env=env,
                )

    def test_stack_toast_uses_the_standalone_mount_fixture(self):
        self.assertEqual(BROWSER_TARGETS["stack_toast"], ("stack", "STACK_URL"))

    def test_streaming_text_supplies_the_live_markdown_example_instead_of_skipping_it(self):
        self.assertEqual(
            BROWSER_TARGETS["use_streaming_text"],
            ("markdown_patterns", "USE_STREAMING_TEXT_EXAMPLE_URL"),
        )

    def test_reuses_owned_chrome_across_previews_and_overrides_inherited_cdp_url(self):
        first_preview, second_preview, chrome = Mock(), Mock(), Mock()
        cdp_url = "http://127.0.0.1:49152"
        with patch("verify_queue_contribution.subprocess.Popen",
                   side_effect=[first_preview, chrome, second_preview]) as start, \
                patch("verify_queue_contribution.wait_for") as wait_preview, \
                patch("verify_queue_contribution.wait_for_chrome", return_value=cdp_url) as wait_chrome, \
                patch("verify_queue_contribution.subprocess.run") as node, \
                patch("verify_queue_contribution.stop") as stop:
            calls = Mock()
            for name, mock in (("start", start), ("wait_preview", wait_preview),
                               ("wait_chrome", wait_chrome), ("node", node), ("stop", stop)):
                calls.attach_mock(mock, name)
            run_browser(["section", "card", "aspect_ratio"],
                        {"CHROME_BIN": "test-chrome", "CDP_URL": "http://127.0.0.1:9222"})

        self.assertEqual([entry[0] for entry in calls.mock_calls], [
            "start", "wait_preview", "start", "wait_chrome", "node", "node", "stop",
            "start", "wait_preview", "node", "stop", "stop",
        ])
        self.assertEqual(stop.call_args_list, [call(first_preview), call(second_preview), call(chrome)])
        chrome_launch = start.call_args_list[1]
        command = chrome_launch.args[0]
        profile = wait_chrome.call_args.args[1]
        self.assertEqual(command[0], "test-chrome")
        self.assertIn("--remote-debugging-address=127.0.0.1", command)
        self.assertIn("--remote-debugging-port=0", command)
        self.assertIn(f"--user-data-dir={profile}", command)
        self.assertTrue(chrome_launch.kwargs["start_new_session"])
        self.assertFalse(profile.parent.exists())

        first_url, second_url = (entry.args[1] for entry in wait_preview.call_args_list)
        for entry, name, variable, url in zip(
            node.call_args_list, ("section", "card", "aspect_ratio"),
            ("SHOWCASE_URL", "SHOWCASE_URL", "ASPECT_RATIO_URL"), (first_url, first_url, second_url),
        ):
            self.assertEqual(entry.args[0], ["node", f"tests/{name}.browser.mjs"])
            self.assertEqual(entry.kwargs["env"][variable], url)
            self.assertEqual(entry.kwargs["env"]["CDP_URL"], cdp_url)

    def test_waits_for_complete_port_and_ready_endpoint(self):
        process = Mock()
        process.poll.return_value = None
        versions = iter([b"491", b"65536\n", b"49152\n/devtools/browser/test", b"49152\n/devtools/browser/test"])
        with tempfile.TemporaryDirectory() as directory:
            profile = Path(directory)
            active_port = profile / "DevToolsActivePort"
            with patch("verify_queue_contribution.time.sleep",
                       side_effect=lambda _: active_port.write_bytes(next(versions))), \
                    patch("verify_queue_contribution.probe", side_effect=[False, True]) as probe:
                self.assertEqual(wait_for_chrome(process, profile, profile / "chrome.log"),
                                 "http://127.0.0.1:49152")
        self.assertEqual(probe.call_args_list, [call("http://127.0.0.1:49152/json/version")] * 2)

    def test_stops_owned_chrome_and_reports_log_when_startup_fails(self):
        chrome = Mock()
        chrome.poll.return_value = 1

        def start(_command, *, stdout, **_kwargs):
            stdout.write("Chrome startup failed")
            stdout.flush()
            return chrome

        with tempfile.TemporaryDirectory() as directory, \
                patch("verify_queue_contribution.subprocess.Popen", side_effect=start), \
                patch("verify_queue_contribution.stop") as stop:
            with self.assertRaisesRegex(RuntimeError, r"DevToolsActivePort\nChrome startup failed"):
                with launch_chrome(Path(directory), {"CHROME_BIN": "test-chrome"}):
                    self.fail("Chrome did not start")
        stop.assert_called_once_with(chrome)


if __name__ == "__main__":
    unittest.main()
