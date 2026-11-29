import { mkdtemp, rmdir, statfs } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const ORIGIN = /^(?:https:\/\/github\.com\/|git@github\.com:)yuenshingyan\/astryx-dioxus(?:\.git)?$/;
const PIN = "476a3153417dbf75c565f7df05b0784e94ddd59e";
const PLAN = ".pi/astryx-batches.json";
const WORKER_LIMIT = 10;
const REPAIR_LIMIT = 2;
const MIN_FREE_BYTES = 2 * 1024 ** 3;
const BUNDLE = "assets/astryx.css";

type Requirement = { id: string; text: string };
type Entry = { open: boolean; kind: "component" | "support"; tasks: Requirement[]; block: string };
type Assignment = { id: string; hold?: string; tasks: Requirement[] };
type Task = { agent: string; component: string; requirements: Requirement[] };
type Worker = { task: Task; path: string; tip?: string; reason?: string };
type Run = { stop: boolean; abort: AbortController; job?: Promise<void> };

function parsePlan(text: string, checklist: Map<string, Entry>): Map<string, Assignment[]> {
  const plan = JSON.parse(text);
  const queues: Map<string, Assignment[]> = new Map();
  if (plan.version !== 1 || plan.upstream !== PIN || !plan.agents || Object.keys(plan.agents).length !== WORKER_LIMIT) {
    throw new Error("Invalid Astryx task index. Regenerate it from the checklist.");
  }
  const indexed = new Map<string, Assignment>();
  for (let i = 1; i <= WORKER_LIMIT; i++) {
    const agent = `agent-${String(i).padStart(2, "0")}`;
    const queue = plan.agents[agent];
    if (!Array.isArray(queue)) throw new Error(`Missing queue for ${agent}.`);
    for (const entry of queue) {
      if (!checklist.has(entry.id) || indexed.has(entry.id) || !Array.isArray(entry.tasks) ||
          entry.tasks.some((task: Requirement) => typeof task?.text !== "string" || typeof task.id !== "string")) {
        throw new Error(`Invalid assignment in ${agent}: ${entry.id}.`);
      }
      indexed.set(entry.id, entry);
    }
    queues.set(agent, queue);
  }
  for (const [id, entry] of checklist) {
    const assigned = indexed.get(id);
    if ((entry.open || entry.tasks.length) && (!assigned || entry.tasks.some((task) =>
      !assigned.tasks.some((item) => item.id === task.id && item.text === task.text)))) {
      throw new Error(`Task index is stale at ${id}. Regenerate and commit it before restarting.`);
    }
  }
  return queues;
}

function components(text: string): Map<string, Entry> {
  if (!text.includes("\n## Supporting Hooks and Utilities")) throw new Error("Could not locate the component checklist boundary.");
  const entries = new Map<string, Entry>();
  let kind: Entry["kind"] = "component";
  let current: Entry | undefined;
  let id = "";
  let ordinal = 0;
  for (const line of text.split("\n")) {
    if (line.startsWith("## ")) {
      if (line === "## Supporting Hooks and Utilities") kind = "support";
      current = undefined;
    }
    const parent = line.match(/^- \[([ x])\] \*\*\[[^\n]+?\]\(https:\/\/astryx\.atmeta\.com\/components\/([A-Za-z0-9]+)\)/);
    if (parent) {
      id = parent[2];
      if (entries.has(id)) throw new Error(`Duplicate checklist entry: ${id}.`);
      current = { open: parent[1] === " ", kind, tasks: [], block: "" };
      entries.set(id, current);
      ordinal = 0;
    }
    if (!current) continue;
    current.block += `${line}\n`;
    const task = line.match(/^\s+- \[([ x])\] (.+)$/);
    if (task) {
      ordinal++;
      if (task[1] === " ") current.tasks.push({ id: `${id}:${String(ordinal).padStart(2, "0")}`, text: task[2] });
    }
  }
  if (!entries.size) throw new Error("Could not read any component entries.");
  return entries;
}

const short = (sha: string) => sha.slice(0, 8);
const openCount = (entries: Map<string, Entry>) => [...entries.values()].filter((entry) => entry.kind === "component" && entry.open).length;
const failure = (error: unknown) => error instanceof Error ? error.message : String(error);

function prompt(task: Task): string {
  return [
    `Your sub-agent ID is ${task.agent}. Implement missing behavior for ${task.component} only.`,
    "Work only on the requirements below. Do not claim tasks from other IDs.",
    ...task.requirements.map(({ id, text }) => `- ${id}: ${text}`),
    "Read AGENTS.md, README.md, and your assigned entry in COMPONENT_CHECKLIST.md.",
    "Do not change other checklist entries. Do not implement requirements that only need verification.",
    `Compare the implementation against upstream revision ${PIN}.`,
    "Work only in this worktree. Do not create other workers or worktrees.",
    "Keep existing APIs, dependencies, ownership, diagnostics, and CSS cascade order.",
    "Do not make unrelated fixes, cleanup changes, or test-only changes.",
    "Regenerate the CSS bundle if you edit CSS. Use rustfmt on changed Rust files.",
    "Do not run Cargo builds or start browsers. The coordinator checks your commit separately.",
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
      throw new Error(`${command === "env" ? "WASM example check" : `${command} ${args[0]}`} failed${detail ? `: ${detail}` : "."}`);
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

  async function runWorker(worker: Worker, base: string, ctx: ExtensionContext, signal: AbortSignal, repair?: string) {
    const previousTip = worker.tip;
    worker.tip = undefined;
    worker.reason = undefined;
    try {
      const result = await exec(worker.path, "pi-bolt", [
        "-p", "--no-session", "--no-extensions", "--no-mcp", "--no-skills", "--no-prompt-templates",
        ...(ctx.model ? ["--provider", ctx.model.provider, "--model", ctx.model.id] : []),
        "--thinking", "medium", "--tools", "read,bash,edit,write,grep,find",
        prompt(worker.task) + (repair ? `\n\nRepair the following check failure in your existing implementation. Keep your original scope. Commit the repair. Do not merge the integration checkpoint into your worktree.\n${repair}` : ""),
      ], 20 * 60_000, signal);
      const tip = await git(worker.path, "rev-parse", "HEAD");
      if (result.code !== 0) throw new Error(`worker exited with code ${result.code}`);
      if (tip === base || tip === previousTip) throw new Error(result.stdout.trim().slice(-350) || "no new implementation commit");
      if (await git(worker.path, "status", "--porcelain")) throw new Error("worker left uncommitted files");
      await git(worker.path, "merge-base", "--is-ancestor", base, tip);
      await git(worker.path, "diff", "--check", base, tip);
      const before = await checklist(worker.path, base);
      const after = await checklist(worker.path, tip);
      if (before.size !== after.size || [...before].some(([id, entry]) =>
        !after.has(id) || (id !== worker.task.component && after.get(id)?.block !== entry.block))) {
        throw new Error("worker changed checklist entries outside its assigned component");
      }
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

  async function verify(path: string, signal: AbortSignal) {
    signal.throwIfAborted();
    await git(path, "diff", "--cached", "--check");
    await checked(path, "python3", ["scripts/bundle_styles.py", "--check"], undefined, signal);
    await checked(path, "cargo", ["fmt", "--check"], 60_000, signal);
    await checked(path, "env", ["CARGO_INCREMENTAL=0", "CARGO_BUILD_JOBS=2", "CARGO_PROFILE_DEV_DEBUG=0", "cargo", "check",
      "--locked", "--offline", "--target-dir", join(path, "target"), "--target", "wasm32-unknown-unknown", "--examples"], 8 * 60_000, signal);
  }

  async function stage(path: string, worker: Worker, tip: string, signal: AbortSignal) {
    signal.throwIfAborted();
    const merge = await exec(path, "git", ["merge", "--no-ff", "--no-commit", tip]);
    // Failure without MERGE_HEAD is an integration error, not a worker repair.
    await git(path, "rev-parse", "--verify", "MERGE_HEAD");
    try {
      if (merge.code !== 0) {
        const conflicts = await git(path, "diff", "--name-only", "--diff-filter=U");
        if (conflicts !== BUNDLE) throw new Error(`Integration conflict: ${conflicts.replaceAll("\n", ", ") || merge.stderr.trim()}`);
        // Regenerate the bundle only when all source files merged cleanly.
        await checked(path, "python3", ["scripts/bundle_styles.py"], undefined, signal);
        await git(path, "add", BUNDLE);
      }
      await verify(path, signal);
      signal.throwIfAborted();
    } catch (error) {
      await git(path, "merge", "--abort");
      signal.throwIfAborted();
      return { reason: failure(error) };
    }
    await git(path, "commit", "-m", `feat: integrate ${worker.task.component} migration`);
    return { tip: await git(path, "rev-parse", "HEAD") };
  }

  function report(ctx: ExtensionContext, text: string) {
    if (ctx.hasUI) pi.sendMessage({ customType: "astryx-batch", content: text, display: true }, { triggerTurn: false });
    else ctx.ui.notify(text);
  }

  async function runQueues(root: string, branch: string, start: string, queues: Map<string, Assignment[]>,
    limit: number | undefined, run: Run, ctx: ExtensionContext) {
    const disk = await statfs(tmpdir());
    if (disk.bavail * disk.bsize < MIN_FREE_BYTES) throw new Error("Less than 2 GiB of temporary storage is free.");
    const dir = await mkdtemp(join(tmpdir(), "astryx-batch-"));
    const integration = join(dir, "integration");
    const signal = run.abort.signal;
    let head = start;
    let tail: Promise<unknown> = Promise.resolve();
    let fatal: Error | undefined;
    let hasIntegration = false;
    let running = queues.size;

    function stopRun(error: unknown) {
      if (!signal.aborted) {
        fatal = error instanceof Error ? error : new Error(String(error));
        run.abort.abort(fatal);
      }
    }

    function integrate(worker: Worker, tip: string, attempt: number) {
      const next = tail.then(async () => {
        signal.throwIfAborted();
        await checkCheckout(root, branch, head);
        const checkpoint = head;
        ctx.ui.setStatus("astryx-loop", `Checking ${worker.task.agent} / ${worker.task.component} (${attempt + 1}/${REPAIR_LIMIT + 1}); ${running} queues active`);
        const result = await stage(integration, worker, tip, signal);
        if (!result.tip) return { checkpoint, reason: result.reason };
        const before = await checklist(root, checkpoint);
        const after = await checklist(integration, result.tip);
        await git(integration, "diff", "--check", checkpoint, result.tip);
        if (await git(integration, "status", "--porcelain")) throw new Error("Integration checks changed the checkout.");
        // The integration commit is already checked. Keep it while the user is chatting.
        while (!ctx.isIdle() || ctx.hasPendingMessages()) {
          ctx.ui.setStatus("astryx-loop", `${worker.task.agent} / ${worker.task.component}: checked; waiting for an idle session to apply`);
          await delay(500, undefined, { signal });
        }
        await checkCheckout(root, branch, checkpoint);
        signal.throwIfAborted();
        await git(root, "merge", "--ff-only", result.tip);
        head = result.tip;
        const closed = [...before].filter(([name, entry]) => entry.kind === "component" && entry.open && after.get(name)?.open === false).map(([name]) => name);
        return { tip: head, closed, open: openCount(after) };
      });
      // Release the integration queue before a lane starts a repair.
      tail = next.catch(stopRun);
      return next;
    }

    async function runAssignment(task: Task, base: string, remoteOpen: number) {
      const path = join(dir, `${task.agent}-${task.component}`);
      await git(root, "worktree", "add", "--detach", path, base);
      const worker: Worker = { task, path };
      let applied = false;
      let summary = "Interrupted.";
      try {
        await runWorker(worker, base, ctx, signal);
        for (let attempt = 0; worker.tip && attempt <= REPAIR_LIMIT; attempt++) {
          signal.throwIfAborted();
          const result = await integrate(worker, worker.tip, attempt);
          if (result.tip) {
            applied = true;
            summary = `Applied ${short(result.tip)}. Format, CSS bundle, whitespace, and WASM example checks passed. Browser review not run.\n` +
              `Checklist closures: ${result.closed.join(", ") || "none"}. Open: ${result.open} local, ${remoteOpen} on last fetched origin/main.`;
            return;
          }
          worker.reason = result.reason;
          if (attempt === REPAIR_LIMIT) {
            worker.reason = `Check still fails after ${REPAIR_LIMIT} repair attempts: ${result.reason}`;
            break;
          }
          await runWorker(worker, base, ctx, signal, `Integration checkpoint: ${result.checkpoint}\n${result.reason}`);
          if (!worker.tip) worker.reason = `${result.reason}\nRepair stopped: ${worker.reason}`;
        }
        summary = `Not applied: ${worker.reason ?? "no eligible commit"}`;
      } finally {
        // A normal removal refuses dirty worktrees. Never discard an unapplied commit.
        const canRemove = applied || await git(path, "rev-parse", "HEAD").catch(() => "") === base;
        const removed = canRemove && (await exec(root, "git", ["worktree", "remove", path])).code === 0;
        report(ctx, `${task.agent} / ${task.component}\n${summary}${removed ? "" : `\nPreserved worktree: ${path}`}`);
      }
    }

    try {
      const remoteOpen = openCount(await checklist(root, "origin/main"));
      await git(root, "worktree", "add", "--detach", integration, start);
      hasIntegration = true;
      ctx.ui.setStatus("astryx-loop", "Checking the starting integration commit");
      // A broken base is not a worker failure. Reuse this target for all later checks.
      await verify(integration, signal);
      await Promise.all([...queues].map(async ([agent, queue]) => {
        try {
          let dispatched = 0;
          for (const assigned of queue) {
            if (run.stop || signal.aborted || (limit !== undefined && dispatched >= limit)) break;
            const base = head;
            const entry = (await checklist(root, base)).get(assigned.id);
            if (!entry || assigned.hold || (!entry.open && !entry.tasks.length)) continue;
            const requirements = assigned.tasks.filter((item) => entry.tasks.some((task) => task.id === item.id && task.text === item.text));
            if (run.stop || signal.aborted) break;
            dispatched++;
            await runAssignment({ agent, component: assigned.id, requirements }, base, remoteOpen);
          }
        } catch (error) {
          stopRun(error);
        } finally {
          running--;
          ctx.ui.setStatus("astryx-loop", `Astryx: ${running} queues active`);
        }
      }));
      if (fatal) throw fatal;
    } finally {
      if (hasIntegration) {
        // Clean only this run's disposable target. Keep any unapplied integration commit.
        const cleanup = await exec(integration, "cargo", ["clean", "--target-dir", join(integration, "target")], 60_000);
        const isApplied = await git(integration, "rev-parse", "HEAD").catch(() => "") === head;
        if (!isApplied || cleanup.code !== 0 || (await exec(root, "git", ["worktree", "remove", integration])).code !== 0) {
          report(ctx, `Preserved integration worktree: ${integration}`);
        }
      }
      await rmdir(dir).catch(() => {});
    }
  }

  async function loop(ctx: ExtensionContext, limit: number | undefined, run: Run) {
    try {
      const root = await git(ctx.cwd, "rev-parse", "--show-toplevel");
      if (!ORIGIN.test(await git(root, "remote", "get-url", "origin"))) throw new Error("Open the Astryx Dioxus repository first.");
      const branch = await git(root, "branch", "--show-current");
      if (!branch || branch === "main" || branch === "master") throw new Error("Switch to a migration task branch first.");
      const head = await git(root, "rev-parse", "HEAD");
      await checkCheckout(root, branch, head);
      const queues = parsePlan(await git(root, "show", `${head}:${PLAN}`), await checklist(root, head));
      const held = [...queues.values()].flat().filter((entry) => entry.hold);
      if (held.length) report(ctx, `Not dispatched: ${held.map((entry) => `${entry.id}: ${entry.hold}`).join("; ")}`);
      await runQueues(root, branch, head, queues, limit, run, ctx);
    } catch (error) {
      ctx.ui.notify(`Astryx batch runner stopped: ${failure(error)}`, "warning");
    } finally {
      active = undefined;
      ctx.ui.setStatus("astryx-loop", undefined);
    }
  }

  pi.registerCommand("astryx-loop", {
    description: "Run the committed Astryx agent queues locally (optional limit per agent)",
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
    description: "Finish active assignments without dispatching more work",
    handler: async (_args, ctx) => {
      if (active) active.stop = true;
      ctx.ui.notify(active ? "Active assignments may finish. No new assignments will start." : "No Astryx queues are running.");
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
