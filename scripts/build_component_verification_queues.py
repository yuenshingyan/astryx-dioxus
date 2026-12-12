#!/usr/bin/env python3
"""Generate report-only review queues from the immutable preparation checkpoint."""

import argparse
from copy import deepcopy
import json
from pathlib import Path
import re
import subprocess


PLAN = Path(".pi/agent-queues.json")
SOURCE_COMMIT = "36f71ad42bf0454541eb674dd02bf6c0f2f51b98"
AGENTS = [f"agent-{number:02}" for number in range(1, 11)]
REPORT_DIR = "docs/integration-verification/"
PRIORITY = ("AvatarStatusDot", "Center", "TabMenu")
RUNTIME = ["python3", "-B", "scripts/verify_component_runtime.py"]


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def source_json(path):
    return json.loads(git("show", f"{SOURCE_COMMIT}:{path}"))


def instructions(component, report, settings, reasons):
    """Describe a review, never an implementation or worker-owned runtime run."""
    prepared_commit = report.get("commit") if report else None
    rust = report.get("rust", []) if report else []
    browser = report.get("browser", []) if report else []
    return f"""REVIEW {component} independently; this is not preparation or implementation.
Read AGENTS.md, docs/component-verification-queues.md, scripts/verify_component_runtime.py, docs/component-integration.json, and docs/integration-preparation/{component}.json (if present).
Immutable preparation plans, results, ledger and reports are preserved at {SOURCE_COMMIT}; use git show to inspect them. Also review the original saved-wave assignments referenced by that ledger. Old applied preparation results are NOT verification or completion.
Pinned runtime main base: {settings['mainBase']}. Prepared commit: {prepared_commit}. Review the exact reported prep branch/tip and its diff against its preparation base, then its compatibility with this pinned main base. Inspect actual imports/exports, CSS, fixtures, showcase mounts, shared-file hunks and prerequisites on the pinned base. Candidate scopes overlap and are not ownership proof. Do not import prerequisite changes from another branch or assume lane order supplies them.
Read preparation dependencies, blockers, notes, shared_changes and recorded checks. In scope_review write a nonempty array of substantive strings explaining actual ownership/dependency findings and retaining every applicable manual, visual/raster, accessibility, API-approval and parent-review gate. An automated suite does not close those gates.
Write ONLY {REPORT_DIR}{component}.json. Use EXACTLY these fields: component, status, prepared_commit, main_base, rust, browser, scope_review, blockers, receipt.
component is {json.dumps(component)}; prepared_commit is {json.dumps(prepared_commit)}; main_base is {json.dumps(settings['mainBase'])}. rust MUST equal {json.dumps(rust)} and browser MUST equal {json.dumps(browser)}, including order. Do not drop, substitute or weaken a suite. status is request or blocked. Use request only when scope/prerequisite review permits the configured runtime gate. blockers must be empty for request and a nonempty string array for blocked. receipt is null initially and for review-time blockers. scope_review must never be empty. Do not add invented runtime evidence.
Retained source hold/dependency/blocker reasons (do not erase or paraphrase them): {json.dumps(reasons)}. A held task must stay held; it is not eligible for runtime requests or implementation. If explicitly asked to document that hold later, use blocked and preserve its exact reasons.
Stay on your assigned queue checkout. Do NOT switch to, edit, rebase or repair component branches, code, tests, assertions or suites. Do not run Cargo, dx, Chrome, builds or the runtime gate yourself. Do not create worktrees, start services, spawn workers, push, open PRs or merge. Commit only your JSON review request; the queue's configured check owns runtime execution and cleanup.
If the configured runtime check fails, the ONLY permitted follow-up is to classify this report as blocked, copy the runtime receipt ID printed by the gate into receipt, and record the actual diagnostic in blockers. Keep component, prepared_commit, main_base, rust, browser and scope_review intact. No code repair, rerun, suite omission or assertion weakening. Missing receipts are blockers, not permission to fabricate one.
The gate owns two isolated APFS/reflink-cloned target-cache slots seeded from {settings['targetSeed']}; full target copies and unsupported clone filesystems are rejected. It owns isolated browsers, explicit {settings['timeoutSeconds']}-second deadlines, external receipts and verified/{component}-<receipt-prefix> refs. Never edit its receipts, caches or verified refs.
An applied request means focused runtime verification on the pinned base only. An applied blocked report means BLOCKED, not verified. Neither is component completion, full CI, manual/visual approval or publication. Full CI on the exact PR head and serial GitHub merges remain coordinator-owned. Avatar's known runtime failure on unchanged main receives the ordinary gate outcome, never special autorepair."""


def generate(reports, held_components, owners, previous, settings):
    """Return ten lanes; owners' insertion order preserves preparation ordering.

    reports maps component to its preparation report. held_components maps the
    additional no-saved-work components to exact reason arrays. owners maps each
    component to its original lane. previous is keyed by verification task ID.
    """
    if set(reports) & set(held_components):
        raise ValueError("Preparation reports and additional held entries overlap")
    if set(owners) != set(reports) | set(held_components):
        raise ValueError("Every component must have exactly one original owner")
    if any(owner not in AGENTS for owner in owners.values()):
        raise ValueError("Unknown original owner")
    if not re.fullmatch(r"[0-9a-f]{40}", settings["mainBase"]):
        raise ValueError("componentVerification.mainBase must be an immutable full SHA")
    if not Path(settings["targetSeed"]).is_absolute():
        raise ValueError("componentVerification.targetSeed must be absolute")
    if settings["timeoutSeconds"] != 360:
        raise ValueError("componentVerification.timeoutSeconds must be 360")
    queues = {agent: [] for agent in AGENTS}
    for component, owner in owners.items():
        if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*", component):
            raise ValueError(f"Unsafe component name: {component}")
        report = reports.get(component)
        reasons = list(held_components.get(component, []))
        if report:
            if report["component"] != component:
                raise ValueError(f"Report component mismatch: {component}")
            if report["status"] == "blocked":
                reasons.extend(report["dependencies"])
                reasons.extend(report["blockers"])
                if not reasons:
                    raise ValueError(f"Blocked preparation has no reason: {component}")
            elif report["status"] != "prepared":
                raise ValueError(f"Unexpected preparation status for {component}")
        if component in held_components and not reasons:
            raise ValueError(f"Held entry has no reason: {component}")
        task = {
            "id": f"verify-{component}",
            "component": component,
            "kind": "component-integration-verification",
            "requirements": [f"{component}:integration"],
            "instructions": instructions(component, report, settings, reasons),
            "paths": [f"{REPORT_DIR}{component}.json"],
        }
        if reasons:
            task["hold"] = "\n".join(reasons)
        old = previous.get(task["id"], {})
        for key in ("result", "recovery"):
            if key in old:
                task[key] = deepcopy(old[key])
        queues[owner].append(task)
    for tasks in queues.values():
        # Python's stable sort retains every other preparation position.
        tasks.sort(key=lambda task: PRIORITY.index(task["component"])
                   if task["component"] in PRIORITY else len(PRIORITY))
    return queues


def load_source():
    """Read pinned inputs, never the now-replaced active verification plans."""
    owners, held = {}, {}
    ledger = source_json("docs/component-integration.json")
    entries = {entry["component"]: entry for entry in ledger["components"]}
    for agent in AGENTS:
        for task in source_json(f".pi/agent-queues/{agent}.json"):
            component = task["component"]
            if component in owners:
                raise ValueError(f"Duplicate preparation owner: {component}")
            owners[component] = agent
            if task.get("hold"):
                reasons = [task["hold"]]
                for assignment in entries[component]["assignments"]:
                    if assignment.get("hold"):
                        reasons.append(assignment["hold"])
                    recovery = assignment.get("recovery", {})
                    failure = recovery.get("previous_result", {}).get("reason")
                    if failure:
                        reasons.append(failure)
                held[component] = reasons
    reports = {}
    paths = git("ls-tree", "-r", "--name-only", SOURCE_COMMIT,
                "docs/integration-preparation/").splitlines()
    for path in paths:
        if not path.endswith(".json"):
            continue
        report = source_json(path)
        component = report["component"]
        if component in reports:
            raise ValueError(f"Duplicate preparation report: {component}")
        reports[component] = report
    counts = (len(owners), len(reports), len(held),
              sum(report["status"] == "prepared" for report in reports.values()),
              sum(report["status"] == "blocked" for report in reports.values()))
    if counts != (255, 237, 18, 181, 56):
        raise ValueError(f"Immutable preparation inventory mismatch: {counts}")
    # IntegrationTooling is already in the source plans and 237 reports.
    return reports, held, owners


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true",
                        help="compare generated plans without changing files")
    args = parser.parse_args()
    old_plan = json.loads(PLAN.read_text())
    preparation = old_plan.get("componentPreparation")
    if not preparation:
        raise ValueError("Retain componentPreparation settings for the prep validator")
    settings = old_plan.get("componentVerification") or {
        "mainBase": git("rev-parse", "origin/main^{commit}"),
        "targetSeed": str(Path(git("rev-parse", "--show-toplevel")).resolve() / "target"),
        "timeoutSeconds": 360,
    }
    previous = {}
    for agent in AGENTS:
        path = Path(f".pi/agent-queues/{agent}.json")
        for task in json.loads(path.read_text()) if path.exists() else []:
            if task["id"].startswith("verify-"):
                if task["id"] in previous:
                    raise ValueError(f"Duplicate verification ID: {task['id']}")
                previous[task["id"]] = task
    reports, held, owners = load_source()
    queues = generate(reports, held, owners, previous, settings)
    plan = {
        "version": 2,
        "checkConcurrency": 2,
        "integrationBatchSize": 1,
        "checks": [RUNTIME],
        "cleanup": [[*RUNTIME, "--cleanup"]],
        "agents": AGENTS,
        "componentPreparation": preparation,
        "componentVerification": settings,
    }
    outputs = {PLAN: plan, **{
        Path(f".pi/agent-queues/{agent}.json"): tasks for agent, tasks in queues.items()
    }}
    for path, value in outputs.items():
        text = json.dumps(value, indent=2) + "\n"
        if args.check:
            if not path.exists() or path.read_text() != text:
                raise SystemExit(f"Verification queue is out of date: {path}")
        else:
            path.write_text(text)
    tasks = [task for lane in queues.values() for task in lane]
    eligible = sum("hold" not in task for task in tasks)
    pending = sum("hold" not in task and not task.get("result") for task in tasks)
    print(f"Verification assignments: {len(tasks)}; eligible: {eligible}; "
          f"held: {len(tasks) - eligible}; pending: {pending}. "
          "Applied blocked reports remain blocked; no component completion implied.")


if __name__ == "__main__":
    main()
