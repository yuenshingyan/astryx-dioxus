"""Read Astryx checklist entries for the closure plan generator."""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PIN = "476a3153417dbf75c565f7df05b0784e94ddd59e"
AGENTS = [f"agent-{i:02}" for i in range(1, 11)]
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
