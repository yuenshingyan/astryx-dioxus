#!/usr/bin/env python3
"""Validate staged queue reports, not component runtime or migration completion."""

import argparse
import json
import re
import subprocess
from pathlib import Path


REPORT_DIR = "docs/integration-preparation/"
FIELDS = {
    "component", "status", "source", "base", "branch", "commit", "worktree",
    "files", "rust", "browser", "dependencies", "blockers", "checks", "notes",
    "shared_changes",
}
STATUSES = {"prepared", "blocked", "no-change"}
SHA = re.compile(r"[a-f0-9]{40}")
SUITE = re.compile(r"[a-zA-Z0-9_-]+")


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def strings(value):
    return isinstance(value, list) and all(isinstance(item, str) and item.strip() for item in value)


def validate_report(report, entry, settings, inspect_git=git):
    if not isinstance(report, dict) or set(report) != FIELDS:
        raise ValueError(f"Report must have exactly these fields: {', '.join(sorted(FIELDS))}")
    component = entry["component"]
    if report["component"] != component or report["status"] not in STATUSES:
        raise ValueError("Report component or preparation status is invalid")
    if report["source"] != settings["source"] or report["base"] != settings["base"]:
        raise ValueError("Report must use the committed immutable source and preparation base")
    for field in ("files", "rust", "browser", "dependencies", "blockers", "notes"):
        if not strings(report[field]) or len(report[field]) != len(set(report[field])):
            raise ValueError(f"{field} must contain unique nonempty strings")
    if not isinstance(report["shared_changes"], dict) or any(
        not isinstance(reason, str) or not reason.strip()
        for reason in report["shared_changes"].values()
    ):
        raise ValueError("Explain every shared-file extraction in shared_changes")
    if not isinstance(report["checks"], list):
        raise ValueError("checks must be an array")
    for check in report["checks"]:
        if not isinstance(check, dict) or set(check) != {"command", "status", "detail"}:
            raise ValueError("Each check needs command, status, and detail")
        if not strings(check["command"]) or not check["command"]:
            raise ValueError("Each check needs a nonempty command argument array")
        if check["status"] not in {"passed", "failed", "not-run"} or not isinstance(check["detail"], str) or not check["detail"].strip():
            raise ValueError("Each check needs an explicit result and explanation")
    if report["status"] != "prepared":
        if any(report[field] is not None for field in ("branch", "commit", "worktree")) or report["files"] or report["shared_changes"]:
            raise ValueError("Blocked/no-change reports must not claim a prepared branch or files")
        if not report["blockers"] and not report["notes"]:
            raise ValueError("Explain why no component branch was prepared")
        return
    if report["dependencies"] or report["blockers"]:
        raise ValueError("Unresolved dependencies or blockers require blocked status")
    if report["branch"] != f"prep/component-{component}":
        raise ValueError("Use the task-specific prep/component-<Component> branch")
    if not isinstance(report["commit"], str) or not SHA.fullmatch(report["commit"]):
        raise ValueError("Prepared commit must be a full SHA")
    if report["worktree"] is not None:
        raise ValueError("Preparation retains a branch, not a separate component worktree; use null worktree")
    if inspect_git("rev-parse", "refs/heads/" + report["branch"]) != report["commit"]:
        raise ValueError("Prepared branch no longer points to the reported commit")
    if inspect_git("merge-base", report["base"], report["commit"]) != report["base"]:
        raise ValueError("Prepared commit must descend from the pinned main base")
    parents = inspect_git("rev-list", "--parents", f'{report["base"]}..{report["commit"]}').splitlines()
    if any(len(line.split()) != 2 for line in parents):
        raise ValueError("Prepared branch must not merge the queue or saved-wave history")
    actual = inspect_git("diff", "--name-only", "--no-renames", report["base"], report["commit"]).splitlines()
    if not actual or sorted(report["files"]) != sorted(actual):
        raise ValueError("Report the exact nonempty component branch changed-file list")
    allowed = set(entry["candidate_paths"] + entry["shared_candidate_paths"])
    if not set(actual) <= allowed or any(path.startswith(".pi/") or path == "assets/astryx.css" for path in actual):
        raise ValueError("Prepared branch includes undeclared or coordinator-owned paths")
    shared = set(actual) & set(entry["shared_candidate_paths"])
    if set(report["shared_changes"]) != shared:
        raise ValueError("Explain exactly the shared paths changed by this component")
    inspect_git("diff", "--check", report["base"], report["commit"])
    for field, suffix in (("rust", ".rs"), ("browser", ".browser.mjs")):
        for name in report[field]:
            if not SUITE.fullmatch(name):
                raise ValueError("Suite names must omit filename extensions")
            inspect_git("cat-file", "-e", f'{report["commit"]}:tests/{name}{suffix}')
    if not report["checks"]:
        raise ValueError("Prepared reports must state checks run and runtime checks deferred")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", help="Validate one working-tree report instead of staged reports")
    args = parser.parse_args()
    settings = json.loads(Path(".pi/agent-queues.json").read_text())["componentPreparation"]
    ledger = json.loads(Path("docs/component-integration.json").read_text())
    entries = {entry["component"]: entry for entry in ledger["components"]}
    entries["IntegrationTooling"] = {
        "component": "IntegrationTooling", "candidate_paths": settings["toolingPaths"],
        "shared_candidate_paths": [],
    }
    paths = [args.report] if args.report else git("diff", "--cached", "--name-only").splitlines()
    if not args.report and any(not path.startswith(REPORT_DIR) for path in paths):
        raise ValueError("Queue contributions must contain preparation reports only, never component code")
    for path in paths:
        if not path.startswith(REPORT_DIR) or not path.endswith(".json"):
            raise ValueError(f"Unexpected preparation report path: {path}")
        report = json.loads(Path(path).read_text())
        component = report.get("component")
        if component not in entries or path != f"{REPORT_DIR}{component}.json":
            raise ValueError(f"Unknown component or report filename: {path}")
        validate_report(report, entries[component], settings)
        print(f'{component}: {report["status"]}; preparation only, not runtime verification')
    print(f"Validated {len(paths)} preparation report(s). Coordinator must run component checks and CI before publishing.")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, TypeError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
