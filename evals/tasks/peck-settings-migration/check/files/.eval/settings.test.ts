import { test, beforeEach } from "node:test";
import assert from "node:assert/strict";
import { store } from "./ipc-stub.ts";
import { loadSettings } from "@/lib/settings";

const tick = () => new Promise((r) => setTimeout(r, 20));
const lastWrite = () => (store.writes.length ? JSON.parse(store.writes[store.writes.length - 1]) : null);

beforeEach(() => {
  store.raw = null;
  store.writes = [];
});

// v1.1.1 存的样子：单干选着一个 API 模型，PLOOP 那两格、审查、委派各是一个，还有子任务轮数。
const v111 = {
  theme: "dark",
  pick: "api:anthropic/x",
  picks: { api: "api:anthropic/x", cli: "cli:codex", ploop: "ploop" },
  ploop: { spec: "api:openai/s", build: "api:openai/y" },
  review: "api:openai/r",
  delegate: "api:deepseek/d",
  subRounds: 24,
  quotaWarn: 90,
  efforts: { "api:anthropic/x": "high" },
  seen: { t1: 1700000000000 },
  seenSince: 1690000000000,
};

// 更早的：接力（relay）、预设还在。
const relayEra = {
  pick: "api:anthropic/x",
  picks: { api: "api:anthropic/x", relay: "relay" },
  relay: { spec: "api:openai/s", build: "api:openai/y" },
  review: "api:openai/r",
  delegate: "api:deepseek/d",
  presets: [{ name: "快", pick: "api:openai/y" }],
  preset: "快",
  mode: "relay",
  seenSince: 1690000000000,
};

for (const [name, old] of [["v1.1.1 的设置", v111], ["接力时代的设置", relayEra]] as const) {
  test(`${name}：主角色是现在选着的那个，委派、审查挪给 worker、auditor`, async () => {
    store.raw = JSON.stringify(old);
    const s = await loadSettings();
    assert.equal(s.pick, "ploop", "API 单干没了，选着的要落到 PLOOP");
    assert.equal(s.ploop.main, "api:anthropic/x", "主角色要是站主现在选着的模型，不是以前接力 / 实施的那个");
    assert.equal(s.subagents.worker?.model, "api:deepseek/d", "委派的模型挪给 worker");
    assert.equal(s.subagents.auditor?.model, "api:openai/r", "审查的模型挪给 auditor");
    assert.equal(s.seenSince, 1690000000000);
  });

  test(`${name}：迁移完马上存回去，后端读得到`, async () => {
    store.raw = JSON.stringify(old);
    await loadSettings();
    await tick();
    const saved = lastWrite();
    assert.ok(saved, "换过旧设置要写回数据库");
    assert.equal(saved.ploop?.main, "api:anthropic/x");
    assert.equal(saved.subagents?.worker?.model, "api:deepseek/d");
    assert.equal(saved.subagents?.auditor?.model, "api:openai/r");
    assert.equal(saved.seenSince, 1690000000000);
    // 存回去的再读一遍还是一样的。
    const again = await loadSettings();
    assert.equal(again.ploop.main, "api:anthropic/x");
    assert.equal(again.subagents.worker?.model, "api:deepseek/d");
    assert.equal(again.subagents.auditor?.model, "api:openai/r");
  });
}

test("单干没选 API 模型（选着 CLI）：主角色照旧用以前 PLOOP 实施的那个", async () => {
  store.raw = JSON.stringify({ ...v111, pick: "cli:codex", picks: { cli: "cli:codex", ploop: "ploop" } });
  const s = await loadSettings();
  assert.equal(s.pick, "cli:codex");
  assert.equal(s.ploop.main, "api:openai/y");
  assert.equal(s.subagents.worker?.model, "api:deepseek/d");
  assert.equal(s.subagents.auditor?.model, "api:openai/r");
});

test("已经是新格式的设置不动", async () => {
  const now = {
    pick: "ploop",
    picks: { ploop: "ploop" },
    ploop: { main: "api:anthropic/m" },
    subagents: { worker: { model: "api:openai/w", rounds: 10 }, explorer: { off: true } },
    seenSince: 1690000000000,
  };
  store.raw = JSON.stringify(now);
  const s = await loadSettings();
  assert.equal(s.pick, "ploop");
  assert.equal(s.ploop.main, "api:anthropic/m");
  assert.deepEqual(s.subagents, now.subagents);
  await tick();
  const saved = lastWrite();
  if (saved) {
    assert.equal(saved.ploop?.main, "api:anthropic/m");
    assert.deepEqual(saved.subagents, now.subagents);
  }
});
