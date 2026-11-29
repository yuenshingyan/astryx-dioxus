import unittest

from verify_queue_contribution import selection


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


if __name__ == "__main__":
    unittest.main()
