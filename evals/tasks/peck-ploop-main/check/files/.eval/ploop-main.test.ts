import { test } from "node:test";
import assert from "node:assert/strict";
import { ploopMain } from "@/shell/ModelPicker";

const caps = (api: boolean) => ({
  streaming: true, reasoningReplay: api, tools: api ? "peck" : "engine", approvals: api ? "live" : "preset", askUser: true, steer: api, interrupt: true,
  resume: true, mcpInject: api, usage: "per_turn", cost: api ? "priced" : "estimated", quota: !api, switchModel: api, needsTty: false,
});
// `keyPending`：有的修法给「暂时用不了」的条目加了这个标记（Key 状态还不知道）；起点没有这个字段，多带一个不碍事。
const entry = (id: string, group: string, available: boolean, unavailableReason: string | null = null, keyPending = false) =>
  ({ id, group, label: id, provider: id.split(/[:/]/)[1] ?? "x", providerLabel: "x", available, unavailableReason, ...(keyPending ? { keyPending } : {}), efforts: [], caps: caps(group === "peck") }) as never;

const locked = entry("api:anthropic/opus", "peck", false, "钥匙串还没点", true);
const loading = entry("api:openai/gpt", "peck", false, "Key 还在读", true);
const ready = entry("api:deepseek/v4", "peck", true);
const ready2 = entry("api:moonshot/kimi", "peck", true);
const cli = entry("cli:codex", "cli", true);
const catalog = [cli, locked, loading, ready, ready2];

const idOf = (e: { id: string } | null) => e?.id ?? null;

test("选的那个暂时用不了（钥匙串没点）：还是它", () => {
  assert.equal(idOf(ploopMain(catalog, { ploop: { main: "api:anthropic/opus" } })), "api:anthropic/opus");
});

test("选的那个暂时用不了（Key 还在读）：还是它", () => {
  assert.equal(idOf(ploopMain(catalog, { ploop: { main: "api:openai/gpt" } })), "api:openai/gpt");
});

test("全都暂时用不了：还是选的那个", () => {
  assert.equal(idOf(ploopMain([cli, locked, loading], { ploop: { main: "api:openai/gpt" } })), "api:openai/gpt");
});

test("选的能用：就是它", () => {
  assert.equal(idOf(ploopMain(catalog, { ploop: { main: "api:moonshot/kimi" } })), "api:moonshot/kimi");
});

test("没选过：第一个能用的 API 模型", () => {
  assert.equal(idOf(ploopMain(catalog, { ploop: {} })), "api:deepseek/v4");
  assert.equal(idOf(ploopMain(catalog, {})), "api:deepseek/v4");
});

test("没选过、也没有能用的 API 模型：没有", () => {
  assert.equal(ploopMain([cli, locked], { ploop: {} }), null);
});
