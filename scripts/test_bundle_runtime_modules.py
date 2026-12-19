import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bundle_runtime_modules as bundle
from bundle_runtime_modules import OUTPUT, ROOT, SOURCE, module_source


class RuntimeModuleTests(unittest.TestCase):
    def test_generated_module_keeps_existing_eval_source_and_namespace(self):
        source = (ROOT / SOURCE).read_text()
        expected = module_source(source)
        self.assertIn(source.rstrip(), expected)
        self.assertIn('astryx.dioxus.shared/', expected)
        self.assertNotIn('export ', source)
        self.assertEqual((ROOT / OUTPUT).read_text(), expected)

    def test_module_exports_do_not_depend_on_trailing_whitespace(self):
        self.assertEqual(module_source('function sharedState() {}\n\n'),
                         module_source('function sharedState() {}'))
        self.assertTrue(module_source('').endswith('export {sharedKey, realmValue, sharedState};\n'))

    def test_check_rejects_missing_or_edited_generated_module_without_writing(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / SOURCE
            source.parent.mkdir(parents=True)
            source.write_text('function sharedState() {}\n')
            output = root / OUTPUT
            with patch.object(bundle, 'ROOT', root), patch.object(sys, 'argv', ['bundle_runtime_modules.py', '--check']):
                with self.assertRaises(SystemExit) as missing:
                    bundle.main()
                self.assertEqual(missing.exception.code, 1)
                self.assertFalse(output.exists())
                output.write_text(module_source(source.read_text()) + '// edited\n')
                before = output.read_bytes()
                with self.assertRaises(SystemExit) as edited:
                    bundle.main()
                self.assertEqual(edited.exception.code, 1)
                self.assertEqual(output.read_bytes(), before)

    def test_committed_adapter_is_checked_without_writing(self):
        output = ROOT / OUTPUT
        before = output.read_bytes()
        result = subprocess.run([sys.executable, '-B', str(Path(__file__).with_name('bundle_runtime_modules.py')), '--check'],
                                cwd=ROOT, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertEqual(output.read_bytes(), before)


if __name__ == '__main__':
    unittest.main()
