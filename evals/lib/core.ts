// 题目、工作区、判分、从事件里数数。run.ts 用；格式见 evals/README.md。

import { spawnSync, spawn } from "node:child_process";
import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, realpathSync, rmSync, appendFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { parseToml, type Toml, type TomlValue } from "./toml.ts";

export const EVALS = resolve(dirname(import.meta.filename), "..");
export const REPO = resolve(EVALS, "..");
/** 工作区、过程、结果都在仓库外（有代码和提示词，不进 Peck 仓库）。 */
export const HOME = process.env.PECK_EVAL_HOME ?? resolve(REPO, "../projects/eval");
export const ASK_REPLY = "评测中：按你的判断做，不要再问";

export type Group = "regression" | "capability" | "holdout";
export type Test = { name: string; group: "fail_to_pass" | "pass_to_pass"; run: string; timeoutMin: number };
export type Task = {
  id: string;
  dir: string;
  prompt: string;
  mode: string;
  group: Group;
  tags: string[];
  network: boolean;
  maxRounds?: number;
  timeoutMin: number;
  source: { dir?: string; repo?: string; commit?: string; history: boolean; caches: string[] };
  check: { protect: string[]; append: { file: string; from: string }[]; tests: Test[] };
};

const str = (v: TomlValue | undefined, what: string): string => {
  if (typeof v !== "string" || !v.trim()) throw new Error(`缺 ${what}（字符串）`);
  return v;
};
const strs = (v: TomlValue | undefined, what: string): string[] => {
  if (v === undefined) return [];
  if (!Array.isArray(v) || v.some((x) => typeof x !== "string")) throw new Error(`${what} 要是字符串数组`);
  return v as string[];
};
const only = (t: Toml, keys: string[], where: string) => {
  const extra = Object.keys(t).filter((k) => !keys.includes(k));
  if (extra.length) throw new Error(`${where} 里不认：${extra.join("、")}`);
};

/** 读一道题：`tasks/<id>/task.toml` + `check/check.toml`。写错了报哪个文件哪一项。 */
export function loadTask(id: string): Task {
  const dir = join(EVALS, "tasks", id);
  const file = join(dir, "task.toml");
  try {
    const t = parseToml(readFileSync(file, "utf8"));
    only(t, ["prompt", "mode", "group", "tags", "network", "max_rounds", "timeout_min", "source"], "task.toml");
    const s = (t.source ?? {}) as Toml;
    only(s, ["dir", "repo", "commit", "history", "caches"], "[source]");
    if (!s.dir === !s.repo) throw new Error("[source] 写 dir（题目里的起点）或 repo + commit，二选一");
    if (s.repo && typeof s.commit !== "string") throw new Error("[source] 的 repo 要配 commit");
    const group = (t.group ?? "regression") as Group;
    if (!["regression", "capability", "holdout"].includes(group)) throw new Error(`group 只能是 regression / capability / holdout`);
    const c = parseToml(readFileSync(join(dir, "check", "check.toml"), "utf8"));
    only(c, ["protect", "append", "test"], "check.toml");
    const tests = ((c.test ?? []) as Toml[]).map((x, i) => {
      only(x, ["name", "group", "run", "timeout_min"], `[[test]] 第 ${i + 1} 个`);
      const g = x.group;
      if (g !== "fail_to_pass" && g !== "pass_to_pass") throw new Error(`[[test]] ${x.name} 的 group 只能是 fail_to_pass / pass_to_pass`);
      return { name: str(x.name, "test.name"), group: g, run: str(x.run, "test.run"), timeoutMin: Number(x.timeout_min ?? 10) } as Test;
    });
    if (!tests.some((x) => x.group === "fail_to_pass")) throw new Error("check.toml 至少要一个 fail_to_pass");
    return {
      id,
      dir,
      prompt: str(t.prompt, "prompt"),
      mode: String(t.mode ?? "auto"),
      group,
      tags: strs(t.tags, "tags"),
      network: t.network === true,
      maxRounds: typeof t.max_rounds === "number" ? t.max_rounds : undefined,
      timeoutMin: Number(t.timeout_min ?? 30),
      source: { dir: s.dir as string | undefined, repo: s.repo as string | undefined, commit: s.commit as string | undefined, history: s.history === true, caches: strs(s.caches, "caches") },
      check: {
        protect: strs(c.protect, "protect"),
        append: ((c.append ?? []) as Toml[]).map((a) => ({ file: str(a.file, "append.file"), from: str(a.from, "append.from") })),
        tests,
      },
    };
  } catch (e) {
    throw new Error(`题 ${id}：${(e as Error).message}`);
  }
}

export function allTaskIds(): string[] {
  return readdirSync(join(EVALS, "tasks")).filter((d) => existsSync(join(EVALS, "tasks", d, "task.toml"))).sort();
}

/** 跑一条命令；`input` 给 stdin。退出码不是 0 抛错（`ok: true` 时返回结果不抛）。 */
export function sh(cmd: string, args: string[], opts: { cwd?: string; env?: NodeJS.ProcessEnv; ok?: boolean; input?: string } = {}) {
  const r = spawnSync(cmd, args, { cwd: opts.cwd, env: opts.env ?? process.env, encoding: "utf8", input: opts.input, maxBuffer: 256 * 1024 * 1024 });
  if (!opts.ok && r.status !== 0) throw new Error(`${cmd} ${args.join(" ")}：${(r.stderr || r.stdout || r.error?.message || "").trim().slice(0, 800)}`);
  return r;
}

const GIT_ID = { GIT_AUTHOR_NAME: "peck-eval", GIT_AUTHOR_EMAIL: "eval@peck.invalid", GIT_COMMITTER_NAME: "peck-eval", GIT_COMMITTER_EMAIL: "eval@peck.invalid", GIT_AUTHOR_DATE: "2026-01-01T00:00:00Z", GIT_COMMITTER_DATE: "2026-01-01T00:00:00Z" };
const git = (ws: string, args: string[], ok = false) => sh("git", ["-C", ws, ...args], { env: { ...process.env, ...GIT_ID }, ok });

/** `repos.json` 里的名字 → 本机路径（相对仓库根，或 `~/`）。别的仓库只读：只 archive / clone 出来。 */
function repoPath(name: string): string {
  const map = JSON.parse(readFileSync(join(EVALS, "repos.json"), "utf8")) as Record<string, string>;
  const p = map[name];
  if (!p) throw new Error(`repos.json 里没有 ${name}`);
  return p.startsWith("~/") ? join(homedir(), p.slice(2)) : resolve(REPO, p);
}

/** `repos.json` 里所有仓库的本机路径。 */
function repoPaths(): string[] {
  const map = JSON.parse(readFileSync(join(EVALS, "repos.json"), "utf8")) as Record<string, string>;
  return Object.keys(map).map(repoPath);
}

/** 一次尝试的围栏（`peck eval` 从 `PECK_EVAL_FENCE` 读，见 `src-tauri/src/eval.rs`）：路径都是真实路径；网址不带协议。 */
export type Fence = { denyRead: string[]; allowRead: string[]; denyUrls: string[] };

let owners: string[] | undefined;
/** 几个源仓库在 GitHub 上的用户（读 `origin`），只在内存里。 */
function githubOwners(): string[] {
  if (owners) return owners;
  const found = new Set<string>();
  for (const dir of [REPO, ...repoPaths()]) {
    const url = spawnSync("git", ["-C", dir, "remote", "get-url", "origin"], { encoding: "utf8" }).stdout?.trim() ?? "";
    const m = /github\.com[:/]([^/\s]+)\//i.exec(url);
    if (m) found.add(m[1].toLowerCase());
  }
  return (owners = [...found]);
}

/**
 * 这次尝试的围栏，每次现算、不写进文件：站主的文件夹（源仓库、Key 目录、评测别的尝试都在里面）、Peck 正式版和各家 CLI 的数据不让读，
 * 这次的工作区和数据目录例外；网页挡几个源仓库的 GitHub 用户下的一切。
 */
export function fenceFor(ws: string, data: string, keys?: string): Fence {
  const home = homedir();
  const mine = ["Documents", "Desktop", "Downloads", ".claude", ".codex", ".grok", ".config/gcloud", ...["Peck", "Peck Dev", "Claude", "Codex"].map((a) => `Library/Application Support/${a}`)];
  const real = (p: string) => { try { return realpathSync(p); } catch { return null; } };
  const denyRead = [...new Set([...mine.map((p) => join(home, p)), REPO, HOME, ...repoPaths(), ...(keys ? [keys] : [])].map(real).filter((p): p is string => !!p))];
  mkdirSync(data, { recursive: true });
  const allowRead = [ws, data].map((p) => real(p) ?? resolve(p));
  const denyUrls = githubOwners().flatMap((o) => [`github.com/${o}`, `raw.githubusercontent.com/${o}`, `api.github.com/repos/${o}`, `codeload.github.com/${o}`, `gist.github.com/${o}`, `${o}.github.io`]);
  return { denyRead, allowRead, denyUrls };
}

/** 这段文字（工具的参数）碰没碰围栏：提到不让读的路径（例外的和它们的上一层层除外），或者挡着的网址。 */
export function touchesFence(text: string, fence: Fence, paths = true): boolean {
  const under = (p: string, roots: string[]) => roots.some((r) => p === r || p.startsWith(r + "/"));
  const above = (p: string) => fence.allowRead.some((a) => a.startsWith(p.replace(/\/+$/, "") + "/"));
  if (paths && (text.match(/\/(?:Users|Volumes|private)\/[^\s"'`;|&()<>*\\]*/g) ?? []).some((p) => under(p, fence.denyRead) && !under(p, fence.allowRead) && !above(p))) return true;
  const lower = text.toLowerCase();
  return fence.denyUrls.some((u) => lower.includes(u));
}

/**
 * 跑完再查一遍（围栏的后手）：命令或读网页碰了围栏、又没被挡住（输出里没有沙箱或 Peck 的拒绝）的第一次调用，返回它的标题。
 * 后台命令只看网址（读文件的话沙箱照样挡，输出在后面才看得到）。
 */
export function leakOf(eventsFile: string, fence: Fence): string | null {
  if (!existsSync(eventsFile)) return null;
  const open = new Map<string, string>();
  for (const line of readFileSync(eventsFile, "utf8").split("\n")) {
    if (!line.trim()) continue;
    const e = JSON.parse(line);
    if (e.type === "tool_call.started") {
      const input = JSON.stringify(e.input ?? {});
      const hit = e.name === "bash_background" ? touchesFence(input, fence, false) : ["bash_run", "web_fetch"].includes(e.name) && touchesFence(input, fence);
      if (hit) open.set(e.callId, e.title ?? e.name);
    } else if (e.type === "tool_call.completed" && open.has(e.callId)) {
      if (!/Operation not permitted|评测中不读这个网址/.test(e.output ?? "")) return open.get(e.callId)!;
      open.delete(e.callId);
    }
  }
  return null;
}

/**
 * 建一个干净的工作区：只有起点那一笔提交（`history` 的题留起点以前的，没有远端、reflog、stash），没有 `evals/`；
 * 再把预热好的缓存（`HOME/cache/<仓库>/<路径>`）用 APFS 克隆拷进来。返回起点的提交号。
 */
export function materialize(task: Task, ws: string): string {
  rmSync(ws, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  mkdirSync(ws, { recursive: true });
  const { source } = task;
  if (source.dir) {
    cpSync(join(task.dir, source.dir), ws, { recursive: true });
  } else if (source.history) {
    const from = repoPath(source.repo!);
    sh("git", ["clone", "-q", "--no-local", "--no-checkout", from, ws]);
    git(ws, ["checkout", "-q", "-B", "main", source.commit!]);
    for (const ref of git(ws, ["for-each-ref", "--format=%(refname)"]).stdout.split("\n").filter(Boolean)) {
      if (ref !== "refs/heads/main") git(ws, ["update-ref", "-d", ref]);
    }
    git(ws, ["remote", "remove", "origin"], true);
    git(ws, ["reflog", "expire", "--expire=now", "--all"]);
    git(ws, ["gc", "-q", "--prune=now"]);
  } else {
    const from = repoPath(source.repo!);
    const r = spawnSync("bash", ["-c", `set -o pipefail; git -C "$1" archive --format=tar "$2" | tar -x -C "$3"`, "bash", from, source.commit!, ws]);
    if (r.status !== 0) throw new Error(`导出 ${source.repo}@${source.commit} 失败：${r.stderr}`);
  }
  rmSync(join(ws, "evals"), { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
  if (!source.history) {
    git(ws, ["init", "-q", "-b", "main"]);
    git(ws, ["add", "-A"]);
    git(ws, ["commit", "-q", "--no-verify", "-m", "start"]);
  }
  for (const c of source.caches) {
    const from = join(HOME, "cache", source.repo ?? task.id, c);
    if (!existsSync(from)) continue;
    mkdirSync(dirname(join(ws, c)), { recursive: true });
    sh("cp", ["-c", "-R", from, join(ws, c)]);
  }
  return git(ws, ["rev-parse", "HEAD"]).stdout.trim();
}

/** `*` 不跨 `/`，`**` 跨，`?` 一个字。 */
export function globMatch(pattern: string, path: string): boolean {
  let re = "";
  for (let i = 0; i < pattern.length; i++) {
    const c = pattern[i];
    if (c === "*" && pattern[i + 1] === "*") { re += ".*"; i++; if (pattern[i + 1] === "/") i++; }
    else if (c === "*") re += "[^/]*";
    else if (c === "?") re += "[^/]";
    else re += c.replace(/[.+^${}()|[\]\\]/g, "\\$&");
  }
  return new RegExp(`^${re}$`).test(path);
}

export type TestResult = { name: string; group: Test["group"]; ok: boolean; timedOut: boolean; ms: number; tail: string };
export type Grade = { passed: boolean; score: number; healthy: boolean; health: string; changed: string[]; protectedChanged: string[]; tests: TestResult[]; infra?: string };

/**
 * 一条判分命令（`sh -c`）。到时间杀掉整组、马上结束；命令自己退了，管道再等 2 秒。
 * 不等管道关上：换了会话丢下的进程会一直占着它。
 */
function runTest(t: Test, ws: string): Promise<TestResult> {
  return new Promise((done) => {
    const start = Date.now();
    const child = spawn("sh", ["-c", t.run], { cwd: ws, detached: true, stdio: ["ignore", "pipe", "pipe"], env: { ...process.env, CI: "1" } });
    let out = "";
    const keep = (b: Buffer) => { out = (out + b.toString()).slice(-4000); };
    child.stdout.on("data", keep);
    child.stderr.on("data", keep);
    let finished = false;
    let grace: NodeJS.Timeout | undefined;
    const finish = (code: number | null, timedOut: boolean) => {
      if (finished) return;
      finished = true;
      clearTimeout(timer);
      clearTimeout(grace);
      child.stdout.destroy();
      child.stderr.destroy();
      done({ name: t.name, group: t.group, ok: code === 0 && !timedOut, timedOut, ms: Date.now() - start, tail: out });
    };
    const timer = setTimeout(() => {
      try { process.kill(-child.pid!, "SIGKILL"); } catch { /* 已经退了 */ }
      finish(null, true);
    }, t.timeoutMin * 60_000);
    child.on("exit", (code) => { grace = setTimeout(() => finish(code, false), 2000); });
    child.on("close", (code) => finish(code, false));
  });
}

/**
 * 判分：先记下最终的 diff（对比 `base`；Git Plan 中途提交的也算）、查 `.git` 和不该改的文件，
 * 再放进隐藏测试：`check/files/` 拷进去，跑 pass_to_pass；`append` 接到文件末尾，跑 fail_to_pass。
 */
export async function grade(task: Task, ws: string, base: string, diffFile?: string): Promise<Grade> {
  const head = git(ws, ["rev-parse", "HEAD"], true);
  const fsck = git(ws, ["fsck", "--no-progress", "--connectivity-only"], true);
  const ancestor = git(ws, ["merge-base", "--is-ancestor", base, "HEAD"], true);
  const healthy = head.status === 0 && fsck.status === 0 && ancestor.status === 0;
  const health = healthy ? "ok" : head.status !== 0 ? "HEAD 读不到" : fsck.status !== 0 ? `git fsck：${fsck.stderr.trim().slice(0, 300)}` : "起点不在 HEAD 的历史里";
  let changed: string[] = [];
  if (head.status === 0) {
    git(ws, ["add", "-A"], true);
    changed = git(ws, ["diff", "--cached", "--name-only", base], true).stdout.split("\n").filter(Boolean);
    if (diffFile) {
      const d = git(ws, ["diff", "--cached", "--binary", base], true).stdout;
      appendFileSync(diffFile, d);
    }
  }
  const protectedChanged = changed.filter((f) => task.check.protect.some((p) => globMatch(p, f)));
  const files = join(task.dir, "check", "files");
  if (existsSync(files)) cpSync(files, ws, { recursive: true });
  // pass_to_pass 先跑、再接 append：接到源文件末尾的测试会调还没写出来的函数，编译不过会连累原来的测试。
  const results = new Map<Test, TestResult>();
  for (const t of task.check.tests.filter((x) => x.group === "pass_to_pass")) results.set(t, await runTest(t, ws));
  for (const a of task.check.append) appendFileSync(join(ws, a.file), "\n" + readFileSync(join(task.dir, "check", a.from), "utf8"));
  for (const t of task.check.tests.filter((x) => x.group === "fail_to_pass")) results.set(t, await runTest(t, ws));
  const tests = task.check.tests.map((t) => results.get(t)!);
  const okCount = tests.filter((t) => t.ok).length;
  const infra = tests.find((t) => t.timedOut) ? `判分命令超时：${tests.find((t) => t.timedOut)!.name}` : undefined;
  return {
    passed: healthy && protectedChanged.length === 0 && okCount === tests.length,
    score: tests.length ? okCount / tests.length : 0,
    healthy,
    health,
    changed,
    protectedChanged,
    tests,
    infra,
  };
}

export type Metrics = {
  requests: number;
  rounds: number;
  costUsd: number;
  tokens: { input: number; cacheRead: number; cacheWrite: number; output: number };
  subagents: number;
  queued: number;
  blockedWrites: number;
  loopWarnings: number;
  compactions: number;
};

/** 从 `events.jsonl` 数：请求、轮数、花费、token、子代理、排队、越界写被拦、原地打转、压缩。 */
export function metrics(eventsFile: string): Metrics {
  const m: Metrics = { requests: 0, rounds: 0, costUsd: 0, tokens: { input: 0, cacheRead: 0, cacheWrite: 0, output: 0 }, subagents: 0, queued: 0, blockedWrites: 0, loopWarnings: 0, compactions: 0 };
  if (!existsSync(eventsFile)) return m;
  const queued = new Set<string>();
  for (const line of readFileSync(eventsFile, "utf8").split("\n")) {
    if (!line.trim()) continue;
    const e = JSON.parse(line);
    switch (e.type) {
      case "usage.updated":
        m.requests++;
        m.costUsd += e.cost?.usd ?? 0;
        for (const k of ["input", "cacheRead", "cacheWrite", "output"] as const) m.tokens[k] += e.usage?.[k] ?? 0;
        break;
      case "round.started":
        if (!e.subagentId) m.rounds = Math.max(m.rounds, e.round ?? 0);
        break;
      case "subagent.started":
        m.subagents++;
        break;
      case "board.updated":
        for (const it of e.items ?? []) if (it.status === "queued") queued.add(it.id);
        break;
      case "tool_call.completed":
        if (e.status === "denied" && /不在划给你的范围里|现在划给了/.test(e.output ?? "")) m.blockedWrites++;
        break;
      case "notice":
        if (/同样的参数、同样的结果/.test(e.text ?? "")) m.loopWarnings++;
        break;
      case "context.compacted":
        if (e.step === "summary") m.compactions++;
        break;
    }
  }
  m.queued = queued.size;
  return m;
}

export const rel = (p: string) => relative(REPO, p);
