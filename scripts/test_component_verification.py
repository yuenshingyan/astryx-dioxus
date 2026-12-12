import copy
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

from build_component_verification_queues import generate
import verify_component_runtime as runtime


BASE = "a" * 40
TIP = "b" * 40
SETTINGS = {"mainBase": BASE, "targetSeed": "/tmp/existing-target", "timeoutSeconds": 360}
PREP = {"component": "Widget", "status": "prepared", "commit": TIP, "base": BASE,
        "branch": "prep/component-Widget", "rust": ["widget"], "browser": ["widget"]}


def request():
    return {"component": "Widget", "status": "request", "prepared_commit": TIP,
            "main_base": BASE, "rust": ["widget"], "browser": ["widget"],
            "scope_review": ["Only Widget source/tests; its provider exists on pinned main."],
            "blockers": [], "receipt": None}


class VerificationTests(unittest.TestCase):
    def test_nested_deadlines_preserve_the_earlier_parent_timer(self):
        previous = signal.getsignal(signal.SIGALRM)
        with runtime.budget(60):
            parent = signal.getsignal(signal.SIGALRM)
            with runtime.budget(120):
                self.assertIs(signal.getsignal(signal.SIGALRM), parent)
                self.assertLessEqual(signal.getitimer(signal.ITIMER_REAL)[0], 60)
            with runtime.budget(30):
                self.assertLessEqual(signal.getitimer(signal.ITIMER_REAL)[0], 30)
            self.assertGreater(signal.getitimer(signal.ITIMER_REAL)[0], 0)
        self.assertIs(signal.getsignal(signal.SIGALRM), previous)
        self.assertEqual(signal.getitimer(signal.ITIMER_REAL)[0], 0)

    def test_terminated_child_stops_run_instead_of_becoming_a_component_blocker(self):
        child = Mock()
        child.wait.return_value = 143
        child.poll.return_value = 143
        with patch.object(runtime.subprocess, "Popen", return_value=child):
            with self.assertRaises(SystemExit) as raised:
                runtime.run(["fixture-check"])
        self.assertEqual(raised.exception.code, 143)

    def test_request_is_not_a_runtime_success_claim(self):
        runtime.validate_request(request(), PREP, SETTINGS)

    def test_suites_and_refs_cannot_be_changed(self):
        for field, value in [("rust", []), ("browser", []), ("prepared_commit", BASE),
                             ("main_base", TIP), ("component", "Other")]:
            item = request()
            item[field] = value
            with self.subTest(field=field), self.assertRaises(ValueError):
                runtime.validate_request(item, PREP, SETTINGS)

    def test_scope_review_is_required(self):
        item = request()
        item["scope_review"] = []
        with self.assertRaises(ValueError):
            runtime.validate_request(item, PREP, SETTINGS)

    def test_worker_cannot_claim_verified_status(self):
        item = request()
        item["status"] = "verified"
        with self.assertRaises(ValueError):
            runtime.validate_request(item, PREP, SETTINGS)

    def test_blockers_need_actual_reasons_and_valid_receipts(self):
        item = request()
        item.update(status="blocked", blockers=["Missing provider on main"], receipt=None)
        runtime.validate_request(item, PREP, SETTINGS)
        item["receipt"] = "/tmp/forged.json"
        with self.assertRaises(ValueError):
            runtime.validate_request(item, PREP, SETTINGS)
        item["receipt"] = "c" * 64
        runtime.validate_request(item, PREP, SETTINGS)

    def test_cache_identity_pins_review_code_base_suites_and_gate(self):
        item = request()
        key = runtime.identity(item, PREP, SETTINGS, "gate-v1")
        for new_prep, settings, digest in [({**PREP, "commit": BASE}, SETTINGS, "gate-v1"),
                                         (PREP, {**SETTINGS, "mainBase": TIP}, "gate-v1"),
                                         (PREP, SETTINGS, "gate-v2"),
                                         ({**PREP, "browser": []}, SETTINGS, "gate-v1")]:
            self.assertNotEqual(key, runtime.identity(item, new_prep, settings, digest))
        item.update(status="blocked", blockers=["Actual runtime failure"], receipt=key)
        self.assertEqual(key, runtime.identity(item, PREP, SETTINGS, "gate-v1"))
        item["scope_review"].append("Changed review")
        self.assertNotEqual(key, runtime.identity(item, PREP, SETTINGS, "gate-v1"))

    def test_generator_preserves_results_and_all_hold_reasons(self):
        blocked = {**PREP, "component": "Blocked", "status": "blocked",
                   "dependencies": ["Exact provider dependency"], "blockers": ["Exact source failure"]}
        previous = {"verify-Widget": {"result": {"state": "applied", "commit": TIP}}}
        queues = generate({"Widget": PREP, "Blocked": blocked}, {"Held": ["Exact manual hold"]},
                          {"Widget": "agent-01", "Blocked": "agent-02", "Held": "agent-03"},
                          previous, SETTINGS)
        tasks = {t["component"]: t for lane in queues.values() for t in lane}
        self.assertEqual(tasks["Widget"]["result"], previous["verify-Widget"]["result"])
        self.assertEqual(tasks["Blocked"]["hold"], "Exact provider dependency\nExact source failure")
        self.assertEqual(tasks["Held"]["hold"], "Exact manual hold")
        self.assertEqual(tasks["Widget"]["paths"], ["docs/integration-verification/Widget.json"])

    def test_generator_does_not_reuse_preparation_results(self):
        previous = {"prepare-Widget": {"result": {"state": "applied", "commit": TIP}}}
        queues = generate({"Widget": PREP}, {}, {"Widget": "agent-01"}, previous, SETTINGS)
        self.assertNotIn("result", queues["agent-01"][0])

    def test_generator_rejects_missing_or_duplicate_ownership(self):
        with self.assertRaises(ValueError):
            generate({"Widget": PREP}, {}, {}, {}, SETTINGS)
        with self.assertRaises(ValueError):
            generate({"Widget": PREP}, {"Widget": ["hold"]}, {"Widget": "agent-01"}, {}, SETTINGS)

    def test_clone_refuses_existing_unowned_output(self):
        with tempfile.TemporaryDirectory() as directory:
            seed = Path(directory) / "seed"
            target = Path(directory) / "clone"
            seed.mkdir()
            target.mkdir()
            with self.assertRaises(ValueError):
                runtime.clone_target(seed, target)

    def test_clone_failure_leaves_no_reusable_partial_copy(self):
        with tempfile.TemporaryDirectory() as directory:
            seed = Path(directory) / "seed"
            target = Path(directory) / "clone"
            seed.mkdir()
            (seed / "cache").write_text("seed")
            with patch.object(runtime.sys, "platform", "unsupported"):
                with self.assertRaises(ValueError):
                    runtime.clone_target(seed, target)
            self.assertFalse(target.exists())
            self.assertFalse(target.with_name(target.name + ".owner.json").exists())

    def test_real_apfs_clone_is_isolated_without_full_copy_fallback(self):
        if sys.platform != "darwin":
            self.skipTest("APFS clonefile check is macOS-specific")
        with tempfile.TemporaryDirectory() as directory:
            seed = Path(directory) / "seed"
            target = Path(directory) / "clone"
            seed.mkdir()
            (seed / "cache").write_text("original")
            runtime.clone_target(seed, target)
            (target / "cache").write_text("changed")
            self.assertEqual((seed / "cache").read_text(), "original")
            self.assertEqual((target / "cache").read_text(), "changed")
            runtime.clone_target(seed, target)

    def test_failed_runtime_is_not_verified_and_keeps_diagnostic(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "-b", "test/base", directory], check=True,
                           capture_output=True)
            def git(*args):
                return subprocess.check_output(["git", *args], cwd=root, text=True,
                                               stderr=subprocess.DEVNULL).strip()
            git("config", "user.name", "Fixture")
            git("config", "user.email", "fixture@example.invalid")
            (root / "value").write_text("base")
            git("add", ".")
            git("commit", "-m", "base")
            base = git("rev-parse", "HEAD")
            git("switch", "-c", "prep/component-Widget")
            (root / "value").write_text("saved")
            git("commit", "-am", "test: saved widget")
            tip = git("rev-parse", "HEAD")
            git("switch", "test/base")
            prep = {**PREP, "base": base, "commit": tip}
            settings = {**SETTINGS, "mainBase": base}
            class Helper:
                def run_browser(self, suites, env):
                    raise AssertionError("observable browser failure")
            def external_command(command, **kwargs):
                if command[:2] == ["git", "cherry-pick"]:
                    subprocess.run(command, check=True, capture_output=True)
            old_cwd = Path.cwd()
            try:
                os.chdir(root)
                with patch.object(runtime, "ROOT", root), patch.object(runtime, "clone_target"), \
                     patch.object(runtime, "load_helper", return_value=Helper()), \
                     patch.object(runtime, "run", side_effect=external_command):
                    result = runtime.verify_code(request(), prep, settings, "c" * 64, root / "target")
            finally:
                os.chdir(old_cwd)
            self.assertEqual(result["status"], "failed")
            self.assertIn("observable browser failure", result["error"])
            self.assertNotIn("tested_commit", result)
            self.assertEqual((root / "value").read_text(), "base")


if __name__ == "__main__":
    unittest.main()
