#!/usr/bin/env python3
"""Index all open Astryx checklist entries by stable sub-agent ID."""

import argparse
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PLAN = ROOT / ".pi/astryx-batches.json"
PIN = "476a3153417dbf75c565f7df05b0784e94ddd59e"
AGENTS = [f"agent-{i:02}" for i in range(1, 11)]
PRIORITY = (
    "Markdown", "RichTextView", "Toast", "TreeList", "Toolbar", "CollapsibleGroup",
    "Outline", "CodeBlock", "ScrollableArea", "Carousel", "Calendar", "Pagination",
    "NumberInput", "TextArea", "Slider", "Switch", "Popover", "FileInput", "BreadcrumbItem",
)
PARENT = re.compile(r"^- \[([ x])\] \*\*\[([^\]]+)\]\(https://astryx\.atmeta\.com/components/([A-Za-z0-9]+)\)(.*)$")
DETAIL = re.compile(r"^\s+- \[([ x])\] (.+)$")


def inventory(text):
    entries = {}
    section = ""
    kind = "component"
    entry = None
    ordinal = 0
    for line in text.splitlines():
        if line.startswith("## "):
            section = line[3:]
            if section == "Supporting Hooks and Utilities":
                kind = "support"
            entry = None
        elif line.startswith(("- [ ] ", "- [x] ")):
            match = PARENT.fullmatch(line)
            if not match:
                raise ValueError(f"Invalid checklist parent: {line}")
            state, title, ident, trailing = match.groups()
            if ident in entries:
                raise ValueError(f"Duplicate checklist ID: {ident}")
            entry = dict(id=ident, title=title, kind=kind, section=section, open=state == " ", tasks=[])
            if "confirm inclusion before porting" in trailing:
                entry["hold"] = "Upstream deprecated. Confirm inclusion before porting."
            entries[ident] = entry
            ordinal = 0
        elif match := DETAIL.fullmatch(line):
            if entry is None:
                raise ValueError(f"Checklist task has no parent: {line}")
            ordinal += 1
            if match[1] == " ":
                entry["tasks"].append(dict(id=f'{entry["id"]}:{ordinal:02}', text=match[2]))
    return [entry for entry in entries.values() if entry["open"] or entry["tasks"]]


def build(entries, previous):
    queues = {agent: [] for agent in AGENTS}
    owners = {entry["id"]: agent for agent, queue in previous.items() for entry in queue}
    by_id = {entry["id"]: entry for entry in entries}
    ordered = [by_id[name] for name in PRIORITY if name in by_id]
    ordered += [entry for entry in entries if entry["id"] not in PRIORITY]
    loads = dict.fromkeys(AGENTS, 0)
    for entry in ordered:
        ident = entry["id"]
        if ident in owners:
            loads[owners[ident]] += 1 + len(entry["tasks"])
    for index, entry in enumerate(ordered):
        ident = entry["id"]
        owner = owners.get(ident)
        if owner is None:
            owner = AGENTS[index] if index < len(AGENTS) and not previous else min(AGENTS, key=loads.get)
            loads[owner] += 1 + len(entry["tasks"])
        queues[owner].append(entry)
    return dict(version=1, upstream=PIN, source="COMPONENT_CHECKLIST.md", agents=queues)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail if the committed index is stale.")
    args = parser.parse_args()
    current = PLAN.read_text() if PLAN.exists() else ""
    previous = json.loads(current) if current else {}
    previous = previous.get("agents", {}) if isinstance(previous, dict) else {}
    entries = inventory((ROOT / "COMPONENT_CHECKLIST.md").read_text())
    plan = json.dumps(build(entries, previous), ensure_ascii=False, indent=2) + "\n"
    if args.check and plan != current:
        parser.exit(1, "Task index is stale. Run python3 scripts/index_astryx_tasks.py.\n")
    if not args.check:
        PLAN.write_text(plan)
    print(f"Indexed {len(entries)} entries and {sum(len(entry['tasks']) for entry in entries)} open requirements for {len(AGENTS)} agents.")


if __name__ == "__main__":
    main()
