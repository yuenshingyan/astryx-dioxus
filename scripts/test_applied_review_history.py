"""Git-backed tests for historical reports after separately verified closure."""

from collections import Counter
from copy import deepcopy
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

import check_prerequisite_queue_plan as gate


class AppliedReviewHistoryTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.prior = {
            "id": "review-Test", "component": "Test", "owner": "agent-01",
            "phase": "review", "checkpoint": "original-checkpoint",
            "requirements": ["Test:01", "Test:02"], "requires": [],
            "instructions": "Read-only original assignment.",
            "paths": ["docs/prerequisite-reviews/Test.json"],
        }
        self.report = {
            "component": "Test", "checkpoint": "original-checkpoint", "status": "blocked",
            "requirements": ["Test:01", "Test:02"],
            "findings": [{"requirement": ident, "state": "verification-needed",
                          "evidence": ["Original inspected source"], "next_action": "Run independent checks."}
                         for ident in self.prior["requirements"]],
            "saved_work": ["Original commit"], "prerequisites": ["Source owner"],
            "proposed_scopes": ["Current owner"], "remaining_gates": ["Actual speech"],
            "checks": {"rust": ["test"], "browser": ["test"], "execution": "not-run"},
        }
        self.report_path = self.root / self.prior["paths"][0]
        self.queue_path = self.root / ".pi/agent-queues/agent-01.json"
        self.write(self.report_path, self.report)
        self.write(self.queue_path, [self.prior])
        self.git("init", "-q")
        self.git("add", ".")
        self.git("commit", "-qm", "Original assignment and report")
        self.commit = self.git("rev-parse", "HEAD").strip()
        self.task = {**deepcopy(self.prior), "requirements": [],
                     "hold": "Full parent and dispatch remain held.",
                     "result": {"state": "applied", "commit": self.commit}}

    def git(self, *args):
        return subprocess.check_output(
            ["git", "-c", "user.name=History test", "-c", "user.email=history@example.invalid", *args],
            cwd=self.root, text=True, stderr=subprocess.PIPE,
        )

    @staticmethod
    def write(path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(value, indent=2) + "\n")

    def assignment(self, task=None, closed=None):
        return gate.applied_report_assignment(
            self.root, self.task if task is None else task,
            ["Test:01", "Test:02"] if closed is None else closed,
        )

    def test_exact_original_assignment_validates_without_mutating_history_or_current_owner(self):
        before = self.report_path.read_bytes()
        original_task = deepcopy(self.task)
        assignment = self.assignment()
        gate.check_report(self.report, assignment, self.task["checkpoint"])
        self.assertEqual(assignment["requirements"], ["Test:01", "Test:02"])
        self.assertEqual(self.task, original_task)
        self.assertEqual(self.task["requirements"], [])
        self.assertEqual(self.report_path.read_bytes(), before)

    def test_partial_closure_keeps_current_open_order(self):
        task = {**self.task, "requirements": ["Test:02"]}
        self.assertEqual(self.assignment(task, ["Test:01"])["requirements"], ["Test:01", "Test:02"])

    def test_no_closure_retains_the_existing_report_contract(self):
        self.assertIs(self.assignment(self.prior, []), self.prior)
        gate.check_report(self.report, self.prior, self.prior["checkpoint"])
        with self.assertRaises(ValueError):
            gate.check_report({**self.report, "requirements": []}, self.prior, self.prior["checkpoint"])

    def test_missing_changed_or_non_applied_result_is_rejected(self):
        for result in [None, {}, {"state": "failed", "commit": self.commit},
                       {"state": "applied", "commit": "0" * 40},
                       {"state": "applied", "commit": "HEAD"},
                       {"state": "applied", "commit": 123}]:
            with self.subTest(result=result), self.assertRaises(ValueError):
                self.assignment({**self.task, "result": result})

    def test_report_rewrite_is_rejected_even_when_json_meaning_is_unchanged(self):
        self.report_path.write_bytes(self.report_path.read_bytes() + b"\n")
        with self.assertRaises(ValueError):
            self.assignment()

    def test_deleted_original_report_is_rejected(self):
        self.report_path.unlink()
        with self.assertRaises(ValueError):
            self.assignment()

    def test_missing_extra_reordered_current_requirements_and_wrong_closure_are_rejected(self):
        for requirements, closed in [([], ["Test:01"]), (["Test:02", "Test:01"], []),
                                     (["Test:03"], ["Test:01", "Test:02"]),
                                     ([], ["Other:01"])]:
            if not closed:
                with self.assertRaises(ValueError):
                    gate.check_report(self.report, {**self.task, "requirements": requirements}, self.task["checkpoint"])
            else:
                with self.subTest(requirements=requirements, closed=closed), self.assertRaises(ValueError):
                    self.assignment({**self.task, "requirements": requirements}, closed)

    def test_assignment_identity_scope_or_instructions_cannot_change(self):
        for field, value in [("component", "Other"), ("owner", "agent-02"),
                             ("checkpoint", "new"), ("phase", "implementation"),
                             ("instructions", "Run implementation"), ("requires", ["released"]),
                             ("paths", ["docs/other.json"])]:
            with self.subTest(field=field), self.assertRaises(ValueError):
                self.assignment({**self.task, field: value})

    def test_parent_dispatch_hold_cannot_be_released(self):
        task = deepcopy(self.task)
        task.pop("hold")
        with self.assertRaises(ValueError):
            self.assignment(task)

    def test_nonancestor_result_commit_is_rejected(self):
        self.git("commit", "--allow-empty", "-qm", "Not in current history")
        other = self.git("rev-parse", "HEAD").strip()
        self.git("checkout", "-q", self.commit)
        with self.assertRaises(ValueError):
            self.assignment({**self.task, "result": {"state": "applied", "commit": other}})

    def test_missing_or_ambiguous_original_queue_is_rejected(self):
        for queue in [[], [self.prior, self.prior]]:
            self.write(self.queue_path, queue)
            self.git("add", ".")
            self.git("commit", "-qm", "Invalid recorded assignment")
            commit = self.git("rev-parse", "HEAD").strip()
            with self.subTest(queue=queue), self.assertRaises(ValueError):
                self.assignment({**self.task, "result": {"state": "applied", "commit": commit}})

    def test_original_report_assignment_order_and_findings_are_verified(self):
        for original_ids in [["Test:02", "Test:01"], ["Test:01"], ["Test:01", "Test:02", "Test:03"]]:
            prior = {**self.prior, "requirements": original_ids}
            self.write(self.queue_path, [prior])
            self.git("add", ".")
            self.git("commit", "-qm", "Mismatched recorded report assignment")
            commit = self.git("rev-parse", "HEAD").strip()
            task = {**self.task, "result": {"state": "applied", "commit": commit}}
            with self.subTest(ids=original_ids), self.assertRaises(ValueError):
                self.assignment(task)

    def test_receipt_anchor_detects_deletion_of_both_report_and_result(self):
        report_hash = hashlib.sha256(self.report_path.read_bytes()).hexdigest()
        receipt = {"history_preservation": {"retained_applied_review": {
            "checkpoint": self.task["checkpoint"], "result": self.task["result"],
            "report_sha256": report_hash,
        }}}
        gate.check_retained_applied_result(self.root, self.task, receipt)
        missing = deepcopy(self.task)
        missing.pop("result")
        self.report_path.unlink()
        with self.assertRaises(ValueError):
            gate.check_retained_applied_result(self.root, missing, receipt)

    def test_receipt_anchor_rejects_changed_result_and_changed_report(self):
        receipt = {"history_preservation": {"retained_applied_review": {
            "checkpoint": self.task["checkpoint"], "result": self.task["result"],
            "report_sha256": hashlib.sha256(self.report_path.read_bytes()).hexdigest(),
        }}}
        with self.assertRaises(ValueError):
            gate.check_retained_applied_result(self.root, {**self.task, "result": {"state": "applied", "commit": "0" * 40}}, receipt)
        self.report_path.write_bytes(self.report_path.read_bytes() + b"\n")
        with self.assertRaises(ValueError):
            gate.check_retained_applied_result(self.root, self.task, receipt)

    def test_exact_closure_set_rejects_count_preserving_checkbox_swaps_and_reopening(self):
        originals = {"Test:01", "Test:02", "Test:03"}
        gate.check_closure_coverage(originals, {"Test:02", "Test:03"}, Counter({"Test:01": 1}))
        for current, claimed in [
            ({"Old:01", "Test:03"}, Counter({"Test:01": 1})),
            ({"Old:01", "Test:02", "Test:03"}, Counter({"Test:01": 1})),
            ({"Test:02", "Test:03"}, Counter({"Test:01": 2})),
            ({"Test:03"}, Counter({"Test:01": 1})),
        ]:
            with self.subTest(current=current, claimed=claimed), self.assertRaises(ValueError):
                gate.check_closure_coverage(originals, current, claimed)

    def test_historical_hold_cannot_be_reworded(self):
        self.prior["hold"] = "Original dispatch hold"
        self.write(self.queue_path, [self.prior])
        self.git("add", ".")
        self.git("commit", "-qm", "Held original assignment")
        commit = self.git("rev-parse", "HEAD").strip()
        task = {**self.task, "result": {"state": "applied", "commit": commit}}
        with self.assertRaises(ValueError):
            self.assignment(task)
        task["hold"] = self.prior["hold"]
        self.assignment(task)


if __name__ == "__main__":
    unittest.main()
