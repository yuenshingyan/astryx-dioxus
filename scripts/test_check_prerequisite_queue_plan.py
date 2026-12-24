"""Read-only tests for the prerequisite planning gate."""

from copy import deepcopy
from types import SimpleNamespace
import unittest
from unittest.mock import patch

import check_prerequisite_queue_plan as gate
from test_applied_review_history import AppliedReviewHistoryTests


class PlanTests(unittest.TestCase):
    def test_committed_plan_has_exact_coverage_and_only_selected_reviews(self):
        result = gate.validate()
        self.assertEqual(result["tasks"], 267)
        self.assertEqual(result["requirements"], 2208)
        item = next(row for row in gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")["local_requirement_closures"]
                    if row["component"] == "CommandPaletteItem")
        self.assertEqual(item["requirements"], [f"CommandPaletteItem:{i:02}" for i in range(1, 7)])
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

    def test_chat_list_closure_is_exact_and_keeps_original_hold_and_correction(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        closure = next(row for row in plan["local_requirement_closures"] if row["component"] == "ChatMessageList")
        self.assertEqual(closure["requirements"], [f"ChatMessageList:{n:02}" for n in range(1, 9)])
        task = next(row for row in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-07.json") if row["component"] == "ChatMessageList")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)
        self.assertEqual(plan["local_source_behavior_corrections"][0]["requirement"], "ChatMessageList:03")
        receipt = gate.read_json(gate.ROOT / closure["receipt"])
        self.assertFalse(receipt["full_component_complete"])
        self.assertEqual(set(receipt["requirements"]), set(closure["requirements"]))
        self.assertEqual(receipt["source_behavior_correction"]["unchecked_commit"], "97433a67a9bcda61f0c95499d9e797eb4d6c1ca2")

    def test_create_animator_closure_is_exact_and_keeps_its_parent_and_hold_open(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        closure = next(row for row in plan["local_requirement_closures"] if row["component"] == "createAnimator")
        self.assertEqual(closure["requirements"], [f"createAnimator:{number:02}" for number in range(1, 9)])
        task = next(row for row in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-07.json")
                    if row["id"] == "review-remaining-createAnimator")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)
        receipt = gate.read_json(gate.ROOT / closure["receipt"])
        self.assertFalse(receipt["full_component_complete"])
        self.assertEqual(set(receipt["requirements"]), set(closure["requirements"]))
        self.assertEqual(receipt["source_pin"], "476a3153417dbf75c565f7df05b0784e94ddd59e")
        self.assertEqual(receipt["verified_implementation_merge"], "81b48bbc34ec6f6abdd458f095e37ee114afcaac")
        self.assertTrue(receipt["remaining_gates"])

    def test_top_nav_menu_closure_is_exact_and_preserves_its_blocked_history(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        closure = next(row for row in plan["local_requirement_closures"] if row["component"] == "TopNavMenu")
        self.assertEqual(closure["requirements"], [f"TopNavMenu:{number:02}" for number in range(1, 6)])
        task = next(row for row in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-02.json")
                    if row["id"] == "review-remaining-TopNavMenu")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)
        receipt = gate.read_json(gate.ROOT / closure["receipt"])
        self.assertFalse(receipt["full_component_complete"])
        self.assertEqual(set(receipt["requirements"]), set(closure["requirements"]))
        self.assertEqual(receipt["verified_implementation_merge"], "1878d6c29664c9189e26fc77dd4a592bdf152e49")
        prior = gate.read_json(gate.ROOT / receipt["prior_blocked_receipt"]["path"])
        self.assertEqual(prior["status"], "blocked-native-basic-raster")
        self.assertEqual(prior["closed_requirements"], [])
        self.assertTrue(receipt["remaining_gates"])

    def test_canonical_coverage_needs_original_ancestor_not_a_postclosure_snapshot(self):
        for commit in ["0" * 40, "HEAD", "4013e9c03e36b8a069cdbbb9be4bf21eb73a3dac"]:
            with self.subTest(commit=commit):
                self.validate_mutation("prerequisite-plan.json", lambda plan: plan.update(canonical_open_checkpoint=commit))
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan.pop("canonical_open_checkpoint"))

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

    def test_inventory_correction_cannot_rewrite_a_non_inventory_requirement(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        row = deepcopy(plan["local_requirement_corrections"][0])
        row.update(requirement="useContainerReveal:01", original_text="Original behavior", corrected_text="Rewritten behavior")
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [{"tasks": [{"id": row["requirement"], "text": row["corrected_text"]}]}])
        with self.assertRaises(ValueError):
            gate.corrected_requirement_texts(gate.ROOT, {"local_requirement_corrections": [row]},
                                            {row["requirement"]: row["original_text"]},
                                            {row["requirement"]: row["corrected_text"]}, index)

    def test_inventory_correction_requires_ancestor_relationship(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        row = plan["local_requirement_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [{"tasks": [{"id": row["requirement"], "text": row["corrected_text"]}]}])
        with patch.object(gate.subprocess, "run", return_value=SimpleNamespace(returncode=1)) as ancestor:
            with self.assertRaisesRegex(ValueError, "ancestor unchecked"):
                gate.corrected_requirement_texts(gate.ROOT, plan,
                                                {row["requirement"]: row["original_text"]},
                                                {row["requirement"]: row["corrected_text"]}, index)
            ancestor.assert_called_once()

    def test_inventory_correction_cannot_use_an_already_checked_snapshot(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        row = plan["local_requirement_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [])
        with self.assertRaisesRegex(ValueError, "precede closure as an unchecked"):
            gate.corrected_requirement_texts(gate.ROOT, plan,
                                            {row["requirement"]: row["original_text"]},
                                            {row["requirement"]: row["corrected_text"]}, index)

    def test_behavior_correction_is_required_for_the_exact_open_source_contract(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan.update(local_source_behavior_corrections=[]))

    def test_behavior_correction_rejects_other_ids_text_kinds_and_sources(self):
        for field, value in [
            ("requirement", "ChatMessageList:02"), ("original_text", "invented original"),
            ("corrected_text", "invented correction"), ("kind", "associated-template-inventory"),
            ("source_path", "packages/core/src/Chat/Other.tsx"), ("source_pin", "0" * 40),
            ("source_git_blob", "0" * 40), ("source_sha256", "0" * 64),
            ("source_fixture", "../outside.tsx"), ("approval_doc", "README.md"), ("reason", ""),
        ]:
            with self.subTest(field=field):
                self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_source_behavior_corrections"][0].update({field: value}))

    def test_behavior_correction_rejects_duplicate_ids(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_source_behavior_corrections"].append(deepcopy(plan["local_source_behavior_corrections"][0])))

    def test_behavior_correction_requires_an_ancestor_unchecked_commit(self):
        row = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")["local_source_behavior_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [{"tasks": [{"id": row["requirement"], "text": row["corrected_text"]}]}])
        with patch.object(gate.subprocess, "run", return_value=SimpleNamespace(returncode=1)):
            with self.assertRaisesRegex(ValueError, "ancestor unchecked"):
                gate.corrected_requirement_texts(gate.ROOT, {"local_source_behavior_corrections": [row]},
                    {row["requirement"]: row["original_text"]}, {row["requirement"]: row["corrected_text"]}, index)

    def test_behavior_correction_cannot_use_an_already_checked_snapshot(self):
        row = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")["local_source_behavior_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [])
        with self.assertRaisesRegex(ValueError, "precede closure as an unchecked"):
            gate.corrected_requirement_texts(gate.ROOT, {"local_source_behavior_corrections": [row]},
                {row["requirement"]: row["original_text"]}, {row["requirement"]: row["corrected_text"]}, index)

    def test_behavior_correction_requires_unchanged_fixture_bytes(self):
        row = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")["local_source_behavior_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"])
        with patch.object(gate.Path, "read_bytes", return_value=b"changed source"):
            with self.assertRaisesRegex(ValueError, "source hashes changed"):
                gate.corrected_requirement_texts(gate.ROOT, {"local_source_behavior_corrections": [row]},
                    {row["requirement"]: row["original_text"]}, {row["requirement"]: row["corrected_text"]}, index)

    def test_ci_fetches_history_for_unchecked_ancestor_proof(self):
        self.assertIn("fetch-depth: 0", (gate.ROOT / ".github/workflows/ci.yml").read_text())

    def test_inventory_correction_requires_the_original_open_text(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(original_text="invented original"))

    def test_inventory_correction_rejects_duplicate_ids(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"].append(plan["local_requirement_corrections"][0]))

    def test_inventory_correction_requires_current_corrected_text(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(corrected_text="invented correction"))

    def test_inventory_correction_requires_the_pinned_source(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(source_pin="0" * 40))
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(source_sha256="0" * 64))
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(source_git_blob="0" * 40))

    def test_inventory_correction_requires_a_safe_fixture_path(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(source_fixture="../outside.doc.mjs"))

    def test_inventory_correction_requires_a_prior_unchecked_checkpoint(self):
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan["local_requirement_corrections"][0].update(unchecked_commit="6e208050cd4a619a897a4452a75babb4196e0554"))

    def test_container_reveal_closure_retains_corrected_source_and_parent_hold(self):
        plan = gate.read_json(gate.ROOT / ".pi/prerequisite-plan.json")
        row = next(row for row in plan["local_requirement_closures"] if row["component"] == "useContainerReveal")
        self.assertEqual(row["requirements"], [f"useContainerReveal:{n:02}" for n in range(1, 7)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-10.json") if task["component"] == "useContainerReveal")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)
        self.validate_mutation("prerequisite-plan.json", lambda plan: plan.update(local_requirement_corrections=[]))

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
