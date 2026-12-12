#!/usr/bin/env python3
"""Check separate prepared code; never integrate component code into the queue."""

import argparse
from collections import Counter
from contextlib import contextmanager
import ctypes
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import time


REPORT_DIR = "docs/integration-verification/"
FIELDS = {"component", "status", "prepared_commit", "main_base", "rust", "browser",
          "scope_review", "blockers", "receipt"}
HEX = re.compile(r"[a-f0-9]{64}")
ROOT = Path.cwd()


def git(*args, cwd=None):
    return subprocess.check_output(["git", *args], cwd=cwd, text=True,
                                   stderr=subprocess.PIPE, timeout=20).strip()


def array_of_strings(value):
    return isinstance(value, list) and all(isinstance(item, str) and item.strip() for item in value)


def validate_request(report, preparation, settings):
    if not isinstance(report, dict) or set(report) != FIELDS:
        raise ValueError("Verification report fields must be exactly: " + ", ".join(sorted(FIELDS)))
    if report["component"] != preparation["component"] or preparation["status"] != "prepared":
        raise ValueError("Only the matching prepared component can request runtime verification")
    if report["prepared_commit"] != preparation["commit"] or report["main_base"] != settings["mainBase"]:
        raise ValueError("Use the pinned prepared commit and verification main base")
    for field in ("rust", "browser"):
        if report[field] != preparation[field]:
            raise ValueError(f"{field} must match preparation exactly; do not drop required suites")
    if not array_of_strings(report["scope_review"]) or not report["scope_review"]:
        raise ValueError("Record the actual scope/dependency review and retained completion gates")
    if not array_of_strings(report["blockers"]):
        raise ValueError("blockers must be an array of nonempty strings")
    if report["status"] == "request":
        if report["blockers"] or report["receipt"] is not None:
            raise ValueError("An executable request cannot already claim blockers or a receipt")
    elif report["status"] == "blocked":
        if not report["blockers"]:
            raise ValueError("A blocked review needs an exact reason")
        if report["receipt"] is not None and (
            not isinstance(report["receipt"], str) or not HEX.fullmatch(report["receipt"])
        ):
            raise ValueError("Runtime blocker receipt must be the gate's 64-character receipt ID")
    else:
        raise ValueError("Use request or blocked; only successful queue checks establish verified status")


def identity(report, preparation, settings, tool_digest):
    data = {"component": report["component"], "prepared_commit": preparation["commit"],
            "preparation_base": preparation["base"], "main_base": settings["mainBase"],
            "rust": preparation["rust"], "browser": preparation["browser"],
            "scope_review": report["scope_review"], "tool_digest": tool_digest,
            "timeout": settings["timeoutSeconds"], "platform": sys.platform}
    return hashlib.sha256(json.dumps(data, sort_keys=True).encode()).hexdigest()


def storage():
    common = Path(git("rev-parse", "--path-format=absolute", "--git-common-dir"))
    cache = common / "astryx-component-verification"
    cache.mkdir(exist_ok=True)
    slot = hashlib.sha256(str(ROOT.resolve()).encode()).hexdigest()[:20]
    return cache, cache / "targets" / slot


def stop_process(process):
    if process.poll() is not None:
        return
    os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait(timeout=5)


def run(command, env=None, timeout=120):
    print("Running: " + " ".join(command), flush=True)
    process = subprocess.Popen(command, env=env, start_new_session=True)
    try:
        code = process.wait(timeout=timeout)
        if code in {-15, -9, 143, 137}:
            raise SystemExit(143)
        if code:
            raise RuntimeError(f"{' '.join(command)} exited {code}")
    except subprocess.TimeoutExpired as error:
        raise RuntimeError(f"{' '.join(command)} exceeded {timeout}s") from error
    finally:
        stop_process(process)


def clone_target(seed, destination):
    """Require copy-on-write: never turn a cache warmup into a full disk copy."""
    seed = Path(seed)
    if not seed.is_dir() or seed.is_symlink():
        raise ValueError("targetSeed must name the existing real target cache directory")
    marker = destination.parent / (destination.name + ".owner.json")
    owner = {"seed": str(seed.resolve()), "state": "ready"}
    if destination.exists():
        if not marker.exists() or json.loads(marker.read_text()) != owner:
            raise ValueError("Refusing to reuse an unowned or partial target clone")
        return
    destination.parent.mkdir(parents=True, exist_ok=True)
    marker.write_text(json.dumps({**owner, "state": "copying"}))
    try:
        with budget(60):
            if sys.platform == "darwin":
                # macOS cp -c silently falls back to a full copy. clonefile does not.
                library = ctypes.CDLL(None, use_errno=True)
                clonefile = library.clonefile
                clonefile.argtypes = (ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int)
                clonefile.restype = ctypes.c_int
                def clone_file(source, target):
                    if clonefile(os.fsencode(source), os.fsencode(target), 0) != 0:
                        code = ctypes.get_errno()
                        raise OSError(code, os.strerror(code), str(source))
                    return str(target)
                shutil.copytree(seed, destination, copy_function=clone_file, symlinks=True)
            elif sys.platform.startswith("linux"):
                run(["cp", "--reflink=always", "-a", str(seed), str(destination)], timeout=55)
            else:
                raise ValueError("Two-slot target caches require APFS clones or Linux reflinks")
        marker.write_text(json.dumps(owner))
    except BaseException:
        if destination.exists():
            shutil.rmtree(destination)
        marker.unlink(missing_ok=True)
        raise


def cleanup_target():
    _cache, target = storage()
    marker = target.parent / (target.name + ".owner.json")
    if marker.is_file():
        if target.is_symlink():
            raise ValueError("Refusing to clean a symlink target cache")
        shutil.rmtree(target, ignore_errors=False) if target.exists() else None
        marker.unlink()
        print(f"Removed owned disposable check cache: {target}", flush=True)


@contextmanager
def budget(seconds):
    def expired(_signal, _frame):
        raise TimeoutError(f"Component runtime checks exceeded the {seconds}s internal budget")
    previous = signal.getsignal(signal.SIGALRM)
    old_timer, old_interval = signal.getitimer(signal.ITIMER_REAL)
    started = time.monotonic()
    is_parent_earlier = old_timer > 0 and old_timer < seconds
    signal.signal(signal.SIGALRM, previous if is_parent_earlier else expired)
    signal.setitimer(signal.ITIMER_REAL, min(seconds, old_timer) if old_timer > 0 else seconds)
    try:
        yield
    finally:
        signal.setitimer(signal.ITIMER_REAL, 0)
        signal.signal(signal.SIGALRM, previous)
        remaining = old_timer - (time.monotonic() - started)
        if old_timer > 0 and remaining > 0:
            signal.setitimer(signal.ITIMER_REAL, remaining, old_interval)


@contextmanager
def checkout(base):
    directory = Path(tempfile.mkdtemp(prefix="astryx-runtime-"))
    path = directory / "component"
    git("worktree", "add", "--detach", str(path), base)
    old = Path.cwd()
    try:
        os.chdir(path)
        yield path
    finally:
        os.chdir(old)
        # Do not discard unexpected test output or dirty source files.
        try:
            git("worktree", "remove", str(path))
            directory.rmdir()
        except (subprocess.CalledProcessError, OSError):
            print(f"Preserved dirty verification worktree: {path}", flush=True)


def load_helper():
    path = ROOT / "scripts/verify_queue_contribution.py"
    spec = importlib.util.spec_from_file_location("queue_browser_helpers", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def verify_code(report, preparation, settings, key, target):
    helper = load_helper()
    checks = []
    result = {"id": key, "component": report["component"], "prepared_commit": preparation["commit"],
              "main_base": settings["mainBase"], "status": "failed", "checks": checks}
    try:
        if shutil.disk_usage(ROOT).free < 2 * 1024 ** 3:
            raise RuntimeError("Less than 2 GiB free: runtime checks blocked by storage, not component behavior")
        clone_target(settings["targetSeed"], target)
        with budget(settings["timeoutSeconds"]), checkout(settings["mainBase"]):
            commits = git("rev-list", "--reverse", f'{preparation["base"]}..{preparation["commit"]}').splitlines()
            if not commits:
                raise ValueError("Prepared component contains no extraction commits")
            run(["git", "cherry-pick", *commits], timeout=30)
            run(["python3", "scripts/bundle_styles.py"], timeout=30)
            changed = git("status", "--porcelain")
            if changed:
                if git("diff", "--name-only").splitlines() != ["assets/astryx.css"]:
                    raise ValueError("Preparation or style generation changed unexpected files")
                git("add", "assets/astryx.css")
                git("commit", "-m", "chore: regenerate component stylesheet")
            run(["python3", "scripts/bundle_styles.py", "--check"], timeout=30)
            run(["cargo", "fmt", "--check"], timeout=30)
            checks.append({"suite": "CSS and formatting", "status": "passed"})
            env = {**os.environ, "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": "1",
                   "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
                   "CARGO_TARGET_DIR": str(target)}
            if preparation["rust"]:
                command = ["cargo", "test", "--locked", "--offline"]
                for name in preparation["rust"]:
                    command += ["--test", name]
                run(command, env=env, timeout=240)
                checks.append({"suite": preparation["rust"], "kind": "rust", "status": "passed"})
            if preparation["browser"]:
                helper.run_browser(preparation["browser"], env)
                checks.append({"suite": preparation["browser"], "kind": "browser", "status": "passed"})
            if not preparation["rust"] and not preparation["browser"]:
                raise ValueError("No executable focused suite declared")
            if git("status", "--porcelain"):
                raise ValueError("Runtime checks changed the source worktree")
            tip = git("rev-parse", "HEAD")
            tree = git("rev-parse", "HEAD^{tree}")
            ref = f'verified/{report["component"]}-{key[:12]}'
            existing = subprocess.run(["git", "rev-parse", "--verify", "refs/heads/" + ref],
                                      capture_output=True, text=True, timeout=10)
            if existing.returncode == 0:
                tip = existing.stdout.strip()
                if git("rev-parse", tip + "^{tree}") != tree:
                    raise ValueError("Existing verified branch has a different tested tree")
            else:
                git("update-ref", "refs/heads/" + ref, tip, "0" * 40)
            result.update(status="verified", tested_commit=tip, tested_tree=tree, branch=ref)
    except Exception as error:
        if isinstance(error, subprocess.CalledProcessError) and error.returncode in {-15, -9, 143, 137}:
            raise SystemExit(143) from error
        detail = error.stderr if isinstance(error, subprocess.CalledProcessError) else ""
        result["error"] = f"{type(error).__name__}: {error}" + (f"\n{detail}" if detail else "")
    return result


def tool_digest():
    digest = hashlib.sha256()
    for path in (Path(__file__).resolve(), ROOT / "scripts/verify_queue_contribution.py"):
        digest.update(path.read_bytes())
    for command in (["rustc", "--version"], ["node", "--version"], ["dx", "--version"]):
        digest.update(subprocess.check_output(command, timeout=15))
    return digest.hexdigest()


def process_report(path, settings, cache, target, digest):
    report = json.loads(Path(path).read_text())
    component = report.get("component")
    if not isinstance(component, str) or not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*", component):
        raise ValueError("Invalid verification component name")
    if path != f"{REPORT_DIR}{component}.json":
        raise ValueError("Verification report must use its exact component path")
    preparation = json.loads(Path(f'docs/integration-preparation/{component}.json').read_text())
    validate_request(report, preparation, settings)
    if Path(path).name != report["component"] + ".json":
        raise ValueError("Verification filename must match its component")
    if git("rev-parse", preparation["branch"]) != preparation["commit"]:
        raise ValueError("Prepared branch moved since preparation; review before verification")
    key = identity(report, preparation, settings, digest)
    receipt_path = cache / "receipts" / (key + ".json")
    if report["status"] == "blocked":
        if report["receipt"] is None and receipt_path.exists():
            prior = json.loads(receipt_path.read_text())
            if prior["status"] == "failed":
                raise ValueError("This review already failed runtime checks; record its exact runtime receipt ID")
        if report["receipt"] is not None:
            if report["receipt"] != key or not receipt_path.is_file():
                raise ValueError("Runtime blocker receipt does not match this exact review/input")
            receipt = json.loads(receipt_path.read_text())
            if receipt["status"] != "failed":
                raise ValueError("A runtime blocker must reference a failed runtime receipt")
        print(f'{report["component"]}: BLOCKED; no component code was repaired or merged', flush=True)
        return
    receipt = json.loads(receipt_path.read_text()) if receipt_path.exists() else None
    if receipt is None:
        receipt = verify_code(report, preparation, settings, key, target)
        receipt_path.parent.mkdir(parents=True, exist_ok=True)
        temporary = receipt_path.with_suffix(".tmp")
        temporary.write_text(json.dumps(receipt, indent=2) + "\n")
        temporary.replace(receipt_path)
    if receipt["status"] == "verified":
        if git("rev-parse", "refs/heads/" + receipt["branch"]) != receipt["tested_commit"]:
            raise ValueError("The checked code ref moved; cached result is invalid")
        print(f'{report["component"]}: VERIFIED focused checks; {receipt["branch"]} at {receipt["tested_commit"]}', flush=True)
        print("Full CI and serial GitHub publication remain required. No completion gate was closed.", flush=True)
    else:
        print(f'Runtime receipt ID: {key}\nRuntime receipt: {receipt_path}', flush=True)
        raise ValueError(f'Runtime verification blocked for {report["component"]}: {receipt.get("error", "unknown failure")}. Classify the report as blocked; do not repair component code.')


def show_status():
    counts = Counter()
    plan = json.loads(Path(".pi/agent-queues.json").read_text())
    for agent in plan["agents"]:
        for task in json.loads(Path(f".pi/agent-queues/{agent}.json").read_text()):
            outcome = task.get("result")
            if task.get("hold"):
                counts["held"] += 1
            elif not outcome:
                counts["pending"] += 1
            elif outcome["state"] != "applied":
                counts["queue-failure"] += 1
            else:
                report = json.loads(Path(f'{REPORT_DIR}{task["component"]}.json').read_text())
                counts["verified" if report["status"] == "request" else "blocked"] += 1
    print("; ".join(f"{name}: {counts[name]}" for name in
                    ("verified", "blocked", "held", "pending", "queue-failure")))
    print("Verified means focused checks on the pinned base only, not full CI, publication, or migration completion.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cleanup", action="store_true")
    parser.add_argument("--status", action="store_true")
    parser.add_argument("--report")
    args = parser.parse_args()
    if sum((args.cleanup, args.status, bool(args.report))) > 1:
        raise ValueError("Choose only one of --cleanup, --status, or --report")
    if args.status:
        show_status()
        return
    if args.cleanup:
        cleanup_target()
        return
    settings = json.loads(Path(".pi/agent-queues.json").read_text())["componentVerification"]
    if type(settings["timeoutSeconds"]) is not int or not 30 <= settings["timeoutSeconds"] <= 360:
        raise ValueError("Internal runtime deadline must be between 30 and 360 seconds")
    paths = [args.report] if args.report else git("diff", "--cached", "--name-only").splitlines()
    if any(not path.startswith(REPORT_DIR) or not path.endswith(".json") for path in paths):
        raise ValueError("Queue contributions may contain verification reports only")
    if len(paths) > 1:
        raise ValueError("Use integrationBatchSize 1: runtime outcomes must be independent")
    cache, target = storage()
    # Finish before the queue extension's fixed eight-minute command timeout.
    with budget(420):
        digest = tool_digest() if paths else ""
        for path in paths:
            process_report(path, settings, cache, target, digest)
    if not paths:
        print("Verification queue base ready. No component runtime result is claimed.")


if __name__ == "__main__":
    def interrupted(_signal, _frame):
        raise SystemExit(143)
    signal.signal(signal.SIGTERM, interrupted)
    try:
        main()
    except (ValueError, KeyError, TypeError, OSError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
