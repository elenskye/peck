//! 能力标记：界面和收尾按它降级（插不了话就把追加的话排到这一轮做完，续不上会话就不问收尾的提交说明）。

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentCaps {
    /// 能不能在它干活时追加一句话。
    pub steer: bool,
    /// 能不能续接上一次的会话。
    pub resume: bool,
}

impl AgentCaps {
    /// Peck Loop + 一家 API 模型。
    pub fn peck_loop() -> Self {
        Self { steer: true, resume: true }
    }

    /// 按引擎 id 取；Grok 的 ACP 一轮里插不了话，不认识的都不行。
    pub fn for_engine(engine: &str) -> Self {
        match engine {
            "peck" | "codex" | "claude-code" | "muse" => Self { steer: true, resume: true },
            "grok" => Self { steer: false, resume: true },
            _ => Self { steer: false, resume: false },
        }
    }
}
