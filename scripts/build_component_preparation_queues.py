#!/usr/bin/env python3
"""Queue saved-work extraction into separate branches; integrate only reports."""

import argparse
import json
import subprocess
from pathlib import Path


PLAN = Path(".pi/agent-queues.json")
LEDGER = Path("docs/component-integration.json")
AGENTS = [f"agent-{number:02}" for number in range(1, 11)]
REPORT_DIR = "docs/integration-preparation/"


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def instructions(component, settings, entry):
    source, base = settings["source"], settings["base"]
    return f"""Prepare saved {component} changes for a component-only PR. Do not implement missing behavior.
Read AGENTS.md, docs/component-integration.md, docs/component-integration.json, and scripts/verify_component_preparation.py.
The immutable saved-wave tip is {source}; its original baseline is {settings['baseline']}.
The immutable preparation base from fetched main is {base}. Never use the queue branch as the component base.
Read this component's recorded source plans using git show at the saved-wave tip. Preserve failed assignments and holds. An old applied result is not component completion.
Review the final saved diff for the component, its port notes, imports/exports, CSS, fixtures, and showcase mounts. Scope candidates in the ledger overlap; they are not proof of ownership.
If a prerequisite is missing, report blocked with exact dependencies. Do not port prerequisites, change APIs, weaken assertions, or redo implementation. Shared APIs may need another component first.
If the saved changes are already on the pinned main base, report no-change and explain the comparison.
Record your assigned queue worktree's starting HEAD as QUEUE_TIP before switching branches. Within this SAME assigned worktree, create branch prep/component-{component} based exactly on {base} with git switch -c. Do not create another worktree. Do not remove or overwrite an existing branch. If it exists, inspect and reuse only matching saved work that is not checked out elsewhere; otherwise report blocked.
Extract ONLY this component's saved changes on that component branch in your assigned worktree. Do not merge or cherry-pick queue integration commits. Do not restore a whole shared file that includes another component's changes. Explain each shared-file hunk in the report. Allowed candidate files: {json.dumps(entry['candidate_paths'] + entry['shared_candidate_paths'])}.
Keep assets/astryx.css, .pi plans, the checklist, and integration ledger OUT of the component branch. The coordinator handles generated CSS and publication metadata. Commit the actual component extraction locally using a Conventional Commit.
Do not run Cargo, dx, Chrome, or concurrent builds. Only run bounded non-building checks such as git diff --check, node --check, and JSON parsing. Declare focused Rust/browser suite names; explicitly mark runtime checks not-run. The coordinator runs those checks with bounded build resources before publishing.
After committing the component extraction, record its full SHA and switch your SAME worktree back to detached QUEUE_TIP. The component commit stays reachable through its unique branch. Only then write {REPORT_DIR}{component}.json. This report, not the component code, is the queue contribution. Never leave the component branch checked out at submission. Use exactly the fields in the validator: component, status, source, base, branch, commit, worktree, files, rust, browser, dependencies, blockers, checks, notes, shared_changes.
status is prepared, blocked, or no-change. A prepared report has the exact branch/tip and changed files; worktree must be null because the coordinator materializes a worktree later. Dependencies and blockers must be empty. For blocked/no-change use null branch/commit/worktree and empty files/shared_changes. Dependencies and blockers are nonempty strings in arrays. checks entries have command argument array, status passed/failed/not-run, and a nonempty detail. shared_changes maps each changed shared path to its extraction rationale.
Use source {source} and base {base}. State that preparation is NOT runtime verification or migration completion. Keep missing manual/raster/approval gates in notes. Do not fabricate evidence.
Run python3 -B scripts/verify_component_preparation.py --report {REPORT_DIR}{component}.json. Commit only the report in this queue worktree. A blocked report is still a useful committed result; do not turn an unresolved dependency into an empty implementation.
Never push, open/merge PRs, change anyone else's branch/worktree, edit queue files, spawn workers, or start services. Use only your assigned worktree and task-specific component branch, then return to detached QUEUE_TIP. Report the retained component branch and checks in your final answer."""


def generate(ledger, settings, previous, subjects):
    queues = {agent: [] for agent in AGENTS}
    entries = ledger["components"]
    order = {
        entry["component"]: next((index for index, subject in enumerate(subjects)
            if entry["component"] + "-closure-" in subject), len(subjects))
        for entry in entries
    }
    for entry in sorted(entries, key=lambda item: (order[item["component"]], item["component"])):
        if entry["integration_status"] == "merged":
            continue
        component = entry["component"]
        owner = entry["assignments"][0]["source_plan"].rsplit("/", 1)[1].removesuffix(".json")
        task = {
            "id": f"prepare-{component}", "component": component,
            "kind": "component-integration-preparation",
            "requirements": [f"{component}:integration"],
            "instructions": instructions(component, settings, entry),
            "paths": [f"{REPORT_DIR}{component}.json", *entry["candidate_paths"], *entry["shared_candidate_paths"]],
        }
        if not any(item["saved_state"] == "applied" for item in entry["assignments"]):
            task["hold"] = "No saved applied assignment. Preserve source failures/manual/API holds; this extraction pass must not repeat implementation."
        old = previous.get(task["id"], {})
        for key in ("result", "recovery"):
            if key in old:
                task[key] = old[key]
        queues[owner].append(task)
    entry = {"candidate_paths": settings["toolingPaths"], "shared_candidate_paths": []}
    task = {
        "id": "prepare-IntegrationTooling", "component": "IntegrationTooling",
        "kind": "component-integration-preparation", "requirements": ["IntegrationTooling:integration"],
        "instructions": instructions("IntegrationTooling", settings, entry) + "\nAudit only saved verification/recovery tooling. Do not replace this preparation workflow with old closure plans. Leave README aggregation, obsolete queue JSON, and generated CSS for the coordinator.",
        "paths": [f"{REPORT_DIR}IntegrationTooling.json", *settings["toolingPaths"]],
    }
    for key in ("result", "recovery"):
        if key in previous.get(task["id"], {}):
            task[key] = previous[task["id"]][key]
    queues["agent-10"].append(task)
    return queues


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    ledger = json.loads(LEDGER.read_text())
    previous_plan = json.loads(PLAN.read_text())
    settings = previous_plan.get("componentPreparation") or {
        "source": ledger["saved_wave"], "baseline": ledger["baseline"],
        "base": git("rev-parse", "origin/main"),
        "toolingPaths": [path for path in ledger["unassigned_paths"] if path.startswith("scripts/")],
    }
    previous = {}
    for agent in AGENTS:
        path = Path(f".pi/agent-queues/{agent}.json")
        if path.exists():
            previous.update({task["id"]: task for task in json.loads(path.read_text())})
    subjects = git("log", "--reverse", "--first-parent", "--format=%s",
                   f'{settings["baseline"]}..{settings["source"]}').splitlines()
    queues = generate(ledger, settings, previous, subjects)
    plan = {"version": 2, "checkConcurrency": 2, "integrationBatchSize": 2,
            "checks": [["python3", "-B", "scripts/verify_component_preparation.py"]],
            "agents": AGENTS, "componentPreparation": settings}
    outputs = {PLAN: plan, **{Path(f".pi/agent-queues/{agent}.json"): tasks for agent, tasks in queues.items()}}
    for path, value in outputs.items():
        text = json.dumps(value, indent=2) + "\n"
        if args.check:
            if not path.exists() or path.read_text() != text:
                raise SystemExit(f"Preparation queue is out of date: {path}")
        else:
            path.write_text(text)
    tasks = [task for queue in queues.values() for task in queue]
    eligible = sum(not task.get("hold") and not task.get("result") for task in tasks)
    print(f"Preparation assignments: {len(tasks)}; eligible: {eligible}; held: {sum('hold' in task for task in tasks)}. Component code stays on separate branches.")


if __name__ == "__main__":
    main()
