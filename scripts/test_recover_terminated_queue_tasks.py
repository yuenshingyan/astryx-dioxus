import unittest

from recover_terminated_queue_tasks import termination_only


class RecoveryTests(unittest.TestCase):
    def test_worker_termination_is_retryable(self):
        self.assertTrue(termination_only("worker exited with code 143"))

    def test_terminated_check_is_retryable(self):
        self.assertTrue(termination_only("cargo failed (exit 143).\nRepair stopped: worker exited with code 143"))

    def test_prior_test_failure_is_not_erased(self):
        self.assertFalse(termination_only("python failed (exit 1).\nRepair stopped: worker exited with code 143"))
        self.assertFalse(termination_only("Check still fails after 2 repair attempts: cargo failed (exit 143)."))


if __name__ == "__main__":
    unittest.main()
