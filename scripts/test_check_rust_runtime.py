import io
import tempfile
import unittest
from contextlib import redirect_stderr
from pathlib import Path
from unittest.mock import patch

import bundle_runtime_modules as bundle
from check_rust_runtime import OWNER_MODULES, REQUIRED_RUNTIME_FILES, check


class RustRuntimeSourceTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        for path in REQUIRED_RUNTIME_FILES:
            self.write(path, 'pub fn update() {}\n')
        for path, modules in OWNER_MODULES.items():
            self.write(path, ''.join(f'mod {module};\n' for module in modules))

    def write(self, relative, source):
        path = self.root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding='utf-8')

    def test_standard_browser_bindings_and_inert_text_are_allowed(self):
        self.write('src/browser.rs', r'''
use wasm_bindgen::prelude::*;
use web_sys::{Element, js_sys::Function};
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = web_sys::EventTarget)]
    type ResizeObserver;
    #[wasm_bindgen(constructor)]
    fn new(callback: &Function) -> ResizeObserver;
    #[wasm_bindgen(method, js_name = observe)]
    fn observe(this: &ResizeObserver, element: &Element);
}
/// `document::eval("not a call")`
#[doc = r##"#[wasm_bindgen(inline_js = "not a binding")]"##]
fn describe<'a>(value: &'a str) -> &'a str {
    /* outer comment /* nested */ Function::new_no_args("description") */
    let _ = ("Function::new_with_args(\"example\")", b"document::eval", '"');
    let _ = br#"#[wasm_bindgen(raw_module = "not an import")]"#;
    let _ = "examples/runtime.js";
    value
}
''')
        self.assertEqual(check(self.root), [])

    def test_rejects_script_files_in_production_but_not_in_tests(self):
        self.write('tests/fixtures/runtime-bundler/src/reference.js', 'export const fixture = 1;')
        self.assertEqual(check(self.root), [])
        paths = ('src/runtime.jsx', 'examples/showcase/runtime.MJS', 'assets/runtime.cts')
        for path in paths:
            self.write(path, 'export const fixture = 1;')
        self.assertCountEqual(check(self.root), [
            f'{path}: authored script file in production source' for path in paths
        ])

    def test_rejects_direct_program_bridges_with_source_locations(self):
        self.write('src/bridges.rs', '''use dioxus::document::{eval as run, Eval};
fn bad() {
    dioxus::document /* comment */ ::
        eval("return 1");
    js_sys::Function::new_no_args("return 1");
    Function :: new_with_args("x", "return x");
    let _ = include_str!(r#"../tests/fixture.mjs"#);
}
#[wasm_bindgen::prelude::wasm_bindgen(inline_js = r#"export const n = 1;"#)]
extern "C" {}
''')
        self.write('examples/showcase/bridge.rs', '''#[cfg_attr(target_arch = "wasm32", wasm_bindgen(
    module = "/examples/bridge.js",
))]
extern "C" {}
#[wasm_bindgen(raw_module = "runtime-package")]
extern "C" {}
''')
        self.assertCountEqual(check(self.root), [
            'src/bridges.rs:1: JavaScript evaluation bridge',
            'src/bridges.rs:3: JavaScript evaluation bridge',
            'src/bridges.rs:5: JavaScript Function constructor',
            'src/bridges.rs:6: JavaScript Function constructor',
            'src/bridges.rs:7: JavaScript source included from r#"../tests/fixture.mjs"#',
            'src/bridges.rs:9: wasm_bindgen inline_js loads authored JavaScript',
            'examples/showcase/bridge.rs:2: wasm_bindgen module loads authored JavaScript',
            'examples/showcase/bridge.rs:5: wasm_bindgen raw_module loads authored JavaScript',
        ])

    def test_missing_real_runtime_owners_and_unregistered_module_fail(self):
        (self.root / 'src/motion/roles.rs').unlink()
        (self.root / 'src/animator/create_animator_dom.rs').unlink()
        self.write('src/lib.rs', 'mod animator;\n// mod motion;\n')
        self.assertCountEqual(check(self.root), [
            'src/motion/roles.rs: missing required Rust runtime source',
            'src/animator/create_animator_dom.rs: missing required Rust runtime source',
            'src/lib.rs: missing Rust module declaration for motion',
        ])

    def test_bundler_compatibility_check_rejects_mixed_rust_tree(self):
        self.write('src/motion/legacy.js', 'export const legacy = true;\n')
        diagnostics = io.StringIO()
        with patch.object(bundle, 'ROOT', self.root), patch('sys.argv', ['bundle', '--check']), \
                redirect_stderr(diagnostics), self.assertRaises(SystemExit) as failure:
            bundle.main()
        self.assertEqual(failure.exception.code, 1)
        self.assertEqual(diagnostics.getvalue(),
                         'src/motion/legacy.js: authored script file in production source\n')


if __name__ == '__main__':
    unittest.main()
