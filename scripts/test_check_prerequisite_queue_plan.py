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
        self.assertEqual(result["requirements"], 2229)
        item = next(row for row in gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")["local_requirement_closures"]
                    if row["component"] == "CommandPaletteItem")
        self.assertEqual(item["requirements"], [f"CommandPaletteItem:{i:02}" for i in range(1, 7)])
        self.assertEqual(result["held"], 250)
        # Four newly selected reviews can complete without rewriting the prior14.
        self.assertEqual(result["recorded_results"] + result["eligible"], 18)
        self.assertLessEqual(set(result["eligible_ids"]), {
            "review-remaining-Table", "review-remaining-createAnimator",
            "review-remaining-createPanGesture", "review-remaining-useResizable",
            "review-remaining-CommandPaletteGroup", "review-remaining-LayerProvider",
            "review-remaining-Dialog", "review-remaining-ChatComposerTokenElement",
            "review-remaining-DateInput", "review-remaining-RichTextEditor",
            "review-remaining-TopNavMenu", "review-remaining-ListItem",
            "review-remaining-ChatMessageList", "review-remaining-ResizeHandle",
        })

    def test_selection_counts_survive_unstarted_partial_and_completed_runs(self):
        original = gate.read_json
        plan = original(gate.ROOT / ".pi/prerequisite-plan.json")
        selected = sorted(f"review-remaining-{name}" for name in
                          ("TopNavMenu", "ListItem", "ChatMessageList", "ResizeHandle"))
        tasks = {task["id"]: task for agent in range(1, 11)
                 for task in original(gate.ROOT / f".pi/agent-queues/agent-{agent:02}.json")}
        report_tasks = {gate.ROOT / task["paths"][0]: task for ident, task in tasks.items() if ident in selected}
        exists = gate.Path.exists
        self.assertEqual(len(selected), 4)
        for completed in (0, 2, 4):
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

            def fixture_read(path):
                if path in report_tasks:
                    task = report_tasks[path]
                    return {"component": task["component"], "checkpoint": task["checkpoint"],
                            "status": "reviewed", "requirements": task["requirements"],
                            "findings": [{"requirement": ident, "state": "verification-needed",
                                          "evidence": "In-memory count-progression test fixture.",
                                          "next_action": "No runtime execution is claimed."}
                                         for ident in task["requirements"]],
                            "saved_work": ["Unit fixture only"], "prerequisites": ["Unit fixture only"],
                            "proposed_scopes": ["Unit fixture only"],
                            "checks": {"rust": [], "browser": [], "execution": "not-run"},
                            "remaining_gates": ["All actual runtime and parent gates remain open."]}
                return read(path)

            with self.subTest(completed=completed), \
                    patch.object(gate, "read_json", side_effect=fixture_read), \
                    patch.object(gate.Path, "exists", lambda path: path in report_tasks or exists(path)):
                result = gate.validate()
                self.assertEqual(result["eligible"], 4 - completed)
                self.assertEqual(result["recorded_results"], 14 + completed)
                self.assertEqual(result["held"], 250)

    def test_parallel_activation_cannot_authorize_implementation(self):
        self.validate_mutation("parallel-review-activation.json", lambda record: record.update(implementation_authorized=True))

    def test_parallel_activation_cannot_select_another_component(self):
        self.validate_mutation("parallel-review-activation.json", lambda record: record["components"].append("useTranslator"))

    def test_parallel_activation_cannot_widen_review_instructions(self):
        def mutate(tasks):
            next(task for task in tasks if task["component"] == "ListItem")["instructions"] += " Edit runtime code."
        self.validate_mutation("agent-01.json", mutate)

    def test_parallel_activation_cannot_change_source_checkpoint(self):
        def mutate(tasks):
            next(task for task in tasks if task["component"] == "TopNavMenu")["checkpoint"] = "0" * 40
        self.validate_mutation("agent-02.json", mutate)

    def test_parallel_activation_cannot_release_an_unselected_hold(self):
        def mutate(tasks):
            next(task for task in tasks if task.get("hold") and task["component"] != "ResizeHandle").pop("hold")
        self.validate_mutation("agent-05.json", mutate)

    def test_parallel_activation_cannot_erase_historical_instructions(self):
        def mutate(tasks):
            next(task for task in tasks if task["component"] == "ChatMessageList").pop("historical_instructions")
        self.validate_mutation("agent-07.json", mutate)

    def test_parallel_activation_cannot_change_pinned_source_hash(self):
        def mutate(record):
            key = next(iter(record["source_files_sha256"]))
            record["source_files_sha256"][key] = "0" * 64
        self.validate_mutation("parallel-review-activation.json", mutate)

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

    def test_inventory_correction_cannot_rewrite_a_non_inventory_requirement(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        row = deepcopy(ledger["local_requirement_corrections"][0])
        row.update(requirement="useContainerReveal:01", original_text="Original behavior", corrected_text="Rewritten behavior")
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [{"tasks": [{"id": row["requirement"], "text": row["corrected_text"]}]}])
        with self.assertRaises(ValueError):
            gate.corrected_requirement_texts(gate.ROOT, {"local_requirement_corrections": [row]},
                                            {row["requirement"]: row["original_text"]},
                                            {row["requirement"]: row["corrected_text"]}, index)

    def test_inventory_correction_requires_ancestor_relationship(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        row = ledger["local_requirement_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [{"tasks": [{"id": row["requirement"], "text": row["corrected_text"]}]}])
        with patch.object(gate.subprocess, "run", return_value=SimpleNamespace(returncode=1)) as ancestor:
            with self.assertRaisesRegex(ValueError, "ancestor unchecked"):
                gate.corrected_requirement_texts(gate.ROOT, ledger,
                                                {row["requirement"]: row["original_text"]},
                                                {row["requirement"]: row["corrected_text"]}, index)
            ancestor.assert_called_once()

    def test_inventory_correction_cannot_use_an_already_checked_snapshot(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        row = ledger["local_requirement_corrections"][0]
        index = SimpleNamespace(PIN=row["source_pin"], inventory=lambda _: [])
        with self.assertRaisesRegex(ValueError, "precede closure as an unchecked"):
            gate.corrected_requirement_texts(gate.ROOT, ledger,
                                            {row["requirement"]: row["original_text"]},
                                            {row["requirement"]: row["corrected_text"]}, index)

    def test_ci_fetches_history_for_unchecked_ancestor_proof(self):
        self.assertIn("fetch-depth: 0", (gate.ROOT / ".github/workflows/ci.yml").read_text())

    def test_inventory_correction_requires_the_original_open_text(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(original_text="invented original"))

    def test_inventory_correction_rejects_duplicate_ids(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"].append(ledger["local_requirement_corrections"][0]))

    def test_inventory_correction_requires_current_corrected_text(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(corrected_text="invented correction"))

    def test_inventory_correction_requires_the_pinned_source(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(source_pin="0" * 40))
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(source_sha256="0" * 64))
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(source_git_blob="0" * 40))

    def test_inventory_correction_requires_a_safe_fixture_path(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(source_fixture="../outside.doc.mjs"))

    def test_inventory_correction_requires_a_prior_unchecked_checkpoint(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_corrections"][0].update(unchecked_commit="98610ba1c1a17fb7b4acbe19e7dfefbdf6b8abe5"))

    def test_local_closure_has_three_ids_without_releasing_its_parent(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        closure = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useMediaQuery")
        self.assertEqual(closure["requirements"], ["useMediaQuery:01", "useMediaQuery:02", "useMediaQuery:03"])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-03.json") if task["component"] == "useMediaQuery")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_image_mode_closure_has_five_ids_and_retains_its_hold(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        closure = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useImageMode")
        self.assertEqual(closure["requirements"], [f"useImageMode:{number:02}" for number in range(1, 6)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-03.json") if task["component"] == "useImageMode")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_grid_focus_closure_has_nine_ids_and_retains_its_hold(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        closure = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useGridFocus")
        self.assertEqual(closure["requirements"], [f"useGridFocus:{number:02}" for number in range(1, 10)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-08.json") if task["component"] == "useGridFocus")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_indicator_focus_closure_has_four_ids_and_retains_its_hold(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        closure = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useIndicatorFocusRing")
        self.assertEqual(closure["requirements"], [f"useIndicatorFocusRing:{number:02}" for number in range(1, 5)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-04.json") if task["component"] == "useIndicatorFocusRing")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_sticky_columns_closure_has_four_ids_and_retains_its_hold(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        closure = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useTableStickyColumns")
        self.assertEqual(closure["requirements"], [f"useTableStickyColumns:{number:02}" for number in range(1, 5)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-08.json") if task["component"] == "useTableStickyColumns")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)

    def test_container_reveal_closure_retains_corrected_source_and_parent_hold(self):
        ledger = gate.read_json(gate.ROOT / "docs/prerequisite-reconciliation.json")
        row = next(row for row in ledger["local_requirement_closures"] if row["component"] == "useContainerReveal")
        self.assertEqual(row["requirements"], [f"useContainerReveal:{n:02}" for n in range(1, 7)])
        task = next(task for task in gate.read_json(gate.ROOT / ".pi/agent-queues/agent-10.json") if task["component"] == "useContainerReveal")
        self.assertEqual(task["requirements"], [])
        self.assertTrue(task["hold"])
        self.assertNotIn("result", task)
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger.update(local_requirement_corrections=[]))

    def test_local_closure_cannot_lose_its_evidence_registry(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger.update(local_requirement_closures=[]))

    def test_local_closure_cannot_duplicate_a_requirement_owner(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_closures"].append(ledger["local_requirement_closures"][0]))

    def test_local_closure_receipt_hash_is_checked(self):
        self.validate_mutation("prerequisite-reconciliation.json", lambda ledger: ledger["local_requirement_closures"][0].update(sha256="0" * 64))

    def test_local_closure_requires_executed_browser_evidence(self):
        def mutate(receipt):
            receipt["verification"]["checks"] = [check for check in receipt["verification"]["checks"] if check["kind"] != "browser"]
        self.validate_mutation("prerequisite-implementation/useMediaQuery.json", mutate)

    def test_local_closure_requires_passing_checks(self):
        def mutate(receipt):
            receipt["verification"]["checks"][0]["exit_code"] = 1
        self.validate_mutation("prerequisite-implementation/useMediaQuery.json", mutate)

    def test_local_closure_cannot_silently_close_parent_gates(self):
        self.validate_mutation("prerequisite-implementation/useMediaQuery.json", lambda receipt: receipt.update(remaining_gates=[]))
        self.validate_mutation("prerequisite-implementation/useMediaQuery.json", lambda receipt: receipt.update(full_component_complete=True))

    def test_local_closure_cannot_lose_integration_readiness_provenance(self):
        def mutate(inventory):
            row = next(row for row in inventory["components"] if row["component"] == "useMediaQuery")
            row.pop("local_acceptance")
        self.validate_mutation("component-integration.json", mutate)

    def test_checked_requirement_cannot_be_deleted_instead_of_preserved(self):
        original = gate.Path.read_text
        target = gate.ROOT / "COMPONENT_CHECKLIST.md"
        archive = gate.read_json(gate.ROOT / ".pi/queue-history/98610ba1c1a17fb7b4acbe19e7dfefbdf6b8abe5/astryx-batches.json")
        text = next(task["text"] for queue in archive["agents"].values() for entry in queue for task in entry["tasks"] if task["id"] == "useMediaQuery:01")

        def read(path, *args, **kwargs):
            value = original(path, *args, **kwargs)
            return value.replace("  - [x] " + text, "") if path == target else value

        with patch.object(gate.Path, "read_text", read):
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

    def test_closed_group_report_and_result_cannot_be_removed_together(self):
        target = gate.ROOT / "docs/prerequisite-reviews/CommandPaletteGroup.json"
        original = gate.Path.exists

        def exists(path):
            return False if path == target else original(path)

        def mutate(tasks):
            next(task for task in tasks if task["component"] == "CommandPaletteGroup").pop("result")

        with patch.object(gate.Path, "exists", exists):
            self.validate_mutation("agent-06.json", mutate)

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
