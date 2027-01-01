#!/usr/bin/env python3
"""Check Rust runtime source ownership and direct authored-JavaScript bridges.

This is a source check, not Rust name resolution, macro expansion, or a runtime audit.
"""

import re
import sys
from pathlib import Path, PurePosixPath

ROOT = Path(__file__).resolve().parents[1]
SOURCE_ROOTS = ("src", "examples", "assets")
SCRIPT_SUFFIXES = frozenset({".js", ".mjs", ".cjs", ".jsx", ".ts", ".mts", ".cts", ".tsx"})
OWNER_MODULES = {
    "src/lib.rs": ("animator", "motion"),
    "src/animator/mod.rs": ("create_animator", "create_animator_dom"),
    "src/motion/mod.rs": ("animator", "bezier", "coast", "decay", "frame_block",
                          "linear_easing", "presentation", "reduced_motion_plan",
                          "resolve_motion", "role_value", "roles", "spring", "theme_tempo",
                          "theme_timing", "uikit"),
    "src/motion/uikit/mod.rs": ("progress_bar", "scroll", "springs", "timing"),
}
REQUIRED_RUNTIME_FILES = (
    *OWNER_MODULES,
    *(f"{PurePosixPath(owner).parent}/{module}.rs"
      for owner, modules in OWNER_MODULES.items() if owner != "src/lib.rs"
      for module in modules if module != "uikit"),
    "src/utils/shared_realm.rs",
    "src/layer/anchor_name.rs",
    "src/layer/truncation_presentation.rs",
    "examples/create_animator.rs",
    "examples/motion_foundation.rs",
    "examples/rust_animator.rs",
    "examples/showcase.rs",
)

# Ignore comments and literals, including nested block comments and raw strings,
# without changing offsets. Char literals must not consume Rust lifetimes.
NON_CODE = re.compile(
    r'//[^\n]*|/\*|(?<!\w)(?:br|cr|r)(?P<hashes>\#*)"'
    r'|(?<!\w)(?:b|c)?"(?:\\[\s\S]|[^"\\])*"'
    r"|(?<!\w)b?'(?:\\(?:u\{[\da-fA-F_]+\}|x[\da-fA-F]{2}|[^\n])|[^'\\\n])'"
)
BLOCK_DELIMITER = re.compile(r"/\*|\*/")
RUST_BRIDGES = (
    (re.compile(r"\b(?:document|js_sys)\s*::\s*(?:eval\b|\{[^{};]*\beval\b)"),
     "JavaScript evaluation bridge"),
    (re.compile(r"\bFunction\s*::\s*new(?:_no_args|_with_args)?\b"),
     "JavaScript Function constructor"),
)
ATTRIBUTE = re.compile(r"#\s*!?\s*\[[^\]]*\]")
BINDGEN = re.compile(r"\bwasm_bindgen\s*\((?P<options>[^()]*)\)")
PROGRAM_OPTION = re.compile(r"(?:^|,)\s*(?P<name>inline_js|module|raw_module)\s*=")
SCRIPT_MACRO = re.compile(r"\b(?:asset|include_str|include_bytes)\s*!\s*[({\[]\s*(?P<literal>@)")
SCRIPT_PATH = re.compile(r"\.(?:" + "|".join(sorted(s[1:] for s in SCRIPT_SUFFIXES)) + r")(?:[?#]|$)", re.I)


def has_rust_source_owners(root):
    """Identify a Rust checkout even if parts of its runtime are missing."""
    return any((root / path).exists() for path in ("Cargo.toml", *OWNER_MODULES))


def mask_rust(source):
    parts = []
    literals = {}
    offset = 0
    while match := NON_CODE.search(source, offset):
        start, end = match.span()
        parts.append(source[offset:start])
        marker = match.group()
        if marker == "/*":
            depth = 1
            while depth and (delimiter := BLOCK_DELIMITER.search(source, end)):
                end = delimiter.end()
                depth += 1 if delimiter.group() == "/*" else -1
            if depth:
                end = len(source)
        elif match["hashes"] is not None:
            terminator = '"' + match["hashes"]
            closing = source.find(terminator, end)
            end = len(source) if closing == -1 else closing + len(terminator)
        masked = re.sub(r"[^\n]", " ", source[start:end])
        if not marker.startswith(("//", "/*")):
            literals[start] = source[start:end]
            masked = "@" + masked[1:]
        parts.append(masked)
        offset = end
    parts.append(source[offset:])
    return "".join(parts), literals


def rust_bridge_violations(code, literals):
    for pattern, description in RUST_BRIDGES:
        for match in pattern.finditer(code):
            yield match.start(), description
    for attr in ATTRIBUTE.finditer(code):
        for binding in BINDGEN.finditer(attr.group()):
            for option in PROGRAM_OPTION.finditer(binding["options"]):
                offset = attr.start() + binding.start("options") + option.start("name")
                yield offset, f"wasm_bindgen {option['name']} loads authored JavaScript"
    for match in SCRIPT_MACRO.finditer(code):
        literal = literals.get(match.start("literal"), "")
        if '"' in literal and SCRIPT_PATH.search(literal.split('"', 1)[1].rstrip('"#')):
            yield match.start(), f"JavaScript source included from {literal}"


def check(root):
    errors = [f"{path}: missing required Rust runtime source"
              for path in REQUIRED_RUNTIME_FILES if not (root / path).is_file()]
    for scope in SOURCE_ROOTS:
        for path in sorted((root / scope).rglob("*")):
            if not path.is_file():
                continue
            relative = path.relative_to(root).as_posix()
            if path.suffix.lower() in SCRIPT_SUFFIXES:
                errors.append(f"{relative}: authored script file in production source")
            elif path.suffix == ".rs":
                code, literals = mask_rust(path.read_text(encoding="utf-8"))
                for module in OWNER_MODULES.get(relative, ()):
                    if not re.search(rf"\bmod\s+{module}\s*;", code):
                        errors.append(f"{relative}: missing Rust module declaration for {module}")
                for offset, description in sorted(rust_bridge_violations(code, literals)):
                    line = code.count("\n", 0, offset) + 1
                    errors.append(f"{relative}:{line}: {description}")
    return errors


def main(root=ROOT):
    errors = check(root)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
