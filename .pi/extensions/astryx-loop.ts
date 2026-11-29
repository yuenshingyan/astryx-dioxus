import { mkdtemp, rmdir, statfs } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const ORIGIN = /^(?:https:\/\/github\.com\/|git@github\.com:)yuenshingyan\/astryx-dioxus(?:\.git)?$/;
const PIN = "476a3153417dbf75c565f7df05b0784e94ddd59e";
const PLAN = ".pi/astryx-batches.json";
const WORKER_LIMIT = 10;
const MIN_FREE_BYTES = 2 * 1024 ** 3;
const BUNDLE = "assets/astryx.css";

type Task = { component: string; task: string };
type Worker = { task: Task; path: string; tip?: string; reason?: string };
type Run = { stop: boolean; abort: AbortController; job?: Promise<void> };

function parsePlan(text: string): Task[][] {
  const plan = JSON.parse(text);
  if (!Array.isArray(plan) || plan.length < 1 || plan.length > 30) throw new Error("The plan needs 1–30 batches.");
  return plan.map((batch) => {
    if (!Array.isArray(batch) || batch.length < 1 || batch.length > WORKER_LIMIT) {
      throw new Error(`Each batch needs 1–${WORKER_LIMIT} assignments.`);
    }
    const names = new Set<string>();
    for (const item of batch) {
      if (typeof item?.component !== "string" || !/^[A-Za-z][A-Za-z0-9]*$/.test(item.component) ||
          typeof item.task !== "string" || !item.task.trim() || names.has(item.component)) {
        throw new Error("Each assignment needs a unique checklist component ID and a nonempty task.");
      }
      names.add(item.component);
    }
    return batch;
  });
}

function components(text: string): Map<string, boolean> {
  const boundary = text.indexOf("\n## Supporting Hooks");
  if (boundary < 0) throw new Error("Could not locate the component checklist boundary.");
  const entries = new Map<string, boolean>();
  for (const match of text.slice(0, boundary).matchAll(/^- \[([ x])\] \*\*\[[^\n]+?\]\(https:\/\/astryx\.atmeta\.com\/components\/([A-Za-z0-9]+)\)/gm)) {
    entries.set(match[2], match[1] === " ");
  }
  if (!entries.size) throw new Error("Could not read any component entries.");
  return entries;
}

const short = (sha: string) => sha.slice(0, 8);
const openCount = (entries: Map<string, boolean>) => [...entries.values()].filter(Boolean).length;
const failure = (error: unknown) => error instanceof Error ? error.message : String(error);

function prompt(task: Task): string {
  return [
    `Implement missing behavior for ${task.component} only.`, task.task,
    "Read AGENTS.md, README.md, and the component entry in COMPONENT_CHECKLIST.md.",
    `Compare the implementation against upstream revision ${PIN}.`,
    "Work only in this worktree. Do not create other workers or worktrees.",
    "Keep existing APIs, dependencies, ownership, diagnostics, and CSS cascade order.",
    "Do not make unrelated fixes, cleanup changes, or test-only changes.",
    "Regenerate the CSS bundle if you edit CSS. Use rustfmt on changed Rust files.",
    "Do not run Cargo builds or start browser sessions. The coordinator checks the combined batch.",
    "Keep incomplete checklist entries open. Document the exact remaining requirements.",
    "Commit substantive implementation locally. Do not push or merge.",
    "If blocked, make no placeholder commit. End with a short result and name the exact blocker.",
  ].join("\n");
}

export default function (pi: ExtensionAPI) {
  let active: Run | undefined;

  async function exec(cwd: string, command: string, args: string[], timeout = 15_000, signal?: AbortSignal) {
    return pi.exec(command, args, { cwd, timeout, signal, maxBuffer: 2 * 1024 * 1024 });
  }

  async function checked(cwd: string, command: string, args: string[], timeout?: number, signal?: AbortSignal) {
    const result = await exec(cwd, command, args, timeout, signal);
    if (result.code !== 0) {
      const detail = (result.stderr.trim() || result.stdout.trim()).slice(-1500);
      throw new Error(`${command} ${args[0]} failed${detail ? `: ${detail}` : "."}`);
    }
    return result.stdout.trim();
  }

  const git = (cwd: string, ...args: string[]) => checked(cwd, "git", args);
  const checklist = async (root: string, ref: string) => components(await git(root, "show", `${ref}:COMPONENT_CHECKLIST.md`));

  async function checkCheckout(root: string, branch: string, head: string) {
    if (await git(root, "branch", "--show-current") !== branch || await git(root, "rev-parse", "HEAD") !== head ||
        await git(root, "status", "--porcelain")) {
      throw new Error("The current branch or checkout changed. The batch was not applied.");
    }
  }

  async function runWorker(worker: Worker, base: string, ctx: ExtensionContext, signal: AbortSignal) {
    try {
      const result = await exec(worker.path, "pi-bolt", [
        "-p", "--no-session", "--no-extensions", "--no-mcp", "--no-skills", "--no-prompt-templates",
        ...(ctx.model ? ["--provider", ctx.model.provider, "--model", ctx.model.id] : []),
        "--thinking", "medium", "--tools", "read,bash,edit,write,grep,find", prompt(worker.task),
      ], 20 * 60_000, signal);
      const tip = await git(worker.path, "rev-parse", "HEAD");
      if (result.code !== 0) throw new Error(`worker exited with code ${result.code}`);
      if (tip === base) throw new Error(result.stdout.trim().slice(-350) || "no implementation committed");
      if (await git(worker.path, "status", "--porcelain")) throw new Error("worker left uncommitted files");
      await git(worker.path, "merge-base", "--is-ancestor", base, tip);
      await git(worker.path, "diff", "--check", base, tip);
      const files = (await git(worker.path, "diff", "--name-only", base, tip)).split("\n");
      if (!files.some((p) => /^(src|assets\/styles|examples)\//.test(p))) throw new Error("no implementation files changed");
      if (files.some((p) => !/^(src\/|tests\/|examples\/|docs\/|assets\/styles\/|assets\/astryx\.css$|README\.md$|THIRD_PARTY_NOTICES\.md$|COMPONENT_CHECKLIST\.md$)/.test(p) || p === "assets/styles/order.txt")) {
        throw new Error("worker changed files outside the migration scope");
      }
      worker.tip = tip;
    } catch (error) {
      worker.reason = failure(error);
    }
  }

  async function stage(path: string, workers: Worker[]) {
    const accepted: Worker[] = [];
    for (const worker of workers) {
      if (!worker.tip) continue;
      const merge = await exec(path, "git", ["merge", "--no-ff", "--no-commit", worker.tip]);
      if (merge.code !== 0) {
        const conflicts = await git(path, "diff", "--name-only", "--diff-filter=U");
        if (conflicts === BUNDLE) {
          // The source CSS merged. Rebuild the generated file from the merged sources.
          await checked(path, "python3", ["scripts/bundle_styles.py"]);
          await git(path, "add", BUNDLE);
        } else {
          await git(path, "merge", "--abort");
          worker.reason = `integration conflict: ${conflicts.replaceAll("\n", ", ") || merge.stderr.trim()}`;
          continue;
        }
      }
      await git(path, "commit", "-m", `feat: integrate ${worker.task.component} migration`);
      accepted.push(worker);
    }
    return accepted;
  }

  function report(ctx: ExtensionContext, text: string) {
    if (ctx.hasUI) pi.sendMessage({ customType: "astryx-batch", content: text, display: true }, { triggerTurn: false });
    else ctx.ui.notify(text);
  }

  async function batch(root: string, branch: string, head: string, tasks: Task[], number: number, run: Run, ctx: ExtensionContext) {
    const disk = await statfs(tmpdir());
    if (disk.bavail * disk.bsize < MIN_FREE_BYTES) throw new Error("Less than 2 GiB of temporary storage is free.");
    const dir = await mkdtemp(join(tmpdir(), "astryx-batch-"));
    const workers: Worker[] = [];
    const integration = join(dir, "integration");
    let applied = false;
    let workerCount = 0;
    let summary = "";
    try {
      for (const task of tasks) {
        run.abort.signal.throwIfAborted();
        const path = join(dir, task.component);
        await git(root, "worktree", "add", "--detach", path, head);
        workers.push({ task, path });
      }
      ctx.ui.setStatus("astryx-loop", `Astryx batch ${number}: 0/${tasks.length} workers finished`);
      await Promise.all(workers.map(async (worker) => {
        await runWorker(worker, head, ctx, run.abort.signal);
        ctx.ui.setStatus("astryx-loop", `Astryx batch ${number}: ${++workerCount}/${tasks.length} workers finished`);
      }));
      run.abort.signal.throwIfAborted();
      if (!workers.some((w) => w.tip)) throw new Error("No worker produced an eligible commit.");
      await checkCheckout(root, branch, head);
      await git(root, "worktree", "add", "--detach", integration, head);
      const accepted = await stage(integration, workers);
      if (!accepted.length) throw new Error("No worker commit could be integrated.");
      const tip = await git(integration, "rev-parse", "HEAD");
      const before = await checklist(root, head);
      const after = await checklist(integration, tip);
      if ([...before.keys()].some((name) => !after.has(name))) throw new Error("The batch removed a component checklist entry.");
      ctx.ui.setStatus("astryx-loop", `Astryx batch ${number}: checking integration`);
      await git(integration, "diff", "--check", head, tip);
      await checked(integration, "python3", ["scripts/bundle_styles.py", "--check"]);
      await checked(integration, "cargo", ["fmt", "--check"], 60_000, run.abort.signal);
      await checked(integration, "env", ["CARGO_INCREMENTAL=0", "CARGO_BUILD_JOBS=2", "CARGO_PROFILE_DEV_DEBUG=0", "cargo", "check",
        "--locked", "--offline", "--target-dir", join(integration, "target"), "--target", "wasm32-unknown-unknown", "--examples"], 8 * 60_000, run.abort.signal);
      if (await git(integration, "status", "--porcelain")) throw new Error("Integration checks changed the checkout.");
      const remoteOpen = openCount(await checklist(root, "origin/main"));
      const closed = [...before].filter(([name, open]) => open && after.get(name) === false).map(([name]) => name);
      run.abort.signal.throwIfAborted();
      if (!ctx.isIdle() || ctx.hasPendingMessages()) throw new Error("Another session turn is active. The batch was not applied.");
      await checkCheckout(root, branch, head);
      await git(root, "merge", "--ff-only", tip);
      applied = true;
      summary = `Applied ${short(tip)}. Checks passed: format, CSS bundle, whitespace, WASM examples. Browser review not run.\n` +
        `Checklist closures recorded: ${closed.join(", ") || "none"}. Open: ${openCount(after)} local, ${remoteOpen} on last fetched origin/main.`;
      return tip;
    } catch (error) {
      summary = `Not applied: ${failure(error)}`;
      return head;
    } finally {
      // Never force-remove a worktree. Preserve failed, conflicting, or uncommitted work.
      const retained: string[] = [];
      for (const worker of workers) {
        const canRemove = (applied && worker.tip && !worker.reason) ||
          (!worker.tip && await git(worker.path, "rev-parse", "HEAD").catch(() => "") === head);
        if (!canRemove || (await exec(root, "git", ["worktree", "remove", worker.path])).code !== 0) retained.push(worker.path);
      }
      const hasIntegration = (await exec(integration, "git", ["rev-parse", "HEAD"]).catch(() => ({ code: 1 }))).code === 0;
      if (hasIntegration) {
        // The dedicated target holds only build artifacts, even when a check fails.
        const cleanup = await exec(integration, "cargo", ["clean", "--target-dir", join(integration, "target")], 60_000);
        if (!applied || cleanup.code !== 0 || (await exec(root, "git", ["worktree", "remove", integration])).code !== 0) retained.push(integration);
      }
      await rmdir(dir).catch(() => {});
      report(ctx, `Astryx batch ${number}\n${summary}\n${workers.map((w) => `- ${w.task.component}: ${w.reason ?? short(w.tip ?? head)}`).join("\n")}` +
        (retained.length ? `\nPreserved worktrees: ${retained.join(", ")}` : ""));
    }
  }

  async function loop(ctx: ExtensionContext, limit: number | undefined, run: Run) {
    try {
      const root = await git(ctx.cwd, "rev-parse", "--show-toplevel");
      if (!ORIGIN.test(await git(root, "remote", "get-url", "origin"))) throw new Error("Open the Astryx Dioxus repository first.");
      const branch = await git(root, "branch", "--show-current");
      if (!branch || branch === "main" || branch === "master") throw new Error("Switch to a migration task branch first.");
      let head = await git(root, "rev-parse", "HEAD");
      await checkCheckout(root, branch, head);
      const plan = parsePlan(await git(root, "show", `${head}:${PLAN}`));
      const known = await checklist(root, head);
      for (const task of plan.flat()) if (!known.has(task.component)) throw new Error(`Unknown checklist component: ${task.component}`);
      for (const [index, tasks] of plan.slice(0, limit ?? plan.length).entries()) {
        if (run.stop) break;
        await checkCheckout(root, branch, head);
        const state = await checklist(root, head);
        const remaining = tasks.filter((task) => state.get(task.component));
        if (!remaining.length) continue;
        const next = await batch(root, branch, head, remaining, index + 1, run, ctx);
        if (next === head) break;
        head = next;
      }
    } catch (error) {
      ctx.ui.notify(`Astryx batch runner stopped: ${failure(error)}`, "warning");
    } finally {
      active = undefined;
      ctx.ui.setStatus("astryx-loop", undefined);
    }
  }

  pi.registerCommand("astryx-loop", {
    description: "Run the committed Astryx batch plan locally",
    handler: async (args, ctx) => {
      if (active || !ctx.isIdle() || ctx.hasPendingMessages()) {
        ctx.ui.notify("Wait for the current run to finish.", "warning");
        return;
      }
      const count = args.trim();
      if (count && (!/^\d+$/.test(count) || Number(count) < 1 || Number(count) > 30)) {
        ctx.ui.notify("Usage: /astryx-loop [1-30]", "warning");
        return;
      }
      const run = { stop: false, abort: new AbortController() } as Run;
      active = run;
      run.job = loop(ctx, count ? Number(count) : undefined, run);
    },
  });

  pi.registerCommand("astryx-stop", {
    description: "Finish the current batch without starting another",
    handler: async (_args, ctx) => {
      if (active) active.stop = true;
      ctx.ui.notify(active ? "The current batch may finish. No new batch will start." : "No Astryx batch is running.");
    },
  });

  pi.on("session_shutdown", async () => {
    const run = active;
    if (!run) return;
    run.stop = true;
    run.abort.abort();
    await run.job;
  });
}
