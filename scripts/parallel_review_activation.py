"""Authenticate the four authorized read-only follow-up reviews."""

from functools import lru_cache
import hashlib
import json
from pathlib import Path
import subprocess

PROPOSAL_COMMIT = "26e0adde54689f83e356436756a1f34136729fb8"
SOURCE_COMMIT = "9daed2ab4b2db6ee773d0df3f5337195bed38f81"
COMPONENTS = ("TopNavMenu", "ListItem", "ChatMessageList", "ResizeHandle")
ACTIVATION_PATH = ".pi/parallel-review-activation.json"


@lru_cache(maxsize=None)
def original_bytes(root, path):
    return subprocess.check_output(["git", "show", f"{PROPOSAL_COMMIT}:{path}"], cwd=root)


def original_json(root, path):
    return json.loads(original_bytes(root, path))


@lru_cache(maxsize=None)
def source_digest(root, path):
    data = subprocess.check_output(["git", "show", f"{SOURCE_COMMIT}:{path}"], cwd=root)
    return hashlib.sha256(data).hexdigest()


@lru_cache(maxsize=None)
def original_reports(root):
    return tuple(subprocess.check_output(
        ["git", "ls-tree", "-r", "--name-only", PROPOSAL_COMMIT, "docs/prerequisite-reviews"],
        cwd=root, text=True,
    ).splitlines())


def validate_activation(root, plan, tasks, read_json):
    reference = plan.get("parallel_review_activation")
    if reference is None:
        return {}
    if reference != ACTIVATION_PATH:
        raise ValueError("Unexpected parallel review activation registry")
    record = read_json(root / reference)
    if (record.get("version") != 1 or record.get("proposal_commit") != PROPOSAL_COMMIT
            or record.get("source_checkpoint") != SOURCE_COMMIT
            or record.get("components") != list(COMPONENTS)
            or record.get("mode") != "read-only-reviews-only"
            or record.get("implementation_authorized") is not False
            or record.get("queue_run_started_by_activation") is not False):
        raise ValueError("Only the four approved read-only reviews may be activated")
    prior_plan = original_json(root, ".pi/prerequisite-plan.json")
    mutable = {"selected_reviews", "parallel_review_activation"}
    if ({k: v for k, v in plan.items() if k not in mutable}
            != {k: v for k, v in prior_plan.items() if k not in mutable}
            or plan["selected_reviews"] != prior_plan["selected_reviews"] + list(COMPONENTS)):
        raise ValueError("Activation may extend only the four review selections")
    if (root / ".pi/agent-queues.json").read_bytes() != original_bytes(root, ".pi/agent-queues.json"):
        raise ValueError("Read-only activation must preserve the installed planning-only settings")
    proposal = original_json(root, ".pi/parallel-completion-plan.json")
    if (root / ".pi/parallel-completion-plan.json").read_bytes() != original_bytes(root, ".pi/parallel-completion-plan.json"):
        raise ValueError("Keep the original parallel proposal unchanged as history")
    settings = original_json(root, ".pi/agent-queues.json")
    before = {task["id"]: task for agent in settings["agents"]
              for task in original_json(root, f".pi/agent-queues/{agent}.json")}
    ids = {f"review-remaining-{name}" for name in COMPONENTS}
    if set(tasks) != set(before) or set(record["instruction_sha256"]) != ids:
        raise ValueError("Activation must retain every live task and exactly four instruction identities")
    overrides = {}
    for ident, prior in before.items():
        task = tasks[ident]
        if ident not in ids:
            if task != prior:
                raise ValueError(f"Unselected task/result/hold changed: {ident}")
            continue
        excluded = {"checkpoint", "instructions", "requires", "hold", "result", "historical_instructions"}
        if (prior.get("result") or not prior.get("hold") or task["phase"] != "review"
                or {k: v for k, v in prior.items() if k not in excluded}
                != {k: v for k, v in task.items() if k not in excluded}
                or task["checkpoint"] != SOURCE_COMMIT or task["requires"]
                or task.get("historical_instructions") != prior["instructions"]
                or hashlib.sha256(task["instructions"].encode()).hexdigest() != record["instruction_sha256"][ident]
                or (task.get("hold") and not task.get("result"))):
            raise ValueError(f"Read-only review activation changed its exact admitted scope: {ident}")
        overrides[ident] = SOURCE_COMMIT
    # New selected reports may appear, but all existing report bytes stay immutable.
    old_reports = original_reports(root)
    allowed_reports = set(old_reports) | {f"docs/prerequisite-reviews/{name}.json" for name in COMPONENTS}
    for path in old_reports:
        if (root / path).read_bytes() != original_bytes(root, path):
            raise ValueError(f"Recorded report changed: {path}")
    current_reports = {p.relative_to(root).as_posix() for p in (root / "docs/prerequisite-reviews").glob("*.json")}
    if not current_reports <= allowed_reports:
        raise ValueError("Activation cannot admit an unrelated report")
    for path, digest in proposal["baseline"]["protected_files_sha256"].items():
        if path.startswith(".pi/agent-queues/") or path == ".pi/prerequisite-plan.json":
            continue
        if hashlib.sha256((root / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Canonical input changed during read-only activation: {path}")
    snapshot = Path(record["source_snapshot_root"])
    required_sources = {"src/top_nav/top_nav_menu.rs", "src/list/list_item.rs",
                        "src/item/component.rs", "src/chat/chat_message_list.rs",
                        "src/chat/chat_message.rs", "src/resizable/resize_handle.rs",
                        "src/resizable/use_resizable.rs", "AGENTS.md"}
    if not snapshot.is_absolute() or not required_sources <= record["source_files_sha256"].keys():
        raise ValueError("Readiness review needs the complete pinned public-main source snapshot")
    for path, digest in record["source_files_sha256"].items():
        if Path(path).is_absolute() or ".." in Path(path).parts:
            raise ValueError("Invalid source snapshot path")
        if digest != source_digest(root, path) or hashlib.sha256((snapshot / path).read_bytes()).hexdigest() != digest:
            raise ValueError(f"Pinned review source changed: {path}")
    return overrides
