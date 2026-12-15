"""Read-only tests for the prerequisite planning gate."""

from copy import deepcopy
import unittest
from unittest.mock import patch

import check_prerequisite_queue_plan as gate


class PlanTests(unittest.TestCase):
    def test_committed_plan_has_exact_coverage_and_only_selected_reviews(self):
        result = gate.validate()
        self.assertEqual(result["tasks"], 267)
        self.assertEqual(result["requirements"], 2289)
        self.assertEqual(result["held"], 253)
        # Reviews move from eligible to recorded without changing this selection.
        self.assertEqual(result["recorded_results"] + result["eligible"], 14)
        self.assertLessEqual(set(result["eligible_ids"]), {
            "review-remaining-Table", "review-remaining-createAnimator",
            "review-remaining-createPanGesture", "review-remaining-useResizable",
            "review-remaining-CommandPaletteGroup", "review-remaining-LayerProvider",
            "review-remaining-Dialog", "review-remaining-ChatComposerTokenElement",
            "review-remaining-DateInput", "review-remaining-RichTextEditor",
        })

    def test_selection_counts_survive_unstarted_partial_and_completed_runs(self):
        original = gate.read_json
        plan = original(gate.ROOT / ".pi/prerequisite-plan.json")
        frozen = set(plan["preserved_review_results"])
        selected = sorted(
            task["id"]
            for agent in range(1, 11)
            for task in original(gate.ROOT / f".pi/agent-queues/agent-{agent:02}.json")
            if not task.get("hold") and task["id"] not in frozen
        )
        self.assertEqual(len(selected), 10)
        for completed in (0, 5, 10):
            recorded = set(selected[:completed])

            def read(path):
                value = original(path)
                if path.parent == gate.ROOT / ".pi/agent-queues":
                    value = deepcopy(value)
                    for task in value:
                        if task["id"] in selected:
                            if task["id"] in recorded:
                                task["result"] = {"state": "applied", "commit": "0" * 40}
                            else:
                                task.pop("result", None)
                return value

            with self.subTest(completed=completed), patch.object(gate, "read_json", side_effect=read):
                result = gate.validate()
                self.assertEqual(result["eligible"], 10 - completed)
                self.assertEqual(result["recorded_results"], 4 + completed)
                self.assertEqual(result["held"], 253)

    def validate_mutation(self, filename, mutate):
        original = gate.read_json

        def read(path):
            value = original(path)
            if path.as_posix().endswith(filename) and "/queue-history/" not in path.as_posix():
                value = deepcopy(value)
                mutate(value)
            return value

        with patch.object(gate, "read_json", side_effect=read):
            with self.assertRaises(ValueError):
                gate.validate()

    def test_generated_output_without_preparation_is_rejected(self):
        self.validate_mutation("agent-queues.json", lambda settings: settings.update(generated=["assets/astryx.css"]))

    def test_duplicate_requirement_is_rejected(self):
        self.validate_mutation("agent-01.json", lambda tasks: tasks[0]["requirements"].append(tasks[0]["requirements"][0]))

    def test_missing_requirement_is_rejected(self):
        self.validate_mutation("agent-01.json", lambda tasks: tasks[0]["requirements"].pop())

    def test_implementation_cannot_be_released(self):
        def mutate(tasks):
            next(task for task in tasks if task["phase"] == "implementation").pop("hold")
        self.validate_mutation("agent-01.json", mutate)

    def test_unselected_review_cannot_be_released(self):
        def mutate(tasks):
            next(task for task in tasks if task.get("hold") and task["phase"] == "review").pop("hold")
        self.validate_mutation("agent-01.json", mutate)

    def test_shared_directory_scope_is_rejected(self):
        def mutate(tasks):
            next(task for task in tasks if task["phase"] == "implementation")["paths"] = ["src/"]
        self.validate_mutation("agent-01.json", mutate)

    def test_owner_mismatch_is_rejected(self):
        self.validate_mutation("agent-01.json", lambda tasks: tasks[0].update(owner="agent-10"))

    def test_unknown_selected_review_is_rejected(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["selected_reviews"].append("UnknownComponent"))

    def test_archive_hash_change_is_rejected(self):
        def mutate(plan):
            plan["archive"][0]["sha256"] = "0" * 64
        self.validate_mutation("prerequisite-plan.json", mutate)

    def test_unknown_prerequisite_is_rejected(self):
        self.validate_mutation("agent-01.json", lambda tasks: tasks[0]["requires"].append("missing-task"))

    def test_unreviewed_task_cannot_keep_the_historical_checkpoint(self):
        def mutate(tasks):
            next(task for task in tasks if not task.get("result"))["checkpoint"] = "6e208050cd4a619a897a4452a75babb4196e0554"
        self.validate_mutation("agent-01.json", mutate)

    def test_preserved_applied_task_cannot_be_reworded(self):
        def mutate(tasks):
            next(task for task in tasks if task.get("result"))["instructions"] += " Changed."
        self.validate_mutation("agent-01.json", mutate)

    def test_preserved_result_cannot_be_removed_from_manifest(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["preserved_review_results"].popitem())

    def test_historical_report_bytes_cannot_be_changed(self):
        original = gate.Path.read_bytes
        target = gate.ROOT / "docs/prerequisite-reviews/useTooltip.json"

        def read(path):
            data = original(path)
            return data + b"\n" if path == target else data

        with patch.object(gate.Path, "read_bytes", read):
            with self.assertRaises(ValueError):
                gate.validate()

    def test_reconciliation_cannot_duplicate_a_component(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["components"].append(ledger["components"][0]))

    def test_workstreams_cannot_omit_an_unintegrated_entry(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["workstreams"][0]["components"].pop())

    def test_partial_evidence_cannot_claim_requirement_closure(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["requirement_evidence_updates"][0].update(closes_requirement=True))

    def test_partial_evidence_cannot_lose_remaining_clauses(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["requirement_evidence_updates"][0].update(remaining=""))

    def test_intentional_overlap_must_be_declared(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan.update(intentional_overlaps=[]))

    def test_intentional_overlap_cannot_expand_to_a_directory(self):
        def mutate(tasks):
            task = next(task for task in tasks if task["phase"] == "implementation")
            task["paths"][0] = "examples/showcase/"
        self.validate_mutation("agent-01.json", mutate)

    def test_draft_focus_cannot_escape_canonical_references(self):
        def mutate(tasks):
            next(task for task in tasks if task["phase"] == "implementation")["focus_requirement_refs"] = ["Dialog:01"]
        self.validate_mutation("agent-01.json", mutate)

    def test_new_applied_review_requires_its_report(self):
        # Simulate a missing report in memory, both before and after the real
        # review has applied. Never clear a recorded result in the checkout.
        target = gate.ROOT / "docs/prerequisite-reviews/ChatComposerTokenElement.json"
        original = gate.Path.exists

        def exists(path):
            return False if path == target else original(path)

        def mutate(tasks):
            next(task for task in tasks if task["id"] == "review-remaining-ChatComposerTokenElement")["result"] = {
                "state": "applied", "commit": "0" * 40,
            }

        with patch.object(gate.Path, "exists", exists):
            self.validate_mutation("agent-01.json", mutate)

    def test_report_cannot_claim_runtime_success(self):
        task = {"id": "review-test", "component": "Test", "requirements": ["Test:01"]}
        report = {
            "component": "Test", "checkpoint": "pin", "status": "reviewed",
            "requirements": ["Test:01"],
            "findings": [{"requirement": "Test:01", "state": "missing", "evidence": ["source file"], "next_action": "Review the owner."}],
            "saved_work": ["Inspected saved ref"], "prerequisites": ["Owner review"],
            "proposed_scopes": ["Exact owner path"], "remaining_gates": ["Actual speech"],
            "checks": {"rust": ["test"], "browser": ["test"], "execution": "not-run"},
        }
        gate.check_report(report, task, "pin")
        for key, value in [("status", "verified"), ("requirements", []), ("findings", [])]:
            invalid = deepcopy(report)
            invalid[key] = value
            with self.assertRaises(ValueError):
                gate.check_report(invalid, task, "pin")
        report["checks"]["execution"] = "passed"
        with self.assertRaises(ValueError):
            gate.check_report(report, task, "pin")

    def test_graph_rejects_cycles_and_missing_nodes(self):
        gate.check_graph({"review": [], "implementation": ["review"], "verification": ["implementation"]})
        for graph in [{"review": ["implementation"], "implementation": ["review"]}, {"review": ["missing"]}]:
            with self.assertRaises(ValueError):
                gate.check_graph(graph)

    def test_directory_overlap_detection(self):
        self.assertTrue(gate.overlaps("src/tooltip/", "src/tooltip/use_tooltip.rs"))
        self.assertTrue(gate.overlaps("src/lib.rs", "src/lib.rs"))
        self.assertFalse(gate.overlaps("src/tooltip/", "src/tooltip_extra/file.rs"))


if __name__ == "__main__":
    unittest.main()
