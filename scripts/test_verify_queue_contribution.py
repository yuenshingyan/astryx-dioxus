import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, call, patch

from verify_queue_contribution import (
    BROWSER_TARGETS, launch_chrome, run_browser, run_browser_suite, selection, verify_batch_coverage, wait_for_chrome,
)


class SelectionTests(unittest.TestCase):
    def test_component_changes_select_existing_suites(self):
        self.assertEqual(
            selection({"src/popover/component.rs", "src/popover/popover.js"},
                      {"tests/popover.rs", "tests/popover.browser.mjs", "tests/outline.rs"}),
            (True, True, ["popover"], ["popover"]),
        )

    def test_staged_suite_can_cover_shared_styles(self):
        suite = "tests/metadata_list.browser.mjs"
        self.assertEqual(
            selection({"assets/styles/components/timer-empty-state-metadata-list.css", suite}, {suite}),
            (True, True, [], ["metadata_list"]),
        )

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
