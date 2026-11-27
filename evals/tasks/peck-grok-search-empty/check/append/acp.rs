#[cfg(test)]
mod eval_check {
    use super::*;

    fn line(update: Value) -> Value {
        json!({"jsonrpc": "2.0", "method": "session/update", "params": {"sessionId": "s", "update": update}})
    }

    /// 先开始一步（Grok 实际就是先发 `tool_call`），再完成它；给回这一步完成时的状态。
    fn run(c: &mut AcpConverter, id: &str, kind: &str, name: &str, input: Value, raw_output: Value, text: &str) -> Option<ToolStatus> {
        let mut events: Vec<EventBody> = Vec::new();
        events.extend(c.feed(&line(json!({
            "sessionUpdate": "tool_call", "toolCallId": id, "title": name, "kind": kind, "rawInput": input,
            "_meta": {"x.ai/tool": {"version": 1, "name": name, "kind": kind, "namespace": "grok_build"}}
        }))).into_iter().map(|e| e.body));
        events.extend(c.feed(&line(json!({
            "sessionUpdate": "tool_call_update", "toolCallId": id, "status": "completed",
            "content": [{"type": "content", "content": {"type": "text", "text": text}}], "rawOutput": raw_output
        }))).into_iter().map(|e| e.body));
        events.into_iter().find_map(|b| match b {
            EventBody::ToolCallCompleted { call_id, status, .. } if call_id == id => Some(status),
            _ => None,
        })
    }

    #[test]
    fn a_search_that_found_nothing_is_ok() {
        let mut c = AcpConverter::new("grok", Some("/proj".into()));
        let got = run(&mut c, "g1", "search", "grep", json!({"pattern": "leftover_flag", "path": "/proj/src"}),
            json!({"type": "GrepSearch", "exit_code": 1, "match_count": 0}), "found 0 matches");
        assert_eq!(got, Some(ToolStatus::Ok), "没搜到（退出码 1）不算失败");
    }

    #[test]
    fn a_search_that_really_broke_still_fails() {
        let mut c = AcpConverter::new("grok", Some("/proj".into()));
        let got = run(&mut c, "g2", "search", "grep", json!({"pattern": "(", "path": "/proj/src"}),
            json!({"type": "GrepSearch", "exit_code": 2}), "regex parse error");
        assert_eq!(got, Some(ToolStatus::Failed), "搜索本身出错（退出码 2）还是失败");
    }

    #[test]
    fn a_command_that_exits_1_still_fails() {
        let mut c = AcpConverter::new("grok", Some("/proj".into()));
        let got = run(&mut c, "r1", "execute", "run_terminal_command", json!({"command": "pnpm test"}),
            json!({"type": "Bash", "exit_code": 1}), "1 failed");
        assert_eq!(got, Some(ToolStatus::Failed), "跑命令退出码 1 还是失败");
    }

    #[test]
    fn a_search_that_found_something_is_ok() {
        let mut c = AcpConverter::new("grok", Some("/proj".into()));
        let got = run(&mut c, "g3", "search", "grep", json!({"pattern": "fn main", "path": "/proj/src"}),
            json!({"type": "GrepSearch", "exit_code": 0, "match_count": 2}), "found 2 matches");
        assert_eq!(got, Some(ToolStatus::Ok));
    }
}
