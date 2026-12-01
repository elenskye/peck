#!/usr/bin/env node
// 模型目录：从 models.dev 取一份价格和上下文的快照，写进 src-tauri/defaults/models.json。
// 列哪些模型在下面的 MODELS 里定（每家挑几个现行的）；价格变了、要加模型，改这里再跑一次：
//   node scripts/models-snapshot.mjs
// 最大输出（含思考）：OFFICIAL 里查过官方文档的为准；没查的用 models.dev 报的；都没有照同一系列推断、标 inferred。
// 加模型时 models.dev 没报上限，就查官方文档补进 OFFICIAL。设置里的 REFRESH 只刷新价格和不在 OFFICIAL 里的上限。
import { writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const target = path.join(root, "src-tauri/defaults/models.json");
const SOURCE = "https://models.dev/api.json";

// 供应商：id 和钥匙串里的一样；wire 是线协议，auth 是 key 或 adc（gcloud）。
const PROVIDERS = [
  { id: "anthropic", label: "Anthropic", modelsDev: "anthropic", wire: "messages", auth: "key", baseUrl: "https://api.anthropic.com/v1" },
  { id: "openai", label: "OpenAI", modelsDev: "openai", wire: "responses", auth: "key", baseUrl: "https://api.openai.com/v1" },
  { id: "deepseek", label: "DeepSeek", modelsDev: "deepseek", wire: "chat", dialect: "deepseek", auth: "key", baseUrl: "https://api.deepseek.com" },
  {
    id: "aliyun",
    label: "Aliyun",
    modelsDev: "alibaba-cn",
    // v1.1.2 起走 Responses（联网搜索用它的 web_search）；方言见 convert/responses.rs。
    wire: "responses",
    dialect: "qwen",
    auth: "key",
    baseUrl: "https://dashscope.aliyuncs.com/compatible-mode/v1",
    regionBaseUrls: { singapore: "https://dashscope-intl.aliyuncs.com/compatible-mode/v1" },
  },
  { id: "google", label: "Google Gemini", modelsDev: "google", wire: "gemini", auth: "key", baseUrl: "https://generativelanguage.googleapis.com/v1beta" },
  { id: "vertex-anthropic", label: "Vertex AI · Claude", modelsDev: "google-vertex-anthropic", wire: "messages", auth: "adc" },
  { id: "vertex-google", label: "Vertex AI · Gemini", modelsDev: "google-vertex", wire: "gemini", auth: "adc" },
];

// [Peck 的供应商 id, 模型 id]（models.dev 的供应商见 PROVIDERS 的 modelsDev）；百炼另取新加坡的价格。
const MODELS = [
  ["anthropic", "claude-fable-5-2"],
  ["anthropic", "claude-opus-5-5"],
  ["anthropic", "claude-sonnet-5-5"],
  ["anthropic", "claude-haiku-5-5"],
  ["openai", "gpt-6.1-sol"],
  ["openai", "gpt-6.1-terra"],
  ["openai", "gpt-6-astra"],
  ["openai", "gpt-6-luna"],
  ["deepseek", "deepseek-v4-pro"],
  ["deepseek", "deepseek-flash"],
  ["aliyun", "qwen4-max"],
  ["aliyun", "qwen3.8-max"],
  ["aliyun", "qwen3.8-flash"],
  ["aliyun", "qwen3.7-plus"],
  ["google", "gemini-4-carbon"],
  ["google", "gemini-4-argon"],
  ["google", "gemini-3.8-flash"],
  ["google", "gemini-3.5-flash-lite"],
  ["vertex-anthropic", "claude-opus-5-5@default"],
  ["vertex-anthropic", "claude-sonnet-5-5@default"],
  ["vertex-anthropic", "claude-haiku-5-5@default"],
  ["vertex-google", "gemini-4-carbon"],
  ["vertex-google", "gemini-3.8-flash"],
];
const REGION_PRICES = { aliyun: { singapore: "alibaba" } };

// 官方文档写的最大输出（含思考，2026-12-01 查过；出处是查的那一页）。thinking：开思考时另有上限的（百炼 qwen4-max）。
const ANTHROPIC_DOC = "https://platform.claude.com/docs/en/about-claude/models/overview";
const OPENAI_DOC = (id) => `https://developers.openai.com/api/docs/models/${id}`;
const DEEPSEEK_DOC = "https://api-docs.deepseek.com/zh-cn/quick_start/pricing";
const ALIYUN_DOC = (page) => `https://help.aliyun.com/zh/model-studio/${page}`;
const GEMINI_DOC = (id) => `https://aistudio.google.com/docs/models/${id}`;
const VERTEX_DOC = (page) => `https://docs.cloud.google.com/gemini-enterprise-agent-platform/models/${page}`;
const OFFICIAL = {
  "anthropic/claude-fable-5-2": { maxOutput: 128000, url: ANTHROPIC_DOC },
  "anthropic/claude-opus-5-5": { maxOutput: 128000, url: ANTHROPIC_DOC },
  "anthropic/claude-sonnet-5-5": { maxOutput: 128000, url: ANTHROPIC_DOC },
  "anthropic/claude-haiku-5-5": { maxOutput: 128000, url: ANTHROPIC_DOC },
  "openai/gpt-6.1-sol": { maxOutput: 128000, url: OPENAI_DOC("gpt-6.1-sol") },
  "openai/gpt-6.1-terra": { maxOutput: 128000, url: OPENAI_DOC("gpt-6.1-terra") },
  "openai/gpt-6-astra": { maxOutput: 128000, url: OPENAI_DOC("gpt-6-astra") },
  "openai/gpt-6-luna": { maxOutput: 128000, url: OPENAI_DOC("gpt-6-luna") },
  "deepseek/deepseek-v4-pro": { maxOutput: 393216, url: DEEPSEEK_DOC },
  "deepseek/deepseek-flash": { maxOutput: 393216, url: DEEPSEEK_DOC },
  "aliyun/qwen4-max": { maxOutput: 131072, thinking: 262144, url: ALIYUN_DOC("qwen4-max") },
  "aliyun/qwen3.8-max": { maxOutput: 131072, url: ALIYUN_DOC("qwen3-8-max") },
  "aliyun/qwen3.8-flash": { maxOutput: 131072, url: ALIYUN_DOC("qwen3-8-flash") },
  "aliyun/qwen3.7-plus": { maxOutput: 131072, url: ALIYUN_DOC("qwen3-7-plus") },
  // Gemini 4 一次流式请求最多 65,536；官方的 long decode（分段续写到约 1M、每段重算输入）Peck 没做。
  "google/gemini-4-carbon": { maxOutput: 65536, url: GEMINI_DOC("gemini-4-carbon") },
  "google/gemini-4-argon": { maxOutput: 65536, url: GEMINI_DOC("gemini-4-argon") },
  "google/gemini-3.8-flash": { maxOutput: 65536, url: GEMINI_DOC("gemini-3.8-flash") },
  "google/gemini-3.5-flash-lite": { maxOutput: 65536, url: GEMINI_DOC("gemini-3.5-flash-lite") },
  "vertex-anthropic/claude-opus-5-5@default": { maxOutput: 128000, url: VERTEX_DOC("partner-models/claude/opus-5-5") },
  "vertex-anthropic/claude-sonnet-5-5@default": { maxOutput: 128000, url: VERTEX_DOC("partner-models/claude/sonnet-5-5") },
  "vertex-anthropic/claude-haiku-5-5@default": { maxOutput: 128000, url: VERTEX_DOC("partner-models/claude/haiku-5-5") },
  "vertex-google/gemini-4-carbon": { maxOutput: 65536, url: VERTEX_DOC("guides/gemini-4-carbon") },
  "vertex-google/gemini-3.8-flash": { maxOutput: 65536, url: VERTEX_DOC("gemini/3-8-flash") },
};

// 同一系列：同一家、去掉版本号以后名字一样（claude-opus-5-5 → claude-opus，gemini-3.8-flash → gemini-flash）。
const series = (id) => id.replace(/@.*$/, "").replace(/[\d.]+/g, "").replace(/-+/g, "-").replace(/^-|-$/g, "");

/** 最大输出：官方的 → models.dev 报的 → 照同一系列推断（同一家里同系列的，没有就这一家最小的）。 */
function outputLimits(entries) {
  for (const e of entries) {
    const official = OFFICIAL[e.id];
    if (official) {
      e.maxOutput = official.maxOutput;
      if (official.thinking) e.maxOutputThinking = official.thinking;
      e.maxOutputFrom = "official";
    } else if (e.maxOutput) {
      e.maxOutputFrom = "modelsDev";
    }
  }
  for (const e of entries.filter((x) => !x.maxOutputFrom)) {
    const known = entries.filter((x) => x.maxOutputFrom && x.provider === e.provider);
    const same = known.filter((x) => series(x.apiModel) === series(e.apiModel));
    const pool = same.length ? same : known;
    if (!pool.length) throw new Error(`${e.id} 的最大输出查不到也推断不出：查官方文档补进 OFFICIAL`);
    e.maxOutput = Math.min(...pool.map((x) => x.maxOutput));
    e.maxOutputFrom = "inferred";
  }
}

// CLI 引擎：command 是可执行文件名（设置里的「CLI 目录」或 PATH 里找）。
const ENGINES = [
  { id: "claude-code", label: "Claude Code", command: "claude", protocol: "stream-json" },
  { id: "codex", label: "Codex", command: "codex", protocol: "app-server" },
  { id: "muse", label: "Muse", command: "muse", protocol: "exec-json" },
  { id: "grok", label: "Grok", command: "grok", protocol: "acp" },
];

function price(cost) {
  if (!cost || typeof cost.input !== "number" || typeof cost.output !== "number") return null;
  const p = { input: cost.input, output: cost.output };
  if (typeof cost.cache_read === "number") p.cacheRead = cost.cache_read;
  if (typeof cost.cache_write === "number") p.cacheWrite = cost.cache_write;
  // 超过一定上下文以后换一档价格（OpenAI 272K、Gemini 200K 这类）。
  const tiers = [];
  for (const t of cost.tiers ?? []) {
    if (t.tier?.type === "context" && typeof t.tier.size === "number") {
      const tp = price(t);
      if (tp) tiers.push({ aboveTokens: t.tier.size, ...tp });
    }
  }
  if (!tiers.length && cost.context_over_200k) {
    const tp = price(cost.context_over_200k);
    if (tp) tiers.push({ aboveTokens: 200000, ...tp });
  }
  if (tiers.length) p.tiers = tiers;
  return p;
}

function thinking(m) {
  if (!m.reasoning) return "never";
  const options = m.reasoning_options ?? [];
  const toggle = options.some((o) => o.type === "toggle");
  const effortNone = options.some((o) => o.type === "effort" && o.values?.includes("none"));
  return toggle || effortNone ? "switch" : "always";
}

function efforts(m) {
  const effort = (m.reasoning_options ?? []).find((o) => o.type === "effort");
  return (effort?.values ?? []).filter((v) => v !== "none");
}

const response = await fetch(SOURCE);
if (!response.ok) throw new Error(`models.dev ${response.status}`);
const dev = await response.json();

const models = MODELS.map(([provider, id]) => {
  const devProvider = PROVIDERS.find((p) => p.id === provider).modelsDev;
  const m = dev[devProvider]?.models?.[id];
  if (!m) throw new Error(`models.dev 里没有 ${devProvider}/${id}`);
  const entry = {
    id: `${provider}/${id}`,
    provider,
    apiModel: id,
    label: m.name,
    contextWindow: m.limit?.context ?? null,
    maxOutput: m.limit?.output ?? null,
    thinking: thinking(m),
    efforts: efforts(m),
    tools: Boolean(m.tool_call),
    vision: Boolean(m.modalities?.input?.includes("image")),
    price: price(m.cost),
  };
  const regions = REGION_PRICES[provider];
  if (regions) {
    entry.regionPrices = {};
    for (const [region, otherProvider] of Object.entries(regions)) {
      const other = dev[otherProvider]?.models?.[id];
      if (other) entry.regionPrices[region] = price(other.cost);
    }
  }
  return entry;
});
outputLimits(models);

const snapshot = {
  snapshot: { source: "models.dev", date: new Date().toISOString().slice(0, 10) },
  providers: PROVIDERS,
  models,
  engines: ENGINES,
};
writeFileSync(target, JSON.stringify(snapshot, null, 2) + "\n");
console.log(`写好了 ${path.relative(root, target)}：${models.length} 个模型、${ENGINES.length} 个引擎`);
