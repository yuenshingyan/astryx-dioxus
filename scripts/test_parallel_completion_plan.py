"""Read-only preservation and admission regressions for the parallel proposal."""

from copy import deepcopy
import unittest

import check_parallel_completion_plan as gate


class ParallelCompletionPlanTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.original = gate.read_json(gate.PLAN)

    def reject(self, mutate):
        plan = deepcopy(self.original)
        mutate(plan)
        with self.assertRaises(ValueError):
            gate.validate(plan)

    def test_committed_proposal_preserves_live_ownership_and_counts(self):
        checked = gate.validate()
        result = checked.get("proposal_baseline", checked)
        if "active_live_plan" in checked:
            self.assertLessEqual(set(checked["active_live_plan"]["eligible_ids"]), {
                "review-remaining-TopNavMenu", "review-remaining-ListItem",
                "review-remaining-ChatMessageList", "review-remaining-ResizeHandle",
            })
            self.assertFalse(checked["implementation_authorized"])
        self.assertEqual(result["live_tasks"], 267)
        self.assertEqual(result["open_requirements"], 2229)
        self.assertEqual(result["eligible"], 0)
        self.assertEqual(result["held"], 254)
        self.assertEqual(result["recorded_results"], 14)
        self.assertEqual(result["proposal_lanes"], 4)
        self.assertEqual(result["proposal_held"], 12)
        self.assertEqual(result["proposal_eligible"], 0)
        self.assertEqual(result["execution"], "not-started")

    def test_dispatch_cannot_be_enabled_by_this_document(self):
        self.reject(lambda p: p.update(dispatch_authorized=True))

    def test_backlog_cannot_duplicate_an_entry(self):
        self.reject(lambda p: p["backlog"].append(deepcopy(p["backlog"][0])))

    def test_backlog_cannot_omit_an_entry(self):
        self.reject(lambda p: p["backlog"].pop())

    def test_canonical_owner_cannot_move(self):
        self.reject(lambda p: p["backlog"][0].update(agent="agent-00"))

    def test_requirement_refs_cannot_be_dropped(self):
        self.reject(lambda p: p["proposed_tasks"][1]["requirement_refs"].pop())

    def test_future_phase_cannot_reassign_requirements(self):
        self.reject(lambda p: p["proposed_tasks"][1].update(requirements=["TopNavMenu:01"]))

    def test_phase_hold_cannot_be_removed(self):
        self.reject(lambda p: p["proposed_tasks"][0].update(hold=""))

    def test_gate_cannot_claim_approval(self):
        self.reject(lambda p: p["gates"][0].update(state="passed"))

    def test_task_ids_cannot_collide(self):
        self.reject(lambda p: p["proposed_tasks"][1].update(id=p["proposed_tasks"][0]["id"]))

    def test_prerequisite_must_exist(self):
        self.reject(lambda p: p["gates"][0]["requires"].append("undefined-gate"))

    def test_dependency_cycle_is_rejected(self):
        self.reject(lambda p: p["gates"][0]["requires"].append("parallel-verify-TopNavMenu"))

    def test_future_runtime_phase_cannot_skip_scope(self):
        self.reject(lambda p: p["proposed_tasks"][1].update(requires=[]))

    def test_known_api_gate_cannot_be_bypassed(self):
        self.reject(lambda p: p["proposed_tasks"][4]["requires"].remove("gate:list-item-action-approval"))

    def test_shared_generated_style_is_coordinator_owned(self):
        self.reject(lambda p: p["proposed_tasks"][1]["paths"].append("assets/astryx.css"))

    def test_directory_file_collision_is_rejected(self):
        self.reject(lambda p: p["proposed_tasks"][4]["paths"].append("src/top_nav"))

    def test_independent_verifier_cannot_be_implementation_owner(self):
        self.reject(lambda p: p["proposed_tasks"][2].update(agent="agent-02"))

    def test_report_scope_cannot_be_widened(self):
        self.reject(lambda p: p["proposed_tasks"][0]["paths"].append("docs/unrelated.json"))

    def test_live_queue_manifest_cannot_lose_preservation(self):
        self.reject(lambda p: p["baseline"]["protected_files_sha256"].pop(".pi/agent-queues/agent-01.json"))

    def test_archive_fingerprint_cannot_drift(self):
        self.reject(lambda p: p["baseline"].update(archive_fingerprint="0" * 64))

    def test_recorded_report_fingerprint_cannot_drift(self):
        self.reject(lambda p: p["baseline"].update(reports_fingerprint="0" * 64))

    def test_prerequisite_owner_cannot_move_to_consumer(self):
        def mutate(plan):
            gate = next(g for g in plan["gates"] if g["id"] == "gate:resizable-runtime")
            gate["prerequisite_owners"][0]["agent"] = "agent-05"
        self.reject(mutate)

    def test_missing_shared_owner_cannot_be_ignored(self):
        def mutate(plan):
            gate = next(g for g in plan["gates"] if g["id"] == "gate:list-swipe-motion")
            gate.pop("prerequisite_owners")
        self.reject(mutate)

    def test_unassigned_swipe_scope_cannot_claim_readiness(self):
        def mutate(plan):
            gate = next(g for g in plan["gates"] if g["id"] == "gate:list-swipe-motion")
            gate["unresolved_source_assignment"]["state"] = "ready"
        self.reject(mutate)

    def test_browser_parallelism_cannot_increase(self):
        self.reject(lambda p: p["scheduling"].update(max_browser_suites=4))


if __name__ == "__main__":
    unittest.main()
