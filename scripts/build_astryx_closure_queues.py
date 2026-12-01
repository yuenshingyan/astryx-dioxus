#!/usr/bin/env python3
"""Assign unfinished Astryx requirements and parent reviews to the closure queues."""

import argparse
import json
import re
import subprocess

from build_astryx_queues import HOLDS, NOTES, QUEUE_DIR, SETTINGS, SETTINGS_CONTENT, render, scope, snake
from index_astryx_tasks import AGENTS, PIN, ROOT, inventory

HISTORY = ROOT / ".pi/astryx-agent-results.json"
PURPOSE = "component-closure"
MAX_REQUIREMENTS = 4
MANUAL = re.compile(r"manual.{0,36}(?:screen.reader|assistive|speech)|spoken (?:output|announcement)|screen.reader speech", re.I)
PRIORITY = ("Center", "TableHeader", "AvatarGroup", "GridSpan", "MetadataListItem", "InputGroupText", "ChatSystemMessage", "Section", "createDragToSnapPoints")

VERIFICATION_ONLY = {"Center:raster", "GridSpan:04", "GridSpan:05"}

PARENT_GATES = {
    "Center": [
        ("Center:raster", "Compare the three Center showcase templates with the pinned upstream rendered templates. Preserve the existing layout and native-event evidence. Record the reference, viewport, and raster results.", None),
        ("Center:speech", "Manually confirm screen-reader reading order and keyboard reachability of Center's native children.", "Requires a manual screen-reader check. Chrome accessibility-tree output is not spoken evidence."),
    ],
}

BLOCKED_REQUIREMENTS = {
    "Calendar:05": "The single Calendar API cannot express a non-Sunday week start without a compatible API decision.",
    "Carousel:04": "Verify the separately owned useSnapPaging implementation and approve a compatible attachment API first.",
    "Carousel:11": "Requires the Carousel hook attachment in Carousel:04.",
    "useDragToSnapPoints": "Requires the separately owned createDragToSnapPoints factory. Verify its module and callback contract before attaching this hook.",
}

RECOVERY = {
    "useTranslator": "Review saved tip 5f515bbc and register UseTranslatorExamples in the showcase before writing replacement code.",
    "useInputContainer": "Review saved tip 30d7a3c6 and register UseInputContainerExamples before writing replacement code.",
    "useClickableContainer": "Review saved tip 5db48c01 and register the showcase before diagnosing browser behavior.",
    "useResizable": "Review saved tip 629b42e3 and register the showcase. Preserve the geometry assertions.",
    "useMergedRefs": "Review saved tip 131be302. Register its showcase and use the correct preview URL.",
    "useHotkeys": "Review saved tip 36bb9961 and mount its showcase before rerunning the browser suite.",
    "useTruncation": "Review saved tip e4f10771. Wire the fixture into the Text showcase and diagnose the affected original assertion against the baseline.",
    "useTablePagination": "Review saved tip c105df66. Do not add fields to an existing public struct without approval. Use a compatible Table-owned API.",
}


def archive_previous(plan):
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    results = {agent: [{"id": task["id"], "result": task["result"]} for task in tasks if "result" in task]
               for agent, tasks in plan.items()}
    return {"source": source, "results": results}


def task_scope(entry, tracked, styles, lib, requirements):
    ident = entry["id"]
    stem = snake(ident)
    paths = set(scope(entry, tracked, styles))
    paths.update((f"tests/{stem}_closure.rs", f"tests/{stem}_closure.browser.mjs"))
    if any(re.search(r"raster|paint|visual|appearance|template|showcase", item["text"], re.I)
           for item in requirements):
        paths.add(f"tests/fixtures/{stem.replace('_', '-')}-closure/")
    if entry["kind"] == "support":
        if re.search(rf"\b{stem}\b", lib):
            paths.discard("src/lib.rs")
        # Reserve new modules explicitly. Do not reserve every hook for one hook.
        if "src/hooks/" in paths:
            paths.remove("src/hooks/")
            paths.update((f"src/hooks/{stem}.rs", f"src/hooks/{stem}.js", f"src/hooks/{stem}/"))
            if not any(path in tracked for path in (f"src/hooks/{stem}.rs", f"src/hooks/{stem}/mod.rs")):
                paths.add("src/hooks/mod.rs")
        if ident in RECOVERY or any("example" in req["text"].lower() or "template" in req["text"].lower()
                                    for req in requirements):
            paths.add("examples/showcase.rs")
    if ident == "TableHeader":
        paths.add("src/lib.rs")
    if ident == "useTruncation":
        paths.update(("examples/showcase/text.rs", "tests/text.browser.mjs"))
    return paths


def hold_for(entry, requirement):
    ident = entry["id"]
    if reason := HOLDS.get(ident) or entry.get("hold"):
        return reason
    if reason := BLOCKED_REQUIREMENTS.get(requirement["id"]) or BLOCKED_REQUIREMENTS.get(ident):
        return reason
    if MANUAL.search(requirement["text"]):
        return "Requires the documented manual accessibility check. Record actual output before closing this requirement."
    return None


def requirements_for(entry):
    requirements = [dict(item, hold=hold_for(entry, item)) for item in entry["tasks"]]
    requirements.extend({"id": ident, "text": text, "hold": hold}
                        for ident, text, hold in PARENT_GATES.get(entry["id"], ()))
    return requirements


def evidence_of(task_id):
    return f"docs/closure-evidence/{task_id}.json"


def assignment(entry, group, kind, tracked, styles, lib, history_ref):
    ident = entry["id"]
    suffix = group[0]["id"].split(":", 1)[1]
    task_id = f"{ident}-closure-{suffix}"
    evidence = evidence_of(task_id)
    has_hold = bool(group[0]["hold"])
    paths = {evidence} if has_hold else task_scope(entry, tracked, styles, lib, group) | {evidence}
    if kind == "verification":
        paths = {path for path in paths if path.startswith(("tests/", "docs/"))}
    instructions = [
        f"Finish only these remaining requirements for {entry['title']} ({ident}).",
        f"Read AGENTS.md, the component port notes, and upstream at {PIN}.",
        f"Review the saved result from Git at {history_ref} and the recovery notes before repeating work.",
        "Inspect the current implementation. If behavior already exists, verify it without changing production code.",
        "Add or extend focused tests if the existing tests do not verify the assigned requirements.",
        "Do not run Cargo or start Chrome. The coordinator runs the declared suites on the combined commit.",
        "For pinned appearance, use reproducible reference captures and a test that actually compares the output. A DOM check does not prove visual parity.",
        "Do not claim manual device checks or spoken output. If an approval, dependency, or reference is missing, report BLOCKED and the exact prerequisite.",
        f"Create {evidence}. Use JSON keys assignment, requirements, rust, and browser.",
        f"Set assignment to {task_id}. Map every assigned requirement ID to a nonempty evidence summary. Name the actual assertions or comparisons.",
        "List test names without filename extensions in rust and browser. Declare at least one existing executable suite.",
        "Do not edit the checklist, queue plans, or the generated stylesheet. Keep parent closure for the coordinator.",
    ]
    if kind == "verification":
        instructions.append("This is a verification assignment. Do not change the implementation or showcase. Report a missing behavior as a blocker.")
    if note := RECOVERY.get(ident) or NOTES.get(ident):
        instructions.append(note)
    if ident == "TableHeader":
        instructions.append("Implement column-generated headers in Table data mode. Prefer an additive API over changing public TableData literals.")
    instructions.extend(f"- {item['id']}: {item['text']}" for item in group)
    result = {"id": task_id, "component": ident, "kind": kind, "requirements": [item["id"] for item in group],
              "instructions": "\n".join(instructions), "paths": sorted(paths)}
    if has_hold:
        result["hold"] = group[0]["hold"]
    return result


def parent_review(entry, requirements):
    ident = entry["id"]
    task_id = f"{ident}-parent-review"
    return {
        "id": task_id, "component": ident, "kind": "parent-review", "requirements": [f"{ident}:parent"],
        "instructions": f"Review all evidence for {entry['title']}. Check pinned behavior, examples, and applicable accessibility and visual gates. Record the remaining blockers or recommend closure. Only the coordinator changes the parent checklist box.",
        "paths": [evidence_of(task_id)],
        "hold": "Coordinator review only. Resolve every listed requirement and any prose-only or manual closure gate first."
                if requirements else "Coordinator review only. Check the parent notes and manual gates before closure.",
    }


def generate(entries, owners, previous, tracked, styles, lib, history_ref):
    queues = {agent: [] for agent in AGENTS}
    rank = {name: index for index, name in enumerate(PRIORITY)}
    entries = sorted(entries, key=lambda entry: (rank.get(entry["id"], len(rank)), len(entry["tasks"])))
    requirements_seen = set()
    for entry in entries:
        ident = entry["id"]
        owner = owners.get(ident) or min(queues, key=lambda agent: len(queues[agent]))
        requirements = requirements_for(entry)
        groups = {}
        for item in requirements:
            kind = ("manual-or-blocked" if item["hold"] else "verification" if item["id"] in VERIFICATION_ONLY
                    else "implementation-or-verification")
            ordinal = item["id"].split(":", 1)[1]
            bucket = (int(ordinal) - 1) // MAX_REQUIREMENTS if ordinal.isdecimal() else ordinal
            groups.setdefault((bucket, kind, item["hold"]), []).append(item)
        for (_, kind, _), group in groups.items():
            queues[owner].append(assignment(entry, group, kind, tracked, styles, lib, history_ref))
        if entry["open"]:
            queues[owner].append(parent_review(entry, requirements))
    for agent, queue in queues.items():
        old = {task["id"]: task for task in previous[agent]}
        for task in queue:
            for requirement in task["requirements"]:
                if requirement in requirements_seen:
                    raise ValueError(f"Duplicate assignment of {requirement}.")
                requirements_seen.add(requirement)
            prior = old.get(task["id"], {})
            if prior.get("result") and prior.get("requirements") == task["requirements"]:
                task["result"] = prior["result"]
    expected = {item["id"] for entry in entries for item in requirements_for(entry)}
    expected.update(f"{entry['id']}:parent" for entry in entries if entry["open"])
    if expected != requirements_seen:
        raise ValueError(f"Requirement coverage differs: missing {expected - requirements_seen}, extra {requirements_seen - expected}.")
    return queues


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Check the generated closure plans without writing files.")
    args = parser.parse_args()
    previous = {agent: json.loads((QUEUE_DIR / f"{agent}.json").read_text()) for agent in AGENTS}
    is_closure = json.loads(SETTINGS.read_text()).get("planPurpose") == PURPOSE
    if is_closure and not HISTORY.exists():
        parser.exit(1, "The closure plan is missing its prior queue results archive.\n")
    history = json.loads(HISTORY.read_text()) if HISTORY.exists() else archive_previous(previous)
    owners = {task.get("component", task["id"]): agent for agent, tasks in previous.items() for task in tasks}
    tracked = set(subprocess.check_output(["git", "ls-files", "-z"], cwd=ROOT, text=True).split("\0"))
    styles = {path: (ROOT / path).read_text() for path in sorted(tracked)
              if path.startswith("assets/styles/components/") and path.endswith(".css")}
    entries = inventory((ROOT / "COMPONENT_CHECKLIST.md").read_text())
    queues = generate(entries, owners, previous, tracked, styles, (ROOT / "src/lib.rs").read_text(), history["source"])
    settings = {**SETTINGS_CONTENT, "planPurpose": PURPOSE,
                "checks": [*SETTINGS_CONTENT["checks"][:-1], [*SETTINGS_CONTENT["checks"][-1], "--require-closure-evidence"]]}
    output = {SETTINGS: render(settings), HISTORY: render(history)}
    output.update({QUEUE_DIR / f"{agent}.json": render(queue) for agent, queue in queues.items()})
    if args.check:
        stale = [str(path.relative_to(ROOT)) for path, text in output.items()
                 if not path.exists() or path.read_text() != text]
        if stale:
            parser.exit(1, "Closure plans are stale: " + ", ".join(stale) + "\n")
    else:
        for path, text in output.items():
            path.write_text(text)
    all_tasks = [task for queue in queues.values() for task in queue]
    print(f"Assigned {sum(len(entry['tasks']) for entry in entries)} unchecked requirements across {len(entries)} entries.")
    print(f"{len(all_tasks)} assignments: {sum('hold' not in item and 'result' not in item for item in all_tasks)} eligible, "
          f"{sum('hold' in item for item in all_tasks)} held, {sum('result' in item for item in all_tasks)} recorded.")


if __name__ == "__main__":
    main()
