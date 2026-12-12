import copy
import subprocess
import tempfile
import unittest
from pathlib import Path

from build_component_preparation_queues import generate
from verify_component_preparation import validate_report


BASE = "a" * 40
SOURCE = "b" * 40
TIP = "c" * 40
SETTINGS = {"base": BASE, "source": SOURCE, "baseline": "d" * 40, "toolingPaths": ["scripts/old.py"]}
ENTRY = {
    "component": "Widget", "integration_status": "pending-review",
    "candidate_paths": ["tests/widget.rs"], "shared_candidate_paths": ["src/shared.rs"],
    "assignments": [{"source_plan": ".pi/agent-queues/agent-01.json", "saved_state": "applied"}],
}


def report():
    return {
        "component": "Widget", "status": "prepared", "source": SOURCE, "base": BASE,
        "branch": "prep/component-Widget", "commit": TIP, "worktree": None,
        "files": ["tests/widget.rs"], "rust": ["widget"], "browser": [],
        "dependencies": [], "blockers": [], "shared_changes": {},
        "checks": [{"command": ["cargo", "test", "--test", "widget"],
                    "status": "not-run", "detail": "Coordinator must run with bounded build resources."}],
        "notes": ["Preparation only; not runtime verification or migration completion."],
    }


def fake_git(*args):
    if args[0] == "rev-parse":
        return TIP
    if args[0] == "merge-base":
        return BASE
    if args[0] == "rev-list":
        return f"{TIP} {BASE}"
    if args[:2] == ("diff", "--name-only"):
        return "tests/widget.rs"
    return ""


class PreparationTests(unittest.TestCase):
    def test_valid_report_defers_runtime_checks(self):
        validate_report(report(), ENTRY, SETTINGS, fake_git)

    def test_report_rejects_wrong_source_base_and_branch(self):
        for field, value in [("source", BASE), ("base", SOURCE), ("branch", "main")]:
            with self.subTest(field=field):
                item = report()
                item[field] = value
                with self.assertRaises(ValueError):
                    validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_report_rejects_unresolved_dependencies_on_prepared_branch(self):
        item = report()
        item["dependencies"] = ["WidgetContext prerequisite"]
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_report_rejects_undisclosed_or_out_of_scope_files(self):
        item = report()
        item["files"] = ["src/unrelated.rs"]
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)
        restricted = {**ENTRY, "candidate_paths": []}
        with self.assertRaises(ValueError):
            validate_report(report(), restricted, SETTINGS, fake_git)

    def test_shared_file_requires_exact_rationale(self):
        item = report()
        item["shared_changes"] = {"src/shared.rs": "Widget-only hunk"}
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_stale_branch_and_merge_history_are_rejected(self):
        for command, value in [("rev-parse", SOURCE), ("merge-base", SOURCE),
                               ("rev-list", f"{TIP} {BASE} {SOURCE}")]:
            with self.subTest(command=command):
                def changed_git(*args):
                    return value if args[0] == command else fake_git(*args)
                with self.assertRaises(ValueError):
                    validate_report(report(), ENTRY, SETTINGS, changed_git)

    def test_suite_names_cannot_hide_paths_or_extensions(self):
        item = report()
        item["rust"] = ["../widget.rs"]
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_blocked_report_has_no_placeholder_branch(self):
        item = report()
        item.update(status="blocked", branch=None, commit=None, worktree=None, files=[],
                    blockers=["Missing public context"], checks=[])
        validate_report(item, ENTRY, SETTINGS, fake_git)
        item["branch"] = "prep/component-Widget"
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_no_change_needs_an_explanation(self):
        item = report()
        item.update(status="no-change", branch=None, commit=None, worktree=None, files=[],
                    notes=[], checks=[])
        with self.assertRaises(ValueError):
            validate_report(item, ENTRY, SETTINGS, fake_git)

    def test_real_git_component_branch_is_not_combined_with_queue(self):
        with tempfile.TemporaryDirectory() as directory:
            def local_git(*args):
                return subprocess.check_output(["git", *args], cwd=directory, text=True,
                                               stderr=subprocess.DEVNULL).strip()
            local_git("init", "-b", "task/queue")
            local_git("config", "user.name", "Fixture")
            local_git("config", "user.email", "fixture@example.invalid")
            tests = Path(directory) / "tests"
            tests.mkdir()
            (tests / "widget.rs").write_text("old test\n")
            local_git("add", ".")
            local_git("commit", "-m", "base")
            base = local_git("rev-parse", "HEAD")
            local_git("switch", "-c", "prep/component-Widget")
            (tests / "widget.rs").write_text("saved test\n")
            local_git("commit", "-am", "test: extract widget")
            tip = local_git("rev-parse", "HEAD")
            local_git("switch", "task/queue")
            self.assertEqual((tests / "widget.rs").read_text(), "old test\n")
            item = report()
            item.update(base=base, commit=tip)
            validate_report(item, ENTRY, {**SETTINGS, "base": base}, local_git)
            self.assertEqual(local_git("rev-parse", "HEAD"), base)

    def test_generation_preserves_results_and_holds_no_saved_work(self):
        held = copy.deepcopy(ENTRY)
        held["component"] = "Held"
        held["assignments"][0]["saved_state"] = "failed"
        merged = {**ENTRY, "component": "Published", "integration_status": "merged"}
        previous = {"prepare-Widget": {"result": {"state": "applied", "commit": TIP}}}
        queues = generate({"components": [ENTRY, held, merged]}, SETTINGS, previous,
                          ["chore: integrate Widget-closure-01"])
        items = {task["id"]: task for queue in queues.values() for task in queue}
        self.assertEqual(items["prepare-Widget"]["result"], previous["prepare-Widget"]["result"])
        self.assertIn("hold", items["prepare-Held"])
        self.assertNotIn("prepare-Published", items)
        self.assertEqual(items["prepare-Widget"]["paths"],
                         ["docs/integration-preparation/Widget.json", "tests/widget.rs", "src/shared.rs"])
        self.assertIn("prepare-IntegrationTooling", items)


if __name__ == "__main__":
    unittest.main()
