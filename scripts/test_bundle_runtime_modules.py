import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import bundle_runtime_modules as bundle
from bundle_runtime_modules import (
    ANCHOR_SOURCE, LAYER_OUTPUT, OUTPUT, PRESENTATION_SOURCE, ROOT, SOURCE,
    layer_module_source, module_source,
)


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
            for path in (ANCHOR_SOURCE, PRESENTATION_SOURCE):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text('// fixture\n')
            (root / LAYER_OUTPUT).write_text(layer_module_source('// fixture\n', '// fixture\n'))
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

    def test_layer_bundle_preserves_both_source_owners(self):
        anchors = (ROOT / ANCHOR_SOURCE).read_text()
        presentation = (ROOT / PRESENTATION_SOURCE).read_text()
        bundled = layer_module_source(anchors, presentation)
        self.assertEqual((ROOT / LAYER_OUTPUT).read_text(), bundled)
        self.assertIn(anchors.rstrip(), bundled)
        self.assertIn(presentation.rstrip(), bundled)
        self.assertLess(bundled.index(anchors.rstrip()), bundled.index(presentation.rstrip()))
        self.assertIn('export function addAnchorName', bundled)
        self.assertIn('export const createLayerPresentation', bundled)

    def test_layer_check_rejects_edited_or_missing_output(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for path in (SOURCE, ANCHOR_SOURCE, PRESENTATION_SOURCE):
                (root / path).parent.mkdir(parents=True, exist_ok=True)
                (root / path).write_text('// fixture\n')
            (root / OUTPUT).write_text(module_source('// fixture\n'))
            with patch.object(bundle, 'ROOT', root), patch.object(sys, 'argv', ['bundle_runtime_modules.py', '--check']):
                with self.assertRaises(SystemExit) as missing:
                    bundle.main()
                self.assertEqual(missing.exception.code, 1)
                self.assertFalse((root / LAYER_OUTPUT).exists())
                (root / LAYER_OUTPUT).write_text('edited')
                with self.assertRaises(SystemExit) as edited:
                    bundle.main()
                self.assertEqual(edited.exception.code, 1)
                self.assertEqual((root / LAYER_OUTPUT).read_text(), 'edited')

    def test_committed_adapter_is_checked_without_writing(self):
        output = ROOT / OUTPUT
        before = output.read_bytes()
        layer_before = (ROOT / LAYER_OUTPUT).read_bytes()
        result = subprocess.run([sys.executable, '-B', str(Path(__file__).with_name('bundle_runtime_modules.py')), '--check'],
                                cwd=ROOT, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr.decode())
        self.assertEqual(output.read_bytes(), before)
        self.assertEqual((ROOT / LAYER_OUTPUT).read_bytes(), layer_before)


if __name__ == '__main__':
    unittest.main()
