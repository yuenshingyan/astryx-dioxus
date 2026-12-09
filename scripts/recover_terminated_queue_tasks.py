#!/usr/bin/env python3
"""Restore termination-only queue outcomes without discarding saved patches."""

import argparse
import json
import subprocess
from collections import Counter
from pathlib import Path

from build_astryx_queues import QUEUE_DIR, render


def termination_only(reason):
    if reason.strip() == "worker exited with code 143":
        return True
    if "failed (exit 143)" not in reason:
        return False
    # A terminated repair must not erase an earlier assertion or compile failure.
    return not any(marker in reason for marker in (
        "test result: FAILED", "AssertionError", "error[E", "failed (exit 1)",
        "failed (exit 101)", "Check still fails after", "panicked at",
    ))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--apply", action="store_true", help="Write the reviewed termination-only changes.")
    args = parser.parse_args()
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    counts = Counter()
    for path in sorted(QUEUE_DIR.glob("agent-*.json")):
        tasks = json.loads(path.read_text())
        changed = False
        for task in tasks:
            result = task.get("result", {})
            reason = result.get("reason", "")
            if result.get("state") != "failed" or not termination_only(reason):
                continue
            saved = result.get("worktree")
            task["recovery"] = {"source": source, "previous_result": result}
            del task["result"]
            if saved:
                task["hold"] = f"Review and recover saved work before retrying: {saved}. Check Git worktree registrations if the path is missing."
                counts["saved-work-held"] += 1
            else:
                counts["eligible-again"] += 1
            changed = True
        if changed and args.apply:
            path.write_text(render(tasks))
    print(dict(counts))


if __name__ == "__main__":
    main()
