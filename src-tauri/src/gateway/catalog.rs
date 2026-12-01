//! 模型目录和价格：`defaults/models.json`（`scripts/models-snapshot.mjs` 从 models.dev 取的快照），
//! 和给界面的模型列表（`gateway_models`）。
//!
//! 花费：API 按实报用量 × 价格表算（`priced`）；没价格的标 `unknown`，不填 0。

use super::caps::AgentCaps;
use super::event::{Cost, CostSource, TokenUsage, Wire};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

const SNAPSHOT: &str = include_str!("../../defaults/models.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    pub snapshot: SnapshotInfo,
    pub providers: Vec<ProviderSpec>,
    pub models: Vec<ModelSpec>,
    pub engines: Vec<EngineSpec>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotInfo {
    pub source: String,
    /// 价格的日期。
    pub date: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Auth {
    /// 钥匙串里的 Key。
    Key,
    /// gcloud 的 ADC（Vertex）。
    Adc,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSpec {
    pub id: String,
    pub label: String,
    pub wire: Wire,
    /// Chat Completions 的方言：`deepseek`、`qwen`。
    #[serde(default)]
    pub dialect: Option<String>,
    pub auth: Auth,
    /// models.dev 里这一家的 id（REFRESH 按它找最大输出）。
    #[serde(default)]
    pub models_dev: Option<String>,
    /// Vertex 的地址按项目和区域拼（`config.rs`），这里为空。
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub region_base_urls: HashMap<String, String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Thinking {
    Never,
    /// 能开能关。
    Switch,
    /// 一直开着。
    Always,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelSpec {
    /// `供应商/模型`，全目录唯一。
    pub id: String,
    pub provider: String,
    /// 发给供应商的模型名。
    pub api_model: String,
    pub label: String,
    #[serde(default)]
    pub context_window: Option<u64>,
    /// 一次请求最多输出多少（含思考），见 [`ModelSpec::output_limit`]。
    #[serde(default)]
    pub max_output: Option<u64>,
    /// 开着思考时另有上限的（百炼 qwen4-max）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_output_thinking: Option<u64>,
    #[serde(default)]
    pub max_output_from: MaxOutputFrom,
    pub thinking: Thinking,
    #[serde(default)]
    pub efforts: Vec<String>,
    pub tools: bool,
    #[serde(default)]
    pub vision: bool,
    #[serde(default)]
    pub price: Option<Price>,
    /// 百炼这类按地域不同价。
    #[serde(default)]
    pub region_prices: HashMap<String, Price>,
}

/// 最大输出从哪来（`scripts/models-snapshot.mjs`）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MaxOutputFrom {
    /// 查过官方文档（出处在脚本的 `OFFICIAL`）；REFRESH 不改。
    Official,
    /// models.dev 报的。
    ModelsDev,
    /// 照同一系列推断的。
    #[default]
    Inferred,
}

/// 每百万 tokens 的美元价格。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Price {
    pub input: f64,
    pub output: f64,
    #[serde(default)]
    pub cache_read: Option<f64>,
    #[serde(default)]
    pub cache_write: Option<f64>,
    /// 提示超过 `above_tokens` 以后整条请求按这一档算。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tiers: Vec<PriceTier>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceTier {
    pub above_tokens: u64,
    pub input: f64,
    pub output: f64,
    #[serde(default)]
    pub cache_read: Option<f64>,
    #[serde(default)]
    pub cache_write: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineSpec {
    pub id: String,
    pub label: String,
    /// 可执行文件名。
    pub command: String,
    /// `app-server`、`stream-json`、`exec-json`、`acp`。
    pub protocol: String,
}

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| serde_json::from_str(SNAPSHOT).expect("defaults/models.json 格式不对"))
}

impl Catalog {
    pub fn model(&self, id: &str) -> Option<&ModelSpec> {
        self.models.iter().find(|m| m.id == id)
    }

    pub fn provider(&self, id: &str) -> Option<&ProviderSpec> {
        self.providers.iter().find(|p| p.id == id)
    }
}

impl Price {
    /// 按用量算一次请求的花费。缓存读写没单价的按输入价算。
    pub fn cost(&self, usage: &TokenUsage) -> f64 {
        let prompt = usage.prompt_total();
        let (input, output, cache_read, cache_write) = match self
            .tiers
            .iter()
            .filter(|t| prompt > t.above_tokens)
            .max_by_key(|t| t.above_tokens)
        {
            Some(t) => (t.input, t.output, t.cache_read, t.cache_write),
            None => (self.input, self.output, self.cache_read, self.cache_write),
        };
        let tokens = |n: Option<u64>| n.unwrap_or(0) as f64;
        (tokens(usage.input) * input
            + tokens(usage.output) * output
            + tokens(usage.cache_read) * cache_read.unwrap_or(input)
            + tokens(usage.cache_write) * cache_write.unwrap_or(input))
            / 1_000_000.0
    }
}

impl ModelSpec {
    /// 一次请求最多输出多少（含思考）。官方查过的用目录里的；别的先看 REFRESH 从 models.dev 拿到的（`prices::refreshed_limit`）。
    pub fn output_limit(&self, thinking: bool) -> Option<u64> {
        let refreshed = (self.max_output_from != MaxOutputFrom::Official).then(|| super::prices::refreshed_limit(&self.id)).flatten();
        let base = refreshed.or(self.max_output);
        if thinking { self.max_output_thinking.or(base) } else { base }
    }

    /// 用量 × 价格表。先查 API 价格表（`prices.rs`，站主能改、人民币按汇率折）；百炼新加坡用目录里的地域价；
    /// 都查不到用目录里的价格。没价格或用量里一个数都没有：`unknown`。
    pub fn cost(&self, usage: &TokenUsage, region: Option<&str>) -> Cost {
        let has_numbers = usage.input.is_some() || usage.output.is_some();
        if !has_numbers {
            return Cost::unknown();
        }
        let regional = region.and_then(|r| self.region_prices.get(r)).map(|p| p.cost(usage));
        let usd = regional
            .or_else(|| super::prices::usd_for(&self.api_model, usage))
            .or_else(|| self.price.as_ref().map(|p| p.cost(usage)));
        // 供应商自己的联网搜索按次另收（v1.1.1，`search::fee`）。
        let searches = usage.web_searches.unwrap_or(0) as f64 * super::search::fee(&self.provider).unwrap_or(0.0);
        match usd {
            Some(usd) => Cost {
                usd: Some(usd + searches),
                source: CostSource::Priced,
            },
            None => Cost::unknown(),
        }
    }
}

// ───────────────────────── 模型列表 ─────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EntryGroup {
    /// Peck Loop + API 模型。
    Peck,
    /// CLI 引擎。
    Cli,
}

/// 模型列表里的一项。`id` 就是发任务时的「谁来干」。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelEntry {
    /// `api:anthropic/claude-opus-5-5`、`cli:codex`。
    pub id: String,
    pub group: EntryGroup,
    pub label: String,
    /// 供应商或引擎的 id，和它的显示名（列表按它分组）。
    pub provider: String,
    pub provider_label: String,
    pub available: bool,
    /// 不能用时写原因：「没配 Key」「没检测到」「先跑 gcloud auth application-default login」。
    #[serde(default)]
    pub unavailable_reason: Option<String>,
    #[serde(default)]
    pub thinking: Option<Thinking>,
    #[serde(default)]
    pub efforts: Vec<String>,
    #[serde(default)]
    pub context_window: Option<u64>,
    /// 每百万 tokens，币种见 `currency`（价格表里的，站主能改）。
    #[serde(default)]
    pub price: Option<Price>,
    /// `CNY`（国内的模型按人民币记）；空着是美元。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    pub caps: AgentCaps,
    /// CLI 的版本。
    #[serde(default)]
    pub version: Option<String>,
    /// CLI 引擎当前用的账号（设置里起的名字，比如「工作」）。API 和没配账号的为空。
    #[serde(default)]
    pub account: Option<String>,
    /// 转换器按哪个版本的 CLI 写的（录夹具时的版本）。和 `version` 里的版本号不一样就提示「格式可能变了」。
    #[serde(default)]
    pub tested_version: Option<String>,
    /// CLI 在哪找到的（家目录写成 `~`）。设置里给站主看。
    #[serde(default)]
    pub location: Option<String>,
}

/// 录夹具时各家 CLI 的版本（2026-11-12）。升级 CLI 后重录夹具、确认转换器没问题再改这里。
pub const TESTED_VERSIONS: [(&str, &str); 4] = [
    ("claude-code", "2.1.322"),
    ("codex", "0.167.2"),
    // 夹具是 1.4.15 录的；1.4.18 在 2026-11-13 真跑核对过，事件的格式没变。
    ("muse", "1.4.18"),
    ("grok", "1.0.77"),
];

pub fn tested_version(engine: &str) -> Option<String> {
    TESTED_VERSIONS.iter().find(|(e, _)| *e == engine).map(|(_, v)| v.to_string())
}

/// 哪些东西能用。
#[derive(Debug, Clone, Default)]
pub struct Availability {
    /// `?mock` 和测试：全部当能用。
    pub all: bool,
    /// (供应商 id, 钥匙串里有没有 Key)
    pub keys: Vec<(String, bool)>,
    /// ADC 在、Project ID 填了。
    pub vertex_ready: bool,
    pub vertex_adc: bool,
    pub engines: Vec<EngineProbe>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EngineProbe {
    pub id: String,
    pub found: bool,
    pub version: Option<String>,
    /// 在哪找到的（家目录写成 `~`）。
    pub location: Option<String>,
}

impl EngineProbe {
    pub fn all_found() -> Vec<Self> {
        catalog()
            .engines
            .iter()
            .map(|e| Self {
                id: e.id.clone(),
                found: true,
                version: None,
                location: None,
            })
            .collect()
    }

    /// 在「CLI 目录」、站主 shell 的 PATH、常见的安装位置里找（`GatewayConfig::search_path`）；找到了顺手取版本和位置。
    pub async fn detect(config: &super::config::GatewayConfig) -> Vec<Self> {
        let path = config.search_path();
        let mut out = Vec::new();
        for engine in &catalog().engines {
            let resolved = crate::agent::resolve_command_path(&engine.command, &path).await;
            let version = match &resolved {
                Some(bin) => crate::agent::probe_command_version(bin, &path, &HashMap::new())
                    .await
                    .ok(),
                None => None,
            };
            out.push(Self {
                id: engine.id.clone(),
                found: resolved.is_some(),
                version,
                location: resolved.as_deref().map(super::config::tilde),
            });
        }
        out
    }
}

pub fn model_entries(catalog: &Catalog, available: &Availability) -> Vec<ModelEntry> {
    let mut out = Vec::new();
    for model in &catalog.models {
        let Some(provider) = catalog.provider(&model.provider) else {
            continue;
        };
        let reason = if available.all {
            None
        } else {
            match provider.auth {
                Auth::Key => {
                    let saved = available
                        .keys
                        .iter()
                        .any(|(id, saved)| id == &provider.id && *saved);
                    (!saved).then(|| "没配 Key".to_string())
                }
                Auth::Adc if !available.vertex_adc => {
                    Some("先跑 gcloud auth application-default login".to_string())
                }
                Auth::Adc if !available.vertex_ready => {
                    Some("设置里填 Vertex AI 的 Project ID".to_string())
                }
                Auth::Adc => None,
            }
        };
        let table = super::prices::row_for(&model.api_model);
        out.push(ModelEntry {
            id: format!("api:{}", model.id),
            group: EntryGroup::Peck,
            label: model.label.clone(),
            provider: provider.id.clone(),
            provider_label: provider.label.clone(),
            available: reason.is_none(),
            unavailable_reason: reason,
            thinking: Some(model.thinking),
            efforts: model.efforts.clone(),
            context_window: model.context_window,
            price: table.as_ref().map(|r| Price {
                input: r.input,
                output: r.output,
                cache_read: r.cache_read,
                cache_write: r.cache_write,
                tiers: r.tiers.clone(),
            }).or_else(|| model.price.clone()),
            currency: table.as_ref().filter(|r| r.currency == super::prices::Currency::Cny).map(|_| "CNY".to_string()),
            caps: AgentCaps::peck_loop(),
            version: None,
            account: None,
            tested_version: None,
            location: None,
        });
    }
    for engine in &catalog.engines {
        let probe = available.engines.iter().find(|p| p.id == engine.id);
        let found = available.all || probe.is_some_and(|p| p.found);
        let caps = AgentCaps::for_engine(&engine.id);
        out.push(ModelEntry {
            id: format!("cli:{}", engine.id),
            group: EntryGroup::Cli,
            label: engine.label.clone(),
            provider: engine.id.clone(),
            provider_label: engine.label.clone(),
            available: found,
            unavailable_reason: (!found).then(|| "没检测到".to_string()),
            thinking: None,
            efforts: Vec::new(),
            context_window: None,
            price: None,
            currency: None,
            caps,
            version: probe.and_then(|p| p.version.clone()),
            account: None,
            tested_version: tested_version(&engine.id),
            location: probe.and_then(|p| p.location.clone()),
        });
    }
    out
}

#[cfg(test)]
mod version_tests {
    use super::*;

    #[test]
    fn removed_engines_have_no_tested_version() {
        assert_eq!(tested_version("antigravity"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_parses_and_every_model_has_a_provider() {
        let c = catalog();
        assert!(!c.models.is_empty());
        for m in &c.models {
            let p = c.provider(&m.provider).unwrap_or_else(|| panic!("{} 没有供应商", m.id));
            assert_eq!(m.id, format!("{}/{}", p.id, m.api_model));
            assert!(m.price.is_some(), "{} 没价格", m.id);
            assert!(m.max_output.is_some_and(|n| n >= 32_768), "{} 没有最大输出", m.id);
            assert_eq!(m.max_output_from, MaxOutputFrom::Official, "{} 的最大输出没查官方文档", m.id);
            assert!(p.models_dev.is_some(), "{} 没写 models.dev 的 id", p.id);
        }
        for id in ["anthropic", "openai", "deepseek", "aliyun", "google", "vertex-anthropic", "vertex-google"] {
            assert!(c.provider(id).is_some(), "少了供应商 {id}");
        }
        let engines: Vec<&str> = c.engines.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(engines, ["claude-code", "codex", "muse", "grok"]);
    }

    #[test]
    fn cost_uses_cache_prices_and_context_tiers() {
        let price = Price {
            input: 1.0,
            output: 5.0,
            cache_read: Some(0.1),
            cache_write: None,
            tiers: vec![PriceTier {
                above_tokens: 272_000,
                input: 2.0,
                output: 7.5,
                cache_read: Some(0.2),
                cache_write: None,
            }],
        };
        // 提示 25.1 万，没过 27.2 万那一档。
        let small = TokenUsage {
            input: Some(100_000),
            output: Some(10_000),
            cache_read: Some(150_000),
            cache_write: Some(1_000),
            ..Default::default()
        };
        // (10万×1 + 1万×5 + 15万×0.1 + 1千×1（缓存写没单价按输入价）) / 百万
        assert!((price.cost(&small) - 0.166).abs() < 1e-9);
        let big = TokenUsage {
            input: Some(300_000),
            output: Some(0),
            ..Default::default()
        };
        assert!((price.cost(&big) - 0.6).abs() < 1e-9);
    }

    #[test]
    fn output_limit_follows_the_thinking_mode() {
        let qwen = catalog().model("aliyun/qwen4-max").unwrap();
        assert_eq!((qwen.output_limit(false), qwen.output_limit(true)), (Some(131_072), Some(262_144)));
        let opus = catalog().model("anthropic/claude-opus-5-5").unwrap();
        assert_eq!((opus.output_limit(false), opus.output_limit(true)), (Some(128_000), Some(128_000)));
        assert_eq!(catalog().model("deepseek/deepseek-flash").unwrap().output_limit(true), Some(393_216));
        assert_eq!(catalog().model("google/gemini-4-carbon").unwrap().output_limit(true), Some(65_536));
    }

    #[test]
    fn unknown_cost_is_not_zero() {
        let mut model = catalog().models[0].clone();
        let cost = model.cost(&TokenUsage::default(), None);
        assert_eq!(cost.usd, None);
        assert_eq!(cost.source, CostSource::Unknown);
        model.price = None;
        // 价格表里也查不到的模型。
        model.api_model = "no-such-model".into();
        let usage = TokenUsage {
            input: Some(10),
            output: Some(10),
            ..Default::default()
        };
        assert_eq!(model.cost(&usage, None).source, CostSource::Unknown);
    }

    #[test]
    fn region_price_wins_when_present() {
        let qwen = catalog().model("aliyun/qwen3.8-max").unwrap();
        let usage = TokenUsage {
            input: Some(1_000_000),
            output: Some(0),
            ..Default::default()
        };
        let beijing = qwen.cost(&usage, None).usd.unwrap();
        let singapore = qwen.cost(&usage, Some("singapore")).usd.unwrap();
        assert_ne!(beijing, singapore);
    }

    /// `?mock` 的模型列表就是这份（`src/dev/gatewayMock.ts` 读它），和这里算出来的一样。
    #[test]
    fn mock_model_list_fixture_is_current() {
        let entries = model_entries(catalog(), &Availability { all: true, ..Default::default() });
        let actual = serde_json::to_string_pretty(&entries).unwrap() + "\n";
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gateway/models-mock.json");
        if std::env::var_os("PECK_REGEN_FIXTURES").is_some() {
            std::fs::write(&path, &actual).unwrap();
            return;
        }
        assert_eq!(
            std::fs::read_to_string(&path).unwrap_or_default(),
            actual,
            "models-mock.json 过期了：PECK_REGEN_FIXTURES=1 cargo test gateway"
        );
    }

    #[test]
    fn entries_mark_missing_keys_and_adc() {
        let entries = model_entries(
            catalog(),
            &Availability {
                all: false,
                keys: vec![("anthropic".into(), true), ("openai".into(), false)],
                vertex_ready: false,
                vertex_adc: true,
                engines: vec![
                    EngineProbe { id: "codex".into(), found: true, version: Some("0.167.2".into()), location: None },
                ],
            },
        );
        let get = |id: &str| entries.iter().find(|e| e.id == id).unwrap();
        assert!(get("api:anthropic/claude-opus-5-5").available);
        assert_eq!(
            get("api:openai/gpt-6.1-sol").unavailable_reason.as_deref(),
            Some("没配 Key")
        );
        assert_eq!(
            get("api:vertex-anthropic/claude-opus-5-5@default").unavailable_reason.as_deref(),
            Some("设置里填 Vertex AI 的 Project ID")
        );
        assert!(get("cli:codex").available);
        assert_eq!(get("cli:codex").version.as_deref(), Some("0.167.2"));
        assert_eq!(get("cli:codex").tested_version.as_deref(), Some("0.167.2"));
        assert_eq!(get("api:anthropic/claude-haiku-5-5").tested_version, None);
        assert!(!get("cli:grok").available);
        // v0.8 起接力、审查在 AGENTS 里任意两家搭，列表里不再有固定的「流程」。
        assert!(!entries.iter().any(|e| e.id.starts_with("flow:")));
    }
}
