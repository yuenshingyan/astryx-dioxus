import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch

from verify_queue_contribution import preview, selection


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

    def test_manual_browser_suite_does_not_count(self):
        suite = "tests/tooltip_safari.browser.mjs"
        self.assertEqual(selection({"src/tooltip/use_tooltip.js", suite}, {suite}),
                         (True, True, [], []))

    def test_explicitly_staged_rust_suite_runs_for_shared_changes(self):
        suite = "tests/chat_composer.rs"
        self.assertEqual(selection({"src/lib.rs", suite}, {suite}),
                         (True, False, ["chat_composer"], []))


class PreviewTests(unittest.TestCase):
    def test_waits_for_preview_before_starting_browser_checks(self):
        with tempfile.TemporaryDirectory() as directory, \
                patch("verify_queue_contribution.subprocess.Popen") as server, \
                patch("verify_queue_contribution.wait_for") as wait, \
                patch("verify_queue_contribution.run_browser_suite") as suite, \
                patch("verify_queue_contribution.stop") as stop:
            calls = Mock()
            for name, mock in (("server", server), ("wait", wait), ("suite", suite), ("stop", stop)):
                calls.attach_mock(mock, name)
            preview("showcase", [("section", "SHOWCASE_URL")], {}, Path(directory))
            self.assertEqual([call[0] for call in calls.mock_calls], ["server", "wait", "suite", "stop"])
            self.assertEqual(wait.call_args.args[-1], "Build completed")
            self.assertEqual(suite.call_args.args[0:2], ("section", "showcase"))
            self.assertTrue(suite.call_args.args[2]["SHOWCASE_URL"].startswith("http://127.0.0.1:"))


if __name__ == "__main__":
    unittest.main()
