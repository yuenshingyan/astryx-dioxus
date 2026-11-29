import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const DEFAULT_BATCHES = 10;
const MAX_BATCHES = 30;
const PROJECT_ORIGIN = /^(?:https:\/\/github\.com\/|git@github\.com:)yuenshingyan\/astryx-dioxus(?:\.git)?$/;

type Snapshot = { root: string; branch: string; head: string; open: number };
type Loop = { checkpoint: Snapshot; batch: number; limit: number };

export default function (pi: ExtensionAPI) {
  let loop: Loop | undefined;
  let starting = false;

  async function git(cwd: string, ...args: string[]) {
    return pi.exec("git", args, { cwd, timeout: 5000, maxBuffer: 2 * 1024 * 1024 });
  }

  async function output(cwd: string, ...args: string[]) {
    const result = await git(cwd, ...args);
    if (result.code !== 0) throw new Error(`git ${args[0]} failed: ${result.stderr.trim()}`);
    return result.stdout.trim();
  }

  async function snapshot(cwd: string): Promise<Snapshot> {
    const root = await output(cwd, "rev-parse", "--show-toplevel");
    if (!PROJECT_ORIGIN.test(await output(root, "remote", "get-url", "origin"))) {
      throw new Error("This command is scoped to the Astryx Dioxus repository.");
    }
    const branch = await output(root, "branch", "--show-current");
    if (!branch || branch === "main" || branch === "master") {
      throw new Error("Switch to a migration task branch first.");
    }
    if (await output(root, "status", "--porcelain")) {
      throw new Error("The checkout is not clean. Uncommitted work was left intact.");
    }
    const head = await output(root, "rev-parse", "HEAD");
    const checklist = await output(root, "show", `${head}:COMPONENT_CHECKLIST.md`);
    const boundary = checklist.indexOf("\n## Supporting Hooks");
    if (boundary < 0) throw new Error("Could not locate the component checklist boundary.");
    const components = checklist.slice(0, boundary).match(/^- \[[ x]\] /gm) ?? [];
    if (!components.length) throw new Error("Could not read any component entries.");
    return { root, branch, head, open: components.filter((line) => line.includes("[ ]")).length };
  }

  function stop(ctx: ExtensionContext, reason: string) {
    loop = undefined;
    ctx.ui.setStatus("astryx-loop", undefined);
    ctx.ui.notify(`Astryx loop stopped: ${reason}`);
  }

  function queue(ctx: ExtensionContext, current: Loop) {
    const { checkpoint, batch, limit } = current;
    ctx.ui.setStatus("astryx-loop", `Astryx ${batch}/${limit} · ${checkpoint.open} open`);
    pi.sendUserMessage(
      `[Astryx loop — automatic batch ${batch}/${limit}, local checkpoint ${checkpoint.head}, ${checkpoint.open} component entries open.]\n` +
        "Continue implementing the unfinished Astryx ports already underway, starting with their missing shipping behavior. Read AGENTS.md and COMPONENT_CHECKLIST.md. Use up to ten sub-agents, one component and one isolated worktree per owner. Collect results and commit reviewable implementation on the current integration branch before you end this batch. Reuse existing focused checks. No unrelated fixes, cleanup, test-only work, new dependencies, breaking APIs, remote pushes or merges, or background services. Do not mark unverified components complete. Report actual parent closures, local and origin/main open counts, and exact blockers. If no implementation can proceed safely, stop and report why; do not create a placeholder or empty commit. The session extension queues the next batch; do not start it yourself.",
      { deliverAs: "followUp" },
    );
  }

  pi.registerCommand("astryx-loop", {
    description: `Start same-session migration batches (default ${DEFAULT_BATCHES}, maximum ${MAX_BATCHES})`,
    handler: async (args, ctx) => {
      if (loop || starting || !ctx.isIdle() || ctx.hasPendingMessages()) {
        ctx.ui.notify("Wait until the session is idle and stop any existing loop first.", "warning");
        return;
      }
      const count = args.trim();
      const limit = count === "" ? DEFAULT_BATCHES : Number(count);
      if ((count !== "" && !/^\d+$/.test(count)) || !Number.isInteger(limit) || limit < 1 || limit > MAX_BATCHES) {
        ctx.ui.notify(`Usage: /astryx-loop [1-${MAX_BATCHES}]`, "warning");
        return;
      }
      starting = true;
      try {
        const checkpoint = await snapshot(ctx.cwd);
        if (!starting) return;
        if (checkpoint.open === 0) {
          stop(ctx, "the local component checklist is complete.");
          return;
        }
        loop = { checkpoint, batch: 1, limit };
        queue(ctx, loop);
      } catch (error) {
        stop(ctx, error instanceof Error ? error.message : String(error));
      } finally {
        starting = false;
      }
    },
  });

  pi.registerCommand("astryx-stop", {
    description: "Stop queuing new migration batches without interrupting the current one",
    handler: async (_args, ctx) => {
      starting = false;
      stop(ctx, "requested; the current batch may finish.");
    },
  });

  pi.on("agent_settled", async (event, ctx) => {
    const current = loop;
    if (!current) return;
    if (event.aborted || ctx.hasPendingMessages()) {
      stop(ctx, event.aborted ? "the turn was aborted." : "another message is pending.");
      return;
    }
    try {
      const next = await snapshot(ctx.cwd);
      if (loop !== current) return;
      const previous = current.checkpoint;
      if (next.root !== previous.root || next.branch !== previous.branch) {
        stop(ctx, "the integration branch changed.");
      } else if (next.open === 0) {
        stop(ctx, "the local component checklist is complete.");
      } else if (current.batch >= current.limit) {
        stop(ctx, `batch limit reached; ${next.open} local component entries open.`);
      } else if (next.head === previous.head) {
        stop(ctx, "the batch ended without a new commit; read its handoff.");
      } else {
        const ancestry = await git(next.root, "merge-base", "--is-ancestor", previous.head, next.head);
        const changed = await output(next.root, "diff", "--name-only", previous.head, next.head, "--", "src/", "assets/styles/", "examples/");
        if (loop !== current) return;
        if (ancestry.code !== 0 || !changed) {
          stop(ctx, "no forward implementation checkpoint was found.");
        } else if (ctx.hasPendingMessages()) {
          stop(ctx, "another message is pending.");
        } else {
          loop = { checkpoint: next, batch: current.batch + 1, limit: current.limit };
          queue(ctx, loop);
        }
      }
    } catch (error) {
      if (loop === current) stop(ctx, error instanceof Error ? error.message : String(error));
    }
  });
}
