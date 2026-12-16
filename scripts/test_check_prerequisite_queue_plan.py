"""Read-only tests for the prerequisite planning gate."""

from copy import deepcopy
import unittest
from unittest.mock import patch

import check_prerequisite_queue_plan as gate


class PlanTests(unittest.TestCase):
    def test_committed_plan_has_exact_coverage_and_only_selected_reviews(self):
        result = gate.validate()
        self.assertEqual(result["tasks"], 267)
        self.assertEqual(result["requirements"], 2264)
        self.assertEqual(result["held"], 263)
        self.assertLessEqual(set(result["eligible_ids"]), {
            "review-remaining-useImperativeDialog",
            "review-remaining-Tooltip",
            "review-remaining-useTooltip",
            "review-remaining-useLayer",
        })

    def validate_mutation(self, filename, mutate):
        original = gate.read_json

        def read(path):
            value = original(path)
            if path.as_posix().endswith(filename):
                value = deepcopy(value)
                mutate(value)
            return value

        with patch.object(gate, "read_json", side_effect=read):
            with self.assertRaises(ValueError):
                gate.validate()

    def test_indicator_focus_closure_has_four_ids_and_retains_its_hold(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        closure = next(row for row in plan["local_requirement_closures"] if row["component"] == "useIndicatorFocusRing")
        self.assertEqual(closure["requirements"], [f"useIndicatorFocusRing:{number:02}" for number in range(1, 5)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-04.json") if task["component"] == "useIndicatorFocusRing")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_sticky_columns_closure_has_four_ids_and_retains_its_hold(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        closure = next(row for row in plan["local_requirement_closures"] if row["component"] == "useTableStickyColumns")
        self.assertEqual(closure["requirements"], [f"useTableStickyColumns:{number:02}" for number in range(1, 5)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-08.json") if task["component"] == "useTableStickyColumns")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_closures_cannot_lose_their_registry(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan.update(local_requirement_closures=[]))

    def test_closures_cannot_change_their_receipt_hash(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_closures"][0].update(sha256="0" * 64))

    def test_closures_require_passing_runtime_proof(self):
        def mutate(receipt):
            receipt["verification"]["checks"][0]["exit_code"] = 1
        self.validate_mutation("prerequisite-implementation/useMediaQuery.json", mutate)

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
