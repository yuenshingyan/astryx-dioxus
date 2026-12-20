#!/usr/bin/env python3
"""Check the planning-only queues without running agents, builds, or browsers."""

import argparse
from collections import Counter
import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess

from parallel_review_activation import validate_activation

ROOT = Path(__file__).resolve().parents[1]
PILOT = {"Tooltip", "useTooltip", "useImperativeDialog"}
# Only this audited false template-inventory statement may differ from the archive.
# A kind label or a genuine template alone must never authorize arbitrary prose edits.
AUDITED_TEMPLATE_CORRECTIONS = {
    "useContainerReveal:06": (
        "No UI style presets, own named inline examples, or associated templates.",
        "No UI style presets or own named inline examples. Associated `useContainerRevealHookUsage` — **useContainerReveal — Reveal-on-hover Row Actions**: three file rows retain mounted Edit/Delete actions and reveal them on hover or keyboard focus.",
        "packages/cli/assets/templates/blocks/components/Hooks/useContainerRevealHookUsage.doc.mjs",
        "7a692ccc2db5e999779f56fd90ebad53aecf7cc3",
        "5fcb4b37034473e29480ce8bd9b29a4b176d11ceffb788523c941e043b35e615",
    ),
}
SHARED = {
    "src/lib.rs", "src/dialog/mod.rs", "src/tooltip/mod.rs",
    "examples/showcase.rs", "assets/astryx.css", "assets/styles/order.txt",
}
REPORT_FIELDS = {
    "component", "checkpoint", "status", "requirements", "findings",
    "saved_work", "prerequisites", "proposed_scopes", "checks", "remaining_gates",
}


def read_json(path):
    return json.loads(path.read_text())


def overlaps(left, right):
    left, right = left.rstrip("/"), right.rstrip("/")
    return left == right or left.startswith(right + "/") or right.startswith(left + "/")


def check_graph(graph):
    visiting, visited = set(), set()

    def visit(node):
        if node not in graph:
            raise ValueError(f"Missing prerequisite: {node}")
        if node in visiting:
            raise ValueError(f"Prerequisite cycle at {node}")
        if node in visited:
            return
        visiting.add(node)
        for dependency in graph[node]:
            visit(dependency)
        visiting.remove(node)
        visited.add(node)

    for node in graph:
        visit(node)


def check_report(report, task, checkpoint):
    if set(report) != REPORT_FIELDS:
        raise ValueError(f"Report fields do not match the contract: {task['id']}")
    if report["component"] != task["component"] or report["checkpoint"] != checkpoint:
        raise ValueError(f"Report identity does not match its task: {task['id']}")
    if report["status"] not in {"reviewed", "blocked"}:
        raise ValueError("A planning report cannot claim runtime verification")
    if report["requirements"] != task["requirements"]:
        raise ValueError(f"Report omitted or changed requirements: {task['id']}")
    findings = report["findings"]
    if not isinstance(findings, list) or Counter(f.get("requirement") for f in findings) != Counter(task["requirements"]):
        raise ValueError("Give each assigned requirement exactly one finding")
    for finding in findings:
        if finding.get("state") not in {"existing", "missing", "verification-needed", "blocked"}:
            raise ValueError("A finding must separate implementation from verification")
        if not finding.get("evidence") or not finding.get("next_action"):
            raise ValueError("Each finding needs evidence and a next action")
    for key in ("saved_work", "prerequisites", "proposed_scopes", "remaining_gates"):
        if not isinstance(report[key], list) or not report[key]:
            raise ValueError(f"Report needs a nonempty {key} list")
    if not isinstance(report["checks"], dict) or set(report["checks"]) != {"rust", "browser", "execution"}:
        raise ValueError("Declare Rust/browser suites and execution limits")
    if report["checks"]["execution"] != "not-run":
        raise ValueError("This queue does not execute runtime checks")
    for kind in ("rust", "browser"):
        if not isinstance(report["checks"][kind], list) or any(not isinstance(suite, str) for suite in report["checks"][kind]):
            raise ValueError("Suite declarations must be arrays of names")


def applied_report_assignment(root, task, closed_requirements):
    """Use recorded assignments only after the separate executed-closure gate passed."""
    if not closed_requirements:
        return task
    result = task.get("result")
    if not isinstance(result, dict) or result.get("state") != "applied":
        raise ValueError("A historical report with closed IDs needs its preserved applied result")
    commit = result.get("commit", "")
    owner = task.get("owner")
    if (not isinstance(commit, str) or len(commit) != 40
            or any(char not in "0123456789abcdef" for char in commit)
            or not isinstance(owner, str)
            or owner not in {f"agent-{number:02}" for number in range(1, 11)}):
        raise ValueError("A closed applied review needs its recorded full commit and owner")
    report_path = f"docs/prerequisite-reviews/{task['component']}.json"
    try:
        ancestor = subprocess.run(
            ["git", "merge-base", "--is-ancestor", commit, "HEAD"], cwd=root,
            capture_output=True, check=False,
        )
        if ancestor.returncode != 0:
            raise ValueError("A closed applied report needs an available ancestor result commit")
        report_bytes = subprocess.check_output(
            ["git", "show", f"{commit}:{report_path}"], cwd=root, stderr=subprocess.PIPE,
        )
        queue = json.loads(subprocess.check_output(
            ["git", "show", f"{commit}:.pi/agent-queues/{owner}.json"], cwd=root,
            stderr=subprocess.PIPE,
        ))
        if not isinstance(queue, list) or any(not isinstance(prior, dict) for prior in queue):
            raise ValueError("Recorded review queue must contain task objects")
        assignments = [prior for prior in queue if prior.get("id") == task["id"]]
        if len(assignments) != 1:
            raise ValueError("Recorded applied review needs exactly one original assignment")
        prior = assignments[0]
        original_ids = prior["requirements"]
        mutable = {"requirements", "hold", "result"}
        if ({key: value for key, value in prior.items() if key not in mutable}
                != {key: value for key, value in task.items() if key not in mutable}
                or prior.get("phase") != "review"
                or not isinstance(original_ids, list)
                or any(not isinstance(ident, str) for ident in original_ids)
                or len(set(original_ids)) != len(original_ids)
                or not set(closed_requirements) <= set(original_ids)
                or task["requirements"] != [ident for ident in original_ids if ident not in closed_requirements]
                or not task.get("hold")
                or (prior.get("hold") and task["hold"] != prior["hold"])
                or (root / report_path).read_bytes() != report_bytes):
            raise ValueError("Closed applied review changed its original assignment, report or hold")
        check_report(json.loads(report_bytes), prior, prior["checkpoint"])
    except (OSError, subprocess.CalledProcessError, json.JSONDecodeError, KeyError, TypeError) as err:
        raise ValueError("Cannot verify the recorded applied review assignment and report") from err
    return {**task, "requirements": original_ids}


def check_retained_applied_result(root, task, receipt):
    """A hashed coordinator receipt must detect deletion of both live artifacts."""
    retained = receipt.get("history_preservation", {}).get("retained_applied_review")
    if retained is None:
        return
    report_path = root / f"docs/prerequisite-reviews/{task['component']}.json"
    try:
        if (retained.get("checkpoint") != task["checkpoint"]
                or retained.get("result") != task.get("result")
                or retained.get("result", {}).get("state") != "applied"
                or hashlib.sha256(report_path.read_bytes()).hexdigest() != retained.get("report_sha256")):
            raise ValueError("A retained applied report or result was changed or removed")
    except (OSError, TypeError, AttributeError) as err:
        raise ValueError("Cannot verify the receipt-anchored applied report and result") from err


def check_closure_coverage(originals, current, claimed):
    if (not set(current) <= set(originals)
            or set(claimed) != set(originals) - set(current)
            or any(count != 1 for count in claimed.values())):
        raise ValueError("Every newly checked requirement needs exactly one verified local closure")


def corrected_requirement_texts(root, registry, originals, current_texts, index):
    """Audit template-inventory corrections committed before checkbox closure."""
    expected = dict(originals)
    seen = set()
    for row in registry.get("local_requirement_corrections", []):
        ident = row["requirement"]
        component = ident.split(":", 1)[0]
        path = Path(row["source_fixture"])
        commit = row["unchecked_commit"]
        audit = tuple(row.get(key) for key in (
            "original_text", "corrected_text", "source_path", "source_git_blob", "source_sha256",
        ))
        if (ident in seen or ident not in originals
                or AUDITED_TEMPLATE_CORRECTIONS.get(ident) != audit
                or row.get("kind") != "associated-template-inventory"
                or row.get("original_text") != originals[ident]
                or not row.get("reason") or not row.get("template_name")
                or row.get("corrected_text") == originals[ident]
                or current_texts.get(ident) != row.get("corrected_text")
                or row.get("source_pin") != index.PIN
                or not row.get("source_path", "").startswith("packages/cli/assets/templates/blocks/")
                or not row["source_path"].endswith(".doc.mjs")
                or path.is_absolute() or ".." in path.parts
                or not path.as_posix().startswith("tests/fixtures/")
                or len(commit) != 40 or any(c not in "0123456789abcdef" for c in commit)):
            raise ValueError("Invalid source-backed template inventory correction")
        data = (root / path).read_bytes()
        blob = hashlib.sha1(f"blob {len(data)}\0".encode() + data).hexdigest()
        source = data.decode("utf-8")
        if (blob != row.get("source_git_blob")
                or hashlib.sha256(data).hexdigest() != row.get("source_sha256")
                or f"exampleFor: '{component}'" not in source
                or f"name: '{row['template_name']}'" not in source):
            raise ValueError("Inventory correction source metadata or hashes changed")
        ancestor = subprocess.run(
            ["git", "merge-base", "--is-ancestor", commit, "HEAD"], cwd=root,
            capture_output=True, check=False,
        )
        if ancestor.returncode != 0:
            raise ValueError("Inventory correction needs an available ancestor unchecked commit")
        prior = subprocess.check_output(
            ["git", "show", f"{commit}:COMPONENT_CHECKLIST.md"], cwd=root, text=True,
        )
        unchecked = {task["id"]: task["text"]
                     for entry in index.inventory(prior) for task in entry["tasks"]}
        if unchecked.get(ident) != row["corrected_text"]:
            raise ValueError("Inventory correction must precede closure as an unchecked requirement")
        expected[ident] = row["corrected_text"]
        seen.add(ident)
    return expected


def check_local_requirement_closures(root, checkpoint, ledger, integration, index, tasks):
    original = read_json(root / f".pi/queue-history/{checkpoint}/astryx-batches.json")
    original_requirements = {
        task["id"]: task["text"]
        for queue in original["agents"].values() for entry in queue for task in entry["tasks"]
    }
    checklist = (root / "COMPONENT_CHECKLIST.md").read_text()
    current = {task["id"] for entry in index.inventory(checklist) for task in entry["tasks"]}
    # Include checked details without renumbering canonical IDs. The archive's
    # already-checked requirements are not new local closure claims.
    unmarked = "\n".join(
        line.replace("- [x]", "- [ ]", 1) if line.lstrip().startswith("- [x]") else line
        for line in checklist.splitlines()
    )
    all_requirements = {
        task["id"]: task["text"]
        for entry in index.inventory(unmarked) for task in entry["tasks"]
    }
    expected_texts = corrected_requirement_texts(root, ledger, original_requirements, all_requirements, index)
    closures, claimed = {}, Counter()
    for row in ledger.get("local_requirement_closures", []):
        component, requirements = row["component"], row["requirements"]
        if (component in closures or component not in integration or not requirements
                or len(set(requirements)) != len(requirements)
                or any(not ident.startswith(component + ":") for ident in requirements)):
            raise ValueError("Local closures need one component and distinct canonical IDs")
        for ident in requirements:
            if (ident in current or ident not in original_requirements
                    or all_requirements.get(ident) != expected_texts[ident]):
                raise ValueError(f"A local closure must retain and check its original requirement: {ident}")
        path = row["receipt"]
        if (Path(path).is_absolute() or ".." in Path(path).parts
                or not path.startswith("docs/prerequisite-implementation/")):
            raise ValueError("Local closure receipts must remain in the implementation evidence directory")
        if hashlib.sha256((root / path).read_bytes()).hexdigest() != row["sha256"]:
            raise ValueError(f"Local closure receipt changed: {path}")
        receipt = read_json(root / path)
        verification = receipt.get("verification", {})
        checks = verification.get("checks", [])
        if (receipt.get("component") != component or receipt.get("status") != "locally-accepted"
                or receipt.get("closed_requirements") != requirements
                or receipt.get("full_component_complete") is not False
                or not receipt.get("remaining_gates")
                or verification.get("status") != "passed" or not checks
                or not {"rust", "browser"} <= {check.get("kind") for check in checks}
                or any(check.get("exit_code") != 0 or not check.get("command") for check in checks)):
            raise ValueError("Local closure needs executed Rust/browser proof and explicit remaining parent gates")
        evidence = receipt.get("requirements", {})
        if set(evidence) != set(requirements) or any(
            evidence[ident].get("status") != "verified-local" or not evidence[ident].get("assertions")
            for ident in requirements
        ):
            raise ValueError("Every locally closed ID needs its own observable assertions")
        inventory = integration[component]
        if (inventory.get("dependency_review") != "reviewed"
                or inventory.get("local_acceptance") != {
                    "status": "accepted", "requirements": requirements, "receipt": path,
                }):
            raise ValueError("Integration readiness must reference the same local closure evidence")
        check_retained_applied_result(root, tasks[f"review-remaining-{component}"], receipt)
        closures[component] = requirements
        claimed.update(requirements)
    check_closure_coverage(original_requirements, current, claimed)
    if any(row.get("local_acceptance") and name not in closures for name, row in integration.items()):
        raise ValueError("Local integration readiness cannot exist without verified requirement closures")
    return closures


def check_reconciliation(root, plan, tasks, index):
    checkpoint = plan.get("assessment_checkpoint")
    if not checkpoint:
        return {}, {}
    archive = f".pi/queue-history/{checkpoint}"
    historical = {}
    for agent in (f"agent-{number:02}" for number in range(1, 11)):
        path = root / f"{archive}/agent-queues/{agent}.json"
        if not path.exists():
            raise ValueError("Current assessment needs its immutable predecessor queues")
        historical.update((task["id"], task) for task in read_json(path) if task.get("result"))
    preserved = plan.get("preserved_review_results", {})
    if set(preserved) != set(historical):
        raise ValueError("Preserve every recorded predecessor result exactly once")
    for ident, prior in historical.items():
        row = preserved[ident]
        report = f"docs/prerequisite-reviews/{prior['component']}.json"
        if (tasks.get(ident) != prior or row.get("agent") != prior["owner"]
                or row.get("checkpoint") != prior["checkpoint"]
                or row.get("archive_queue") != f"{archive}/agent-queues/{prior['owner']}.json"
                or row.get("report") != report or row.get("archive_report") != f"{archive}/{report}"):
            raise ValueError(f"Historical applied task changed: {ident}")
        if (root / report).read_bytes() != (root / f"{archive}/{report}").read_bytes():
            raise ValueError(f"Historical applied report changed: {ident}")
    if plan.get("reconciliation") != "docs/prerequisite-reconciliation.json":
        raise ValueError("Declare the current reconciliation ledger")
    ledger = read_json(root / plan["reconciliation"])
    if ledger.get("assessment_checkpoint") != checkpoint:
        raise ValueError("Reconciliation checkpoint does not match the plan")
    reviews = {task["component"]: task for task in tasks.values() if task["phase"] == "review"}
    rows = ledger.get("components", [])
    if Counter(row["component"] for row in rows) != Counter(reviews.keys()):
        raise ValueError("Reconciliation must cover every canonical component once")
    integration = {row["component"]: row for row in read_json(root / "docs/component-integration.json")["components"]}
    closures = check_local_requirement_closures(root, checkpoint, ledger, integration, index, tasks)
    for row in rows:
        task = reviews[row["component"]]
        if (row.get("requirement_owner") != task["id"] or row.get("agent") != task["owner"]
                or row.get("open_requirement_count") != len(task["requirements"])
                or row.get("integration_status") != integration[row["component"]]["integration_status"]
                or row.get("requirement_closure_claimed") is not bool(closures.get(row["component"]))):
            raise ValueError(f"Reconciliation ownership/closure mismatch: {task['id']}")
    pending = {name for name, row in integration.items() if row["integration_status"] != "merged"}
    grouped = Counter(name for group in ledger.get("workstreams", []) for name in group["components"])
    if set(grouped) != pending or any(count != 1 for count in grouped.values()):
        raise ValueError("Workstreams must partition the nonintegrated entries exactly once")
    for group in ledger["workstreams"]:
        if group["component_count"] != len(group["components"]):
            raise ValueError("Workstream count does not match its entries")
    requirements = {req for task in reviews.values() for req in task["requirements"]}
    for update in ledger.get("requirement_evidence_updates", []):
        if (update.get("closes_requirement") is not False or not update.get("remaining")
                or not update.get("requirement_refs")
                or not set(update["requirement_refs"]) <= requirements):
            raise ValueError("Partial evidence must retain valid references and remaining clauses")
    for receipt in ledger.get("completed_slice_receipts", []):
        if hashlib.sha256((root / receipt["path"]).read_bytes()).hexdigest() != receipt["sha256"]:
            raise ValueError(f"Historical slice receipt changed: {receipt['path']}")
    return preserved, closures


def validate(root=ROOT):
    settings = read_json(root / ".pi/agent-queues.json")
    plan = read_json(root / ".pi/prerequisite-plan.json")
    agents = [f"agent-{number:02}" for number in range(1, 11)]
    if settings["version"] != 2 or settings["agents"] != agents:
        raise ValueError("Use version 2 with the ten recorded agent IDs")
    command = ["python3", "-B", "scripts/check_prerequisite_queue_plan.py", "--check"]
    if settings.get("checks") != [command] or settings.get("prepare") or settings.get("cleanup"):
        raise ValueError("Planning checks must not build, launch services, or clean caches")
    if settings.get("generated"):
        raise ValueError("Planning-only queues must not declare generated output without preparation")
    if plan["mode"] != "planning-only":
        raise ValueError("Implementation needs a separately reviewed runtime-check plan")
    for item in plan["archive"]:
        data = (root / item["path"]).read_bytes()
        if hashlib.sha256(data).hexdigest() != item["sha256"]:
            raise ValueError(f"Historical archive changed: {item['path']}")
        original = subprocess.check_output(
            ["git", "show", f"{item.get('checkpoint', plan['checkpoint'])}:{item['source_path']}"], cwd=root
        )
        if data != original:
            raise ValueError(f"Archive differs from its immutable source: {item['path']}")
    spec = importlib.util.spec_from_file_location("astryx_index", root / "scripts/index_astryx_tasks.py")
    index = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(index)
    entries = index.inventory((root / "COMPONENT_CHECKLIST.md").read_text())
    expected = {task["id"] for entry in entries for task in entry["tasks"]}
    lanes = [(agent, task) for agent in agents
             for task in read_json(root / f".pi/agent-queues/{agent}.json")]
    tasks = {task["id"]: task for _, task in lanes}
    if len(tasks) != len(lanes):
        raise ValueError("Task IDs must be globally unique")
    checkpoint_overrides = validate_activation(root, plan, tasks, read_json)
    selected = plan.get("selected_reviews", sorted(PILOT))
    if len(set(selected)) != len(selected) or not set(selected) <= {entry["id"] for entry in entries}:
        raise ValueError("Selected reviews must name unique canonical components")
    reviews = [task for _, task in lanes if task["phase"] == "review"]
    if Counter(task["component"] for task in reviews) != Counter(entry["id"] for entry in entries):
        raise ValueError("Each checklist component needs exactly one canonical review")
    for phase in ("implementation", "verification"):
        if Counter(task["component"] for _, task in lanes if task["phase"] == phase) != Counter(PILOT):
            raise ValueError("Only the three pilot components may have draft work")
    assigned = Counter(req for _, task in lanes for req in task["requirements"])
    if set(assigned) != expected or any(count != 1 for count in assigned.values()):
        raise ValueError("Each open checklist requirement needs exactly one owner")
    preserved, closures = check_reconciliation(root, plan, tasks, index)
    milestones = plan["coordinator_milestones"]
    if set(tasks) & set(milestones):
        raise ValueError("Task and milestone IDs overlap")
    graph = {key: value["requires"] for key, value in milestones.items()}
    graph.update({key: task["requires"] for key, task in tasks.items()})
    check_graph(graph)
    eligible = []
    for agent, task in lanes:
        component = task["component"]
        checkpoint = (preserved[task["id"]]["checkpoint"] if task["id"] in preserved
                      else checkpoint_overrides.get(task["id"], plan.get("assessment_checkpoint", plan["checkpoint"])))
        if task["owner"] != agent or task["checkpoint"] != checkpoint:
            raise ValueError(f"Task owner or checkpoint mismatch: {task['id']}")
        if not task.get("paths") or any(overlaps(path, shared) for path in task["paths"] for shared in SHARED):
            raise ValueError(f"Shared or unbounded worker scope: {task['id']}")
        if any(Path(path).is_absolute() or ".." in Path(path).parts for path in task["paths"]):
            raise ValueError(f"Invalid worker path: {task['id']}")
        review_path = f"docs/prerequisite-reviews/{component}.json"
        if task["phase"] == "review":
            if not task["requirements"] and not task.get("hold"):
                raise ValueError("A locally closed review must retain its parent/dispatch hold")
            if task["paths"] != [review_path]:
                raise ValueError(f"Review must write only its report: {task['id']}")
            path = root / review_path
            if task.get("result", {}).get("state") == "applied" and not path.exists():
                raise ValueError(f"Applied review needs its report: {task['id']}")
            if path.exists():
                report = read_json(path)
                assignment = applied_report_assignment(root, task, closures.get(component, []))
                check_report(report, assignment, task["checkpoint"])
                if component in PILOT:
                    recorded = read_json(root / "docs/saved-work-after-wiring-review.json")
                    prior = next(row for row in recorded["entries"] if row["component"] == component)
                    for kind, suites in prior["declared_suites"].items():
                        if not set(suites) <= set(report["checks"][kind]):
                            raise ValueError(f"Report omitted a retained {kind} suite: {component}")
        elif task["phase"] in {"implementation", "verification"}:
            if task["requirements"] or not task.get("hold"):
                raise ValueError("Draft work must stay held and reference its canonical review owner")
            owner = tasks[task["requirement_owner"]]
            if task["requirement_refs"] != owner["requirements"]:
                raise ValueError(f"Draft work changed requirement references: {task['id']}")
            focus = task.get("focus_requirement_refs", task["requirement_refs"])
            if not focus or not set(focus) <= set(task["requirement_refs"]):
                raise ValueError(f"Draft focus is outside its canonical references: {task['id']}")
        else:
            raise ValueError(f"Unknown task phase: {task['phase']}")
        if not task.get("hold"):
            if task["phase"] != "review" or component not in selected or task["requires"]:
                raise ValueError(f"Task is not authorized for this planning pass: {task['id']}")
            if not task.get("result"):
                eligible.append(task["id"])
    allowed = set()
    for declaration in plan.get("intentional_overlaps", []):
        pair = frozenset(declaration.get("tasks", []))
        if len(pair) != 2 or not pair <= set(tasks) or not declaration.get("reason"):
            raise ValueError("Intentional overlap needs two existing tasks and a reason")
        for path in declaration.get("paths", []):
            if any(path not in tasks[ident]["paths"] for ident in pair):
                raise ValueError("Intentional overlap must list the exact shared scope in both tasks")
            allowed.add((pair, path))
    used = set()
    for position, (agent, task) in enumerate(lanes):
        for other_agent, other in lanes[position + 1:]:
            if agent == other_agent:
                continue
            for left in task["paths"]:
                for right in other["paths"]:
                    if not overlaps(left, right):
                        continue
                    key = (frozenset((task["id"], other["id"])), left)
                    if left != right or key not in allowed:
                        raise ValueError(f"Unresolved scope conflict: {task['id']} and {other['id']}")
                    used.add(key)
    if used != allowed:
        raise ValueError("Intentional overlap declarations must match actual cross-agent conflicts")
    return {"tasks": len(tasks), "requirements": len(expected), "eligible": len(eligible),
            "held": sum(bool(task.get("hold")) for _, task in lanes),
            "recorded_results": sum(bool(task.get("result")) for _, task in lanes),
            "eligible_ids": eligible}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Validate only; never rewrite plans")
    parser.parse_args()
    result = validate()
    # Runner checks may see a staged report from one task or several tasks.
    changed = subprocess.check_output(["git", "diff", "--cached", "--name-only"], cwd=ROOT, text=True).splitlines()
    for path in changed:
        if path.startswith(("src/", "tests/", "examples/", "assets/")):
            raise ValueError(f"Planning-only checks reject implementation changes: {path}")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
