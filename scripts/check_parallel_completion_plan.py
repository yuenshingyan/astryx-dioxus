#!/usr/bin/env python3
"""Validate a non-dispatchable proposal without changing the live queue plan."""

from collections import Counter
import hashlib
import json
from pathlib import Path

import check_prerequisite_queue_plan as live_gate
from parallel_review_activation import original_bytes, original_json, original_reports

ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT / ".pi/parallel-completion-plan.json"


def read_json(path):
    return json.loads(path.read_text())


def fingerprint(root, paths):
    digest = hashlib.sha256()
    for path in sorted(paths):
        digest.update(path.encode() + b"\0" + (root / path).read_bytes() + b"\0")
    return digest.hexdigest()


def overlaps(left, right):
    left, right = Path(left), Path(right)
    return left == right or left in right.parents or right in left.parents


def validate(plan=None):
    plan = read_json(PLAN) if plan is None else plan
    if (plan.get("version") != 1
            or plan.get("kind") != "non-dispatchable-parallel-completion-proposal"
            or plan.get("dispatch_authorized") is not False):
        raise ValueError("This proposal must not authorize dispatch")
    settings = read_json(ROOT / ".pi/agent-queues.json")
    if settings["version"] != 2 or len(settings["agents"]) != 10:
        raise ValueError("Use the existing version-2 settings and ten agent IDs")
    live = [task for agent in settings["agents"]
            for task in read_json(ROOT / f".pi/agent-queues/{agent}.json")]
    active_counts = live_gate.validate()
    is_activated = bool(read_json(ROOT / ".pi/prerequisite-plan.json").get("parallel_review_activation"))
    if is_activated:
        # Validate the proposal as its immutable historical snapshot. The live
        # gate independently authenticates the authorized activation delta.
        live = [task for agent in settings["agents"]
                for task in original_json(ROOT, f".pi/agent-queues/{agent}.json")]
    by_id = {task["id"]: task for task in live}
    reviews = {task["component"]: task for task in live if task["phase"] == "review"}
    inventory = read_json(ROOT / "docs/component-integration.json")["components"]
    outside = {row["component"]: row for row in inventory if row["integration_status"] != "merged"}
    baseline = plan["baseline"]
    counts = {**active_counts,
              "eligible": sum(not task.get("hold") and not task.get("result") for task in live),
              "held": sum(bool(task.get("hold")) for task in live)}
    actual = {"live_tasks": len(live), "open_requirements": counts["requirements"],
              "eligible": counts["eligible"], "held": counts["held"],
              "recorded_results": sum(bool(task.get("result")) for task in live),
              "held_result_overlap": sum(bool(task.get("hold") and task.get("result")) for task in live),
              "inventory_total": len(inventory), "inventory_outside": len(outside),
              "inventory_integrated": len(inventory) - len(outside)}
    if any(baseline.get(key) != value for key, value in actual.items()):
        raise ValueError("Proposal counts do not match the current canonical/live inventory")
    protected = {".pi/agent-queues.json", ".pi/astryx-batches.json", ".pi/prerequisite-plan.json",
                 "COMPONENT_CHECKLIST.md", "docs/component-integration.json",
                 "docs/prerequisite-reconciliation.json"}
    protected.update(f".pi/agent-queues/{agent}.json" for agent in settings["agents"])
    if set(baseline["protected_files_sha256"]) != protected:
        raise ValueError("The preservation manifest must cover every live queue and canonical input")
    for path, digest in baseline["protected_files_sha256"].items():
        data = original_bytes(ROOT, path) if is_activated else (ROOT / path).read_bytes()
        if hashlib.sha256(data).hexdigest() != digest:
            raise ValueError(f"Protected proposal input changed: {path}")
    archives = [p.relative_to(ROOT).as_posix() for p in (ROOT / ".pi/queue-history").rglob("*") if p.is_file()]
    reports = (original_reports(ROOT) if is_activated else
               [p.relative_to(ROOT).as_posix() for p in (ROOT / "docs/prerequisite-reviews").glob("*.json")])
    if (fingerprint(ROOT, archives) != baseline["archive_fingerprint"]
            or fingerprint(ROOT, reports) != baseline["reports_fingerprint"]):
        raise ValueError("Historical archives or recorded reports changed")
    backlog = plan["backlog"]
    if Counter(row["component"] for row in backlog) != Counter(outside.keys()):
        raise ValueError("Every outside inventory entry must appear exactly once")
    for row in backlog:
        task = reviews[row["component"]]
        if (row["canonical_task"] != task["id"] or row["agent"] != task["owner"]
                or row["requirement_refs"] != task["requirements"] or not row["hold"]):
            raise ValueError("Backlog references must retain the exact canonical owner, IDs and hold")
    tasks, gates = plan["proposed_tasks"], plan["gates"]
    nodes = tasks + gates
    if len({node["id"] for node in nodes}) != len(nodes):
        raise ValueError("Proposed task/gate IDs must be unique")
    graph = {node["id"]: node["requires"] for node in nodes}
    for parents in graph.values():
        if not set(parents) <= graph.keys():
            raise ValueError("A prerequisite refers to an undefined task or gate")
    visiting, visited = set(), set()

    def visit(ident):
        if ident in visiting:
            raise ValueError("Parallel proposal contains a dependency cycle")
        if ident in visited:
            return
        visiting.add(ident)
        for parent in graph[ident]:
            visit(parent)
        visiting.remove(ident)
        visited.add(ident)

    for ident in graph:
        visit(ident)
    if any(gate["state"] != "pending" for gate in gates):
        raise ValueError("This proposal cannot mark an approval or prerequisite passed")
    for gate in gates:
        owners = gate.get("prerequisite_owners", [])
        if gate["id"] in {"gate:list-swipe-motion", "gate:resizable-runtime"} and not owners:
            raise ValueError("Shared prerequisites must name their existing owner tasks")
        for owner in owners:
            canonical = reviews[owner["component"]]
            if (owner["canonical_task"] != canonical["id"]
                    or owner["agent"] != canonical["owner"] or not owner["paths"]):
                raise ValueError("A shared prerequisite cannot move to a consumer or another owner")
        assignment = gate.get("unresolved_source_assignment")
        if assignment and (assignment["scope_assignment_owner"] != "coordinator"
                           or assignment["state"] != "scope-assignment-required"):
            raise ValueError("Unassigned source-owner work must remain an explicit scope hold")
    for task in tasks:
        canonical = reviews[task["component"]]
        if (task["agent"] not in settings["agents"] or not task["hold"]
                or task["requirement_refs"] != canonical["requirements"]
                or task["checks"]["execution"] != "not-run"):
            raise ValueError("Every phase needs one existing agent, exact refs, a hold and honest unrun checks")
        if task["kind"] == "existing-review-reference":
            if (task["id"] != canonical["id"] or canonical.get("result")
                    or task["agent"] != canonical["owner"] or task["paths"] != canonical["paths"]
                    or task["hold"] != canonical["hold"] or task["requirements"] != canonical["requirements"]):
                raise ValueError("Reuse only unexecuted existing reviews without changing their original scope")
        elif (task["kind"] != "future-draft" or task["requirements"]
              or task["id"] in by_id):
            raise ValueError("Future phases must have new IDs and must not own canonical requirements")
        if task["phase"] == "implementation" and task["agent"] != canonical["owner"]:
            raise ValueError("Implementation must retain the component owner")
        if task["phase"] == "verification" and task["agent"] == canonical["owner"]:
            raise ValueError("Verification must have an independent agent")
        for path in task["paths"]:
            if Path(path).is_absolute() or ".." in Path(path).parts or "*" in path:
                raise ValueError("Worker paths must be narrow relative file paths")
            if any(overlaps(path, shared) for shared in plan["coordinator_paths"]):
                raise ValueError("A worker scope overlaps a coordinator-owned path")
    for phase in ("review", "implementation", "verification"):
        peers = [task for task in tasks if task["phase"] == phase]
        if len({task["agent"] for task in peers}) != len(peers):
            raise ValueError("A parallel wave cannot occupy the same agent twice")
        for index, left in enumerate(peers):
            for right in peers[index + 1:]:
                if any(overlaps(a, b) for a in left["paths"] for b in right["paths"]):
                    raise ValueError("Parallel worker write scopes overlap")
    waves = plan["first_wave"]
    if len(waves) != 4 or len(tasks) != 12:
        raise ValueError("The first proposal must contain four complete three-phase lanes")
    if Counter(wave["component"] for wave in waves) != Counter(task["component"] for task in tasks if task["phase"] == "review"):
        raise ValueError("Every first-wave component must have exactly one existing review")
    for wave in waves:
        component_tasks = [task for task in tasks if task["component"] == wave["component"]]
        if (Counter(task["phase"] for task in component_tasks) != Counter(["review", "implementation", "verification"])
                or wave["acceptance_requirements"] != reviews[wave["component"]]["requirements"]):
            raise ValueError("Each lane must retain all canonical gates across its three phases")
        for field in ("review_task", "implementation_task", "verification_task", "scope_gate", "wiring_gate"):
            if wave[field] not in graph:
                raise ValueError("A lane references a missing phase or coordinator gate")
        implementation = wave["implementation_task"]
        verification = wave["verification_task"]
        if (graph[wave["review_task"]] != ["gate:dispatch-readiness"]
                or graph[wave["scope_gate"]] != [wave["review_task"]]
                or graph[wave["wiring_gate"]] != [implementation]
                or wave["scope_gate"] not in graph[implementation]
                or wave["wiring_gate"] not in graph[verification]):
            raise ValueError("Every phase must retain its admission and coordinator-wiring prerequisites")
        for blocker in wave["known_blockers"]:
            target = verification if blocker == "strict-topnav-paint" else implementation
            if "gate:" + blocker not in graph[target]:
                raise ValueError("A known API, prerequisite or acceptance blocker was bypassed")
    resources = plan["scheduling"]
    if (resources["max_active_workers"] != 4 or resources["max_heavy_builds"] != 2
            or resources["max_browser_suites"] != 1 or resources["max_publications"] != 1):
        raise ValueError("Retain the reviewed isolation and serialization limits")
    result = {**actual, "proposal_lanes": len(waves), "proposal_phase_records": len(tasks),
              "proposal_held": len(tasks), "proposal_eligible": 0, "execution": "not-started"}
    if is_activated:
        return {"proposal_baseline": result, "active_live_plan": active_counts,
                "implementation_authorized": False, "execution": "not-started-by-activation"}
    return result


if __name__ == "__main__":
    try:
        print(json.dumps(validate(), indent=2))
    except (KeyError, TypeError, OSError, ValueError) as err:
        raise SystemExit(f"Parallel completion proposal is invalid: {err}") from err
