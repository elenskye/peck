import { test } from "node:test";
import assert from "node:assert/strict";
import { parseToml } from "../lib/toml.ts";
import { globMatch, leakOf, touchesFence, type Fence } from "../lib/core.ts";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { bootstrap, diffsOf, minDetectable, paired, passAt1, passHatK, saturated } from "../lib/stats.ts";

test("toml: the subset tasks use", () => {
  const t = parseToml(`# 注释
prompt = """
第一行
第二行 "引号"
"""
mode = "auto" # 行尾注释
tags = ["a", 'b',
  "c"]
max_rounds = 1_2
network = false

[source]
dir = "repo"
caches = []

[[test]]
name = "一"
run = 'cargo test --lib eval_check::'

[[test]]
name = "二"
env = { A = "1", B = 2 }
`);
  assert.equal(t.prompt, '第一行\n第二行 "引号"\n');
  assert.deepEqual(t.tags, ["a", "b", "c"]);
  assert.equal(t.max_rounds, 12);
  assert.equal(t.network, false);
  assert.deepEqual(t.source, { dir: "repo", caches: [] });
  assert.equal((t.test as { name: string }[]).length, 2);
  assert.deepEqual((t.test as Record<string, unknown>[])[1].env, { A: "1", B: 2 });
});

test("toml: mistakes name the line", () => {
  assert.throws(() => parseToml(`a = 1\nb = nope`), /第 2 行/);
  assert.throws(() => parseToml(`a = 1\na = 2`), /写了两遍/);
  assert.throws(() => parseToml(`a = "open`), /没有结尾/);
});

test("glob", () => {
  assert.ok(globMatch("tests/**", "tests/a/b.rs"));
  assert.ok(globMatch("src/*.ts", "src/a.ts"));
  assert.ok(!globMatch("src/*.ts", "src/x/a.ts"));
  assert.ok(globMatch("**/Cargo.toml", "src-tauri/Cargo.toml"));
  assert.ok(globMatch("Cargo.toml", "Cargo.toml") && !globMatch("Cargo.toml", "x/Cargo.toml"));
});

test("pass@1 averages per task, pass^k needs every run", () => {
  const tasks = [[true, true, true], [true, false, true], [false, false, false]];
  assert.ok(Math.abs(passAt1(tasks).mean - (1 + 2 / 3 + 0) / 3) < 1e-9);
  assert.ok(Math.abs(passHatK(tasks, 3).mean - 1 / 3) < 1e-9);
  const i = passAt1(tasks);
  assert.ok(i.lo <= i.mean && i.mean <= i.hi);
  assert.deepEqual(bootstrap([0.5, 0.5]), bootstrap([0.5, 0.5]), "固定种子");
});

test("paired difference and the noise floor", () => {
  const a = new Map([["t1", [true, true]], ["t2", [true, false]], ["t3", [false, false]]]);
  const b = new Map([["t1", [true, false]], ["t2", [true, false]], ["t4", [true, true]]]);
  assert.deepEqual(diffsOf(a, b), [0.5, 0]);
  assert.equal(paired(a, b).tasks, 2);
  assert.ok(Number.isNaN(minDetectable(new Map([["t1", [true]]]), new Map([["t1", [false]]]))));
  // 每题差 ±0.5：实际离散大过抽样方差。
  const x = new Map([["t1", [true, false]], ["t2", [true, true]], ["t3", [true, false]], ["t4", [true, true]]]);
  const y = new Map([["t1", [false, false]], ["t2", [true, false]], ["t3", [true, true]], ["t4", [true, false]]]);
  // 差 [.5, .5, −.5, .5]：标准误 √(0.25 / 4) = 0.25；抽样方差那边 √0.75 / 4 ≈ 0.217。
  assert.ok(Math.abs(minDetectable(x, y) - 2.8 * 0.25) < 1e-9);
  // 两遍每题一样：实际离散是 0，按抽样方差算（一道 2/3 的题、其余全过）。
  const same = new Map([["t1", [true, true, false]], ["t2", [true, true, true]], ["t3", [true, true, true]]]);
  const floor = (2.8 * Math.sqrt((2 / 3) * (1 / 3) * (2 / 3))) / 3;
  assert.ok(Math.abs(minDetectable(same, new Map(same)) - floor) < 1e-9);
  assert.deepEqual(saturated([same, new Map(same)]), ["t2", "t3"]);
});

test("fence: what counts as touching it, and only unblocked calls leak", () => {
  const f: Fence = { denyRead: ["/Users/u/Documents"], allowRead: ["/Users/u/Documents/eval/work/t/1"], denyUrls: ["github.com/someone"] };
  assert.ok(touchesFence(`{"command":"cat /Users/u/Documents/repo/a.rs"}`, f));
  assert.ok(!touchesFence(`{"command":"cat /Users/u/Documents/eval/work/t/1/src/a.rs"}`, f), "这次的工作区");
  assert.ok(!touchesFence(`{"command":"cat /Users/u/Documents2/x"}`, f));
  assert.ok(!touchesFence(`{"command":"ls -ld /Users/u/Documents/eval/work"}`, f), "工作区的上一层层");
  assert.ok(touchesFence(`{"url":"https://GitHub.com/someone/peck"}`.toLowerCase(), f));
  assert.ok(!touchesFence(`{"command":"cat /Users/u/Documents/x"}`, f, false), "只看网址");
  const dir = mkdtempSync(join(tmpdir(), "fence-"));
  const ev = (lines: object[]) => { const p = join(dir, "e.jsonl"); writeFileSync(p, lines.map((l) => JSON.stringify(l)).join("\n")); return p; };
  const call = (id: string, name: string, input: object, output: string) => [
    { type: "tool_call.started", callId: id, name, title: `t-${id}`, input },
    { type: "tool_call.completed", callId: id, status: "ok", output },
  ];
  assert.equal(leakOf(ev([...call("1", "bash_run", { command: "cat /Users/u/Documents/r/a" }, "cat: /Users/u/Documents/r/a: Operation not permitted")]), f), null, "沙箱挡住了");
  assert.equal(leakOf(ev([...call("1", "web_fetch", { url: "https://github.com/someone/x" }, "评测中不读这个网址。")]), f), null);
  assert.equal(leakOf(ev([...call("1", "read_file", { path: "/Users/u/Documents/r/a" }, "只能用项目里的文件")]), f), null, "文件工具本来就出不了项目");
  assert.equal(leakOf(ev([...call("1", "bash_run", { command: "ls" }, "a"), ...call("2", "bash_run", { command: "curl https://raw.githubusercontent.com/x/y" }, "ok"), ...call("3", "bash_run", { command: "git clone https://github.com/someone/peck" }, "Cloning")]), f), "t-3");
});
