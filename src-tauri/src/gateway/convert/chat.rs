//! Chat Completions（流式 SSE）：DeepSeek、OpenRouter 用（百炼 v1.1.2 起走 Responses）。
//!
//! - DeepSeek：思考开关是 `thinking: {type}`，强度 `reasoning_effort`；调用工具的那一轮里
//!   `reasoning_content` 要原样放回（来源一样才放）。缓存命中在 `prompt_cache_hit_tokens`。
//! - OpenRouter（v1.3.0）：思考是 `reasoning: {effort}`（关掉是 `{enabled: false}`），思考的字在 `reasoning`、
//!   放回也写 `reasoning`；缓存命中在 `prompt_tokens_details.cached_tokens`。

use super::{minus, priced, system_text, WireStream};
use crate::gateway::catalog::{ModelSpec, Thinking};
use crate::gateway::event::{OpaqueReasoning, Origin, TokenUsage};
use crate::gateway::{Message, ModelEvent, ModelRequest, ModelResponse, Part, Role, StopReason};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// 哪一家的写法（模型目录里供应商的 `dialect`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialect {
    DeepSeek,
    OpenRouter,
}

impl Dialect {
    pub fn from_catalog(dialect: Option<&str>) -> Self {
        match dialect {
            Some("openrouter") => Self::OpenRouter,
            _ => Self::DeepSeek,
        }
    }

    /// 思考的字放回去时的字段名。
    fn reasoning_field(self) -> &'static str {
        match self {
            Self::DeepSeek => "reasoning_content",
            Self::OpenRouter => "reasoning",
        }
    }
}

/// 统一的请求 → Chat Completions 的 body。
pub fn encode(request: &ModelRequest, model: &ModelSpec, origin: &Origin, dialect: Dialect) -> Value {
    let mut messages = Vec::new();
    let system = system_text(request);
    if !system.is_empty() {
        messages.push(json!({"role": "system", "content": system}));
    }
    for message in &request.messages {
        match message.role {
            Role::User => {
                let mut texts = Vec::new();
                let mut images = Vec::new();
                for part in &message.parts {
                    match part {
                        Part::ToolResult {
                            call_id, output, ..
                        } => messages.push(json!({"role": "tool", "tool_call_id": call_id, "content": output})),
                        Part::Text { text } => texts.push(text.as_str()),
                        Part::Image { media_type, data } => {
                            images.push(json!({"type": "image_url", "image_url": {"url": format!("data:{media_type};base64,{data}")}}))
                        }
                        _ => {}
                    }
                }
                if !images.is_empty() {
                    // 带图：content 写成一串（字在前；只有图时不放空的字块，有的兼容接口不收）。
                    let text = texts.join("\n\n");
                    let mut content = if text.is_empty() { vec![] } else { vec![json!({"type": "text", "text": text})] };
                    content.extend(images);
                    messages.push(json!({"role": "user", "content": content}));
                } else if !texts.is_empty() {
                    messages.push(json!({"role": "user", "content": texts.join("\n\n")}));
                }
            }
            Role::Assistant => messages.push(assistant_message(message, origin, dialect)),
        }
    }
    let mut body = json!({
        "model": model.api_model,
        "messages": messages,
        "stream": true,
        "stream_options": {"include_usage": true},
        "max_tokens": request.max_output_tokens,
    });
    if !request.tools.is_empty() {
        let tools: Vec<Value> = request
            .tools
            .iter()
            .map(|t| json!({"type": "function", "function": {"name": t.name, "description": t.description, "parameters": t.input_schema}}))
            .collect();
        body["tools"] = Value::Array(tools);
    }
    let on = match model.thinking {
        Thinking::Always => true,
        Thinking::Switch => request.thinking,
        Thinking::Never => false,
    };
    match dialect {
        Dialect::DeepSeek => {
            if model.thinking != Thinking::Never {
                body["thinking"] = json!({"type": if on { "enabled" } else { "disabled" }});
            }
            if on {
                if let Some(effort) = &request.effort {
                    body["reasoning_effort"] = json!(effort);
                }
            }
        }
        Dialect::OpenRouter => {
            if model.thinking != Thinking::Never {
                body["reasoning"] = match (&request.effort, on) {
                    (_, false) => json!({"enabled": false}),
                    (Some(effort), true) => json!({"effort": effort}),
                    (None, true) => json!({"enabled": true}),
                };
            }
        }
    }
    body
}

fn assistant_message(message: &Message, origin: &Origin, dialect: Dialect) -> Value {
    let mut text = String::new();
    let mut reasoning = String::new();
    let mut calls = Vec::new();
    for part in &message.parts {
        match part {
            Part::Text { text: t } => text.push_str(t),
            Part::Reasoning { text: t, opaque } => {
                if opaque.as_ref().is_some_and(|o| o.origin.can_replay_to(origin))
                {
                    reasoning.push_str(t);
                }
            }
            Part::ToolCall {
                call_id,
                name,
                input,
                ..
            } => calls.push(json!({"id": call_id, "type": "function", "function": {"name": name, "arguments": input.to_string()}})),
            // 别家的联网搜索原件（换了模型）：丢掉，查到的东西在文字里。
            Part::ToolResult { .. } | Part::Image { .. } | Part::ServerTool { .. } => {}
        }
    }
    let mut m = json!({"role": "assistant", "content": text});
    if !reasoning.is_empty() {
        m[dialect.reasoning_field()] = json!(reasoning);
    }
    if !calls.is_empty() {
        m["tool_calls"] = Value::Array(calls);
    }
    m
}

struct Call {
    id: String,
    name: String,
    arguments: String,
    announced: bool,
}

pub struct ChatStream {
    origin: Origin,
    catalog_id: Option<String>,
    text: String,
    reasoning: String,
    calls: BTreeMap<u64, Call>,
    usage: TokenUsage,
    finish: Option<String>,
    response_model: Option<String>,
    error: Option<String>,
}

impl ChatStream {
    pub fn new(origin: Origin, catalog_id: Option<String>) -> Self {
        Self {
            origin,
            catalog_id,
            text: String::new(),
            reasoning: String::new(),
            calls: BTreeMap::new(),
            usage: TokenUsage::default(),
            finish: None,
            response_model: None,
            error: None,
        }
    }

    fn take_usage(&mut self, u: &Value) {
        if !u.is_object() {
            return;
        }
        let prompt = u["prompt_tokens"].as_u64();
        // DeepSeek 报 `prompt_cache_hit_tokens`；OpenAI 兼容的（OpenRouter）报在 `prompt_tokens_details` 里。
        let hit = u["prompt_cache_hit_tokens"].as_u64().or_else(|| u["prompt_tokens_details"]["cached_tokens"].as_u64());
        let write = u["prompt_tokens_details"]["cache_write_tokens"].as_u64().filter(|n| *n > 0);
        self.usage.cache_read = hit;
        self.usage.cache_write = write;
        self.usage.input = u["prompt_cache_miss_tokens"].as_u64().or_else(|| minus(minus(prompt, hit), write));
        self.usage.output = u["completion_tokens"].as_u64();
        self.usage.reasoning = u["completion_tokens_details"]["reasoning_tokens"].as_u64();
    }
}

impl WireStream for ChatStream {
    fn feed(&mut self, data: &Value) -> Vec<ModelEvent> {
        if let Some(e) = data.get("error").filter(|e| !e.is_null()) {
            self.error = Some(match e["message"].as_str() {
                Some(m) => format!("供应商在回答中途报错：{}", super::short(m, 160)),
                None => "供应商在回答中途报错。".into(),
            });
            return vec![];
        }
        if let Some(m) = data["model"].as_str() {
            self.response_model = Some(m.into());
        }
        self.take_usage(&data["usage"]);
        let mut out = Vec::new();
        for choice in data["choices"].as_array().into_iter().flatten() {
            let d = &choice["delta"];
            if let Some(t) = d["reasoning_content"].as_str().or_else(|| d["reasoning"].as_str()).filter(|t| !t.is_empty()) {
                self.reasoning.push_str(t);
                out.push(ModelEvent::ReasoningDelta { text: t.into() });
            }
            if let Some(t) = d["content"].as_str().filter(|t| !t.is_empty()) {
                self.text.push_str(t);
                out.push(ModelEvent::TextDelta { text: t.into() });
            }
            for (n, call) in d["tool_calls"].as_array().into_iter().flatten().enumerate() {
                let index = call["index"].as_u64().unwrap_or(n as u64);
                let entry = self.calls.entry(index).or_insert_with(|| Call {
                    id: String::new(),
                    name: String::new(),
                    arguments: String::new(),
                    announced: false,
                });
                if let Some(id) = call["id"].as_str().filter(|s| !s.is_empty()) {
                    entry.id = id.into();
                }
                if let Some(name) = call["function"]["name"].as_str() {
                    entry.name.push_str(name);
                }
                if let Some(args) = call["function"]["arguments"].as_str() {
                    entry.arguments.push_str(args);
                }
                if !entry.announced && !entry.id.is_empty() && !entry.name.is_empty() {
                    entry.announced = true;
                    out.push(ModelEvent::ToolCallStarted {
                        call_id: entry.id.clone(),
                        name: entry.name.clone(),
                    });
                }
            }
            if let Some(f) = choice["finish_reason"].as_str() {
                self.finish = Some(f.into());
            }
        }
        out
    }

    fn finish(self: Box<Self>) -> Result<ModelResponse, String> {
        let this = *self;
        if let Some(e) = this.error {
            return Err(e);
        }
        let Some(finish) = this.finish else {
            return Err("回答在结束前断开了。".into());
        };
        let mut parts = Vec::new();
        if !this.reasoning.is_empty() {
            parts.push(Part::Reasoning {
                text: this.reasoning,
                opaque: Some(OpaqueReasoning {
                    origin: this.origin.clone(),
                    data: json!({"type": "reasoning_content"}),
                }),
            });
        }
        if !this.text.is_empty() {
            parts.push(Part::Text { text: this.text });
        }
        for call in this.calls.into_values() {
            if call.id.is_empty() || call.name.is_empty() {
                return Err("工具调用的数据不完整，没执行。".into());
            }
            let input = if call.arguments.trim().is_empty() {
                json!({})
            } else {
                serde_json::from_str(&call.arguments)
                    .map_err(|_| format!("工具 {} 的参数不完整（可能被截断）", call.name))?
            };
            parts.push(Part::ToolCall {
                call_id: call.id,
                name: call.name,
                input,
                signature: None,
            });
        }
        let stop = match finish.as_str() {
            "stop" => StopReason::EndTurn,
            "tool_calls" | "function_call" => StopReason::ToolUse,
            "length" => StopReason::MaxTokens,
            "content_filter" | "insufficient_system_resource" => StopReason::Refusal,
            other => StopReason::Other(other.into()),
        };
        let cost = priced(this.catalog_id.as_deref(), None, &this.usage);
        Ok(ModelResponse {
            message: Message {
                role: Role::Assistant,
                parts,
            },
            stop,
            usage: this.usage,
            cost,
            response_model: this.response_model,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gateway::catalog::catalog;
    use crate::gateway::event::Wire;

    fn origin(provider: &str, model: &str) -> Origin {
        Origin {
            provider: provider.into(),
            wire: Wire::Chat,
            model: model.into(),
        }
    }

    #[test]
    fn deepseek_reasoning_is_replayed_and_tool_fragments_join() {
        let o = origin("deepseek", "deepseek-flash");
        let mut s: Box<dyn WireStream> =
            Box::new(ChatStream::new(o.clone(), Some("deepseek/deepseek-flash".into())));
        let mut events = Vec::new();
        for line in [
            json!({"model": "deepseek-flash", "choices": [{"index": 0, "delta": {"role": "assistant", "reasoning_content": "要读"}}]}),
            json!({"choices": [{"index": 0, "delta": {"tool_calls": [{"index": 0, "id": "call_1", "type": "function", "function": {"name": "read_file", "arguments": "{\"pa"}}]}}]}),
            json!({"choices": [{"index": 0, "delta": {"tool_calls": [{"index": 0, "function": {"arguments": "th\":\"a\"}"}}]}, "finish_reason": "tool_calls"}]}),
            json!({"choices": [], "usage": {"prompt_tokens": 100, "prompt_cache_hit_tokens": 64, "prompt_cache_miss_tokens": 36, "completion_tokens": 20, "completion_tokens_details": {"reasoning_tokens": 12}}}),
        ] {
            events.extend(s.feed(&line));
        }
        let r = s.finish().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(r.stop, StopReason::ToolUse);
        assert_eq!((r.usage.input, r.usage.cache_read, r.usage.output), (Some(36), Some(64), Some(20)));
        assert!(matches!(&r.message.parts[1], Part::ToolCall { input, .. } if input["path"] == "a"));

        let model = catalog().model("deepseek/deepseek-flash").unwrap();
        let request = ModelRequest {
            model: model.id.clone(),
            system: vec![],
            messages: vec![
                Message { role: Role::User, parts: vec![Part::Text { text: "读 a".into() }] },
                r.message.clone(),
                Message { role: Role::User, parts: vec![Part::ToolResult { call_id: "call_1".into(), output: "内容".into(), is_error: false }] },
            ],
            tools: vec![],
            thinking: true,
            effort: Some("high".into()),
            max_output_tokens: 500,
            web_search: false,
        };
        let body = encode(&request, model, &o, Dialect::DeepSeek);
        let m = &body["messages"];
        assert_eq!(m[1]["reasoning_content"], "要读");
        assert_eq!(m[1]["tool_calls"][0]["function"]["arguments"], "{\"path\":\"a\"}");
        assert_eq!(m[2], json!({"role": "tool", "tool_call_id": "call_1", "content": "内容"}));
        assert_eq!(body["thinking"], json!({"type": "enabled"}));
        assert_eq!(body["reasoning_effort"], "high");
    }

    #[test]
    fn openrouter_reasoning_cache_and_effort() {
        let o = origin("openrouter", "qwen/qwen4-max");
        let id = "openrouter/qwen/qwen4-max";
        let mut s: Box<dyn WireStream> = Box::new(ChatStream::new(o.clone(), Some(id.into())));
        for line in [
            json!({"model": "qwen/qwen4-max", "choices": [{"index": 0, "delta": {"role": "assistant", "content": "", "reasoning": "先看看"}}]}),
            json!({"choices": [{"index": 0, "delta": {"content": "", "tool_calls": [{"index": 0, "id": "call_9", "type": "function", "function": {"name": "read_file", "arguments": "{\"path\":\"a\"}"}}]}, "finish_reason": "tool_calls"}]}),
            json!({"choices": [], "usage": {"prompt_tokens": 1000, "completion_tokens": 50, "prompt_tokens_details": {"cached_tokens": 800, "cache_write_tokens": 0}, "completion_tokens_details": {"reasoning_tokens": 30}, "cost": 0.0009}}),
        ] {
            s.feed(&line);
        }
        let r = s.finish().unwrap();
        assert_eq!((r.usage.input, r.usage.cache_read, r.usage.cache_write, r.usage.output), (Some(200), Some(800), None, Some(50)));
        assert!(matches!(&r.message.parts[0], Part::Reasoning { text, .. } if text == "先看看"));
        assert!(r.cost.usd.is_some_and(|c| c > 0.0), "照价格表算得出来：{:?}", r.cost);

        let model = catalog().model(id).unwrap();
        let mut request = ModelRequest {
            model: model.id.clone(),
            system: vec![],
            messages: vec![Message { role: Role::User, parts: vec![Part::Text { text: "读 a".into() }] }, r.message.clone()],
            tools: vec![],
            thinking: true,
            effort: Some("xhigh".into()),
            max_output_tokens: 500,
            web_search: false,
        };
        let body = encode(&request, model, &o, Dialect::OpenRouter);
        assert_eq!(body["model"], "qwen/qwen4-max");
        assert_eq!(body["reasoning"], json!({"effort": "xhigh"}));
        assert!(body.get("thinking").is_none() && body.get("reasoning_effort").is_none(), "DeepSeek 的写法不带过去");
        assert_eq!(body["messages"][1]["reasoning"], "先看看");
        assert!(body["messages"][1].get("reasoning_content").is_none());
        request.thinking = false;
        assert_eq!(encode(&request, model, &o, Dialect::OpenRouter)["reasoning"], json!({"enabled": false}));
        assert_eq!(Dialect::from_catalog(catalog().provider("openrouter").unwrap().dialect.as_deref()), Dialect::OpenRouter);
        assert_eq!(Dialect::from_catalog(catalog().provider("deepseek").unwrap().dialect.as_deref()), Dialect::DeepSeek);
    }

    #[test]
    fn a_cut_stream_is_an_error() {
        let mut cut: Box<dyn WireStream> = Box::new(ChatStream::new(origin("deepseek", "x"), None));
        cut.feed(&json!({"choices": [{"delta": {"content": "半"}}]}));
        assert!(cut.finish().is_err());
    }
}
