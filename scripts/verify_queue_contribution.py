#!/usr/bin/env python3
"""Run focused tests against the staged queue contribution."""

import argparse
import os
import shutil
import signal
import socket
import subprocess
import tempfile
import time
from contextlib import ExitStack, contextmanager
from pathlib import Path
from urllib.error import URLError
from urllib.request import urlopen


BROWSER_TARGETS = {
    "aspect_ratio": ("aspect_ratio", "ASPECT_RATIO_URL"),
    "code": ("code_patterns", "CODE_URL"),
    "heading": ("heading_patterns", "HEADING_URL"),
    "interactive_card_boundaries": ("interactive_card_boundaries", "INTERACTIVE_CARD_BOUNDARIES_URL"),
    "selectable_card_forced_colors": ("interactive_card_boundaries", "INTERACTIVE_CARD_BOUNDARIES_URL"),
    "stack": ("stack", "STACK_URL"),
    "stack_patterns": ("stack", "STACK_URL"),
    "stack_raster": ("stack", "STACK_URL"),
    "stack_toast": ("stack", "STACK_URL"),
    "text": ("text_patterns", "TEXT_URL"),
}
MANUAL_SUITES = {"stack_published", "tooltip_safari"}


def selection(changed, candidates):
    owners = set()
    implementation = False
    browser_required = False
    for file in changed:
        path = Path(file)
        parts = path.parts
        if parts[0] in {"src", "examples"}:
            implementation = True
            browser_required |= path.suffix == ".js"
            if path.stem not in {"component", "mod", "lib", "showcase"}:
                owners.add(path.stem)
            if len(parts) > 2 and parts[1] != "showcase":
                owners.add(parts[1])
        if parts[:3] == ("assets", "styles", "components"):
            implementation = True
            browser_required = True
            owners.add(path.stem.replace("-", "_"))

    rust, browser = set(), set()
    for file in candidates:
        path = Path(file)
        if path.parent != Path("tests") or not file.endswith((".rs", ".browser.mjs")):
            continue
        name = path.name.removesuffix(".rs").removesuffix(".browser.mjs")
        if file not in changed and name not in owners:
            continue
        if file.endswith(".rs"):
            rust.add(name)
        elif name not in MANUAL_SUITES:
            browser.add(name)
    return implementation, browser_required, sorted(rust), sorted(browser)


def probe(url):
    try:
        with urlopen(url, timeout=1) as response:
            return response.status == 200
    except (OSError, URLError):
        return False


def wait_for(process, url, log, marker=None, timeout=240):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline and process.poll() is None:
        if (marker is None or marker in log.read_text(errors="replace")) and probe(url):
            return
        time.sleep(1)
    raise RuntimeError(f"Preview or browser did not start: {url}\n{log.read_text(errors='replace')[-4000:]}")


def stop(process):
    if process.poll() is not None:
        return
    os.killpg(process.pid, signal.SIGTERM)
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        os.killpg(process.pid, signal.SIGKILL)
        process.wait()


@contextmanager
def preview(example, env, temp):
    with socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        port = listener.getsockname()[1]
    url = f"http://127.0.0.1:{port}"
    log = temp / "preview.log"
    with log.open("w") as output:
        server = subprocess.Popen(
            ["dx", "serve", "--example", example, "--web", "--locked", "--offline",
             "--addr", "127.0.0.1", "--port", str(port), "--open", "false", "--watch", "false"],
            stdout=output, stderr=subprocess.STDOUT, env=env, start_new_session=True,
        )
        try:
            wait_for(server, url, log, "Build completed")
            yield url
        finally:
            stop(server)


def wait_for_chrome(process, profile, log, timeout=30):
    active_port = profile / "DevToolsActivePort"
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline and process.poll() is None:
        try:
            port_line, newline, _ = active_port.read_bytes().partition(b"\n")
        except FileNotFoundError:
            pass
        else:
            # An incomplete write must not send the probe to a partial port number.
            port = int(port_line) if newline and port_line.isdigit() else 0
            if 0 < port <= 65535:
                cdp_url = f"http://127.0.0.1:{port}"
                if probe(f"{cdp_url}/json/version"):
                    return cdp_url
        time.sleep(0.1)
    raise RuntimeError(
        f"Chrome CDP did not become ready via {active_port}\n{log.read_text(errors='replace')[-4000:]}"
    )


@contextmanager
def launch_chrome(temp, env):
    executable = env.get("CHROME_BIN") or shutil.which("google-chrome") or (
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    )
    profile = temp / "chrome"
    log = temp / "chrome.log"
    with log.open("w") as output:
        chrome = subprocess.Popen(
            [executable, "--headless=new", "--remote-debugging-address=127.0.0.1",
             "--remote-debugging-port=0", f"--user-data-dir={profile}", "about:blank"],
            stdout=output, stderr=subprocess.STDOUT, start_new_session=True,
        )
        try:
            yield wait_for_chrome(chrome, profile, log)
        finally:
            stop(chrome)


def run_browser_suite(name, example, env):
    print(f"Browser: {name} ({example})", flush=True)
    # This static matrix performs 104 compositor captures. Its process resource
    # budget is not a product latency assertion; keep every pixel check intact.
    timeout = 120 if name == "table_header_cell_closure" else 75
    subprocess.run(["node", f"tests/{name}.browser.mjs"], check=True, timeout=timeout, env=env)


def run_browser(suites, env):
    groups = {}
    for name in suites:
        example, variable = BROWSER_TARGETS.get(name, ("showcase", "SHOWCASE_URL"))
        groups.setdefault(example, []).append((name, variable))
    with tempfile.TemporaryDirectory() as directory, ExitStack() as browser_stack:
        temp = Path(directory)
        cdp_url = None
        for example, tests in groups.items():
            with preview(example, env, temp) as url:
                if cdp_url is None:
                    cdp_url = browser_stack.enter_context(launch_chrome(temp, env))
                for name, variable in tests:
                    run_browser_suite(name, example, {**env, variable: url, "CDP_URL": cdp_url})


def git_paths(*args):
    return set(subprocess.check_output(["git", *args, "-z"], text=True).split("\0")) - {""}


def verify_selection(changed, tracked, name="staged contribution"):
    implementation, browser_required, rust, browser = selection(changed, tracked)
    if browser_required and not browser:
        raise ValueError(f"No focused browser suite selected for JS or CSS changes in {name}. Add a browser regression test.")
    if implementation and not rust and not browser:
        raise ValueError(f"No focused suite selected for {name}. Add a Rust or browser regression test.")
    return rust, browser


def git_text(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def verify_batch_coverage(tracked):
    merge_head = Path(git_text("rev-parse", "--git-path", "MERGE_HEAD"))
    if not merge_head.is_file():
        return
    tips = merge_head.read_text().splitlines()
    if len(tips) < 2:
        return
    # A neighbor's test must not make an untested assignment eligible.
    for tip in tips:
        base = git_text("merge-base", "HEAD", tip)
        changed = git_paths("diff", "--no-renames", "--name-only", base, tip)
        verify_selection(changed, tracked, f"batch contribution {tip[:8]}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--list", action="store_true", help="List selected suites without running them.")
    args = parser.parse_args()
    changed = git_paths("diff", "--cached", "--no-renames", "--name-only")
    tracked = git_paths("ls-files", "tests")
    try:
        verify_batch_coverage(tracked)
        rust, browser = verify_selection(changed, tracked)
    except ValueError as error:
        parser.exit(1, f"{error}\n")
    print(f"Focused Rust: {', '.join(rust) or 'none'}; browser: {', '.join(browser) or 'none'}", flush=True)
    if args.list:
        return
    env = {**os.environ, "CARGO_INCREMENTAL": "0", "CARGO_BUILD_JOBS": "2",
           "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0",
           "CARGO_TARGET_DIR": str(Path.cwd() / "target")}
    if rust:
        subprocess.run(["cargo", "test", "--locked", "--offline", *(
            arg for name in rust for arg in ("--test", name)
        )], check=True, env=env)
    if browser:
        run_browser(browser, env)


if __name__ == "__main__":
    def interrupted(_signal, _frame):
        raise SystemExit("Verification interrupted.")

    signal.signal(signal.SIGTERM, interrupted)
    main()
