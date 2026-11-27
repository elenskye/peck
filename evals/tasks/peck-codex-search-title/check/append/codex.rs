#[cfg(test)]
mod eval_check {
    use super::*;

    fn item(method: &str, id: &str, query: &str, action: Value) -> Value {
        json!({"method": method, "params": {"threadId": "t1", "turnId": "u1", "item": {"type": "webSearch", "id": id, "query": query, "action": action}}})
    }

    /// 喂进去，给回出的事件（JSON，和界面收到的一样）。
    fn feed(c: &mut CodexConverter, line: &Value) -> Vec<Value> {
        c.feed(line).into_iter().map(|e| serde_json::to_value(&e.body).unwrap()).collect()
    }

    fn of<'a>(events: &'a [Value], id: &str) -> Vec<&'a Value> {
        events.iter().filter(|e| e["callId"] == id || e["call_id"] == id).collect()
    }

    /// 这一步：只开始一次、完成在开始之后；给回最后写的标题（界面最后看到的）。
    fn final_title(events: &[Value], id: &str) -> String {
        let mine = of(events, id);
        let started: Vec<usize> = mine.iter().enumerate().filter(|(_, e)| e["type"] == "tool_call.started").map(|(i, _)| i).collect();
        let completed = mine.iter().position(|e| e["type"] == "tool_call.completed");
        assert_eq!(started.len(), 1, "一次搜索是一步（只开始一次）：{mine:?}");
        assert!(completed.is_some_and(|c| c > started[0]), "要先开始、再完成：{mine:?}");
        mine.iter().rev().find_map(|e| e["title"].as_str()).unwrap_or("").to_string()
    }

    fn run(id: &str, start_query: &str, start_action: Value, done_query: &str, done_action: Value) -> String {
        let mut c = CodexConverter::new(None);
        let mut events = feed(&mut c, &item("item/started", id, start_query, start_action));
        events.extend(feed(&mut c, &item("item/completed", id, done_query, done_action)));
        final_title(&events, id)
    }

    #[test]
    fn an_opened_page_shows_its_url() {
        let title = run("ws1", "", Value::Null, "https://a.dev/x", json!({"type": "openPage", "url": "https://a.dev/x"}));
        assert!(title.starts_with("读网页") && title.contains("https://a.dev/x"), "要「读网页 <网址>」，实际：{title}");
    }

    #[test]
    fn a_search_shows_what_it_searched_for() {
        let title = run("ws2", "", Value::Null, "tauri tray icon", json!({"type": "search", "query": "tauri tray icon"}));
        assert!(title.starts_with("搜网页") && title.contains("tauri tray icon"), "要「搜网页 <关键词>」，实际：{title}");
    }

    #[test]
    fn a_find_in_page_shows_what_it_looked_for() {
        let title = run("ws3", "", Value::Null, "", json!({"type": "findInPage", "url": "https://v2.tauri.app/start/", "pattern": "tray"}));
        assert!(title.starts_with("在网页里找") && title.contains("tray"), "要「在网页里找 <词>」，实际：{title}");
    }

    #[test]
    fn a_query_known_at_start_shows_right_away() {
        let mut c = CodexConverter::new(None);
        let action = json!({"type": "search", "query": "tauri 2.9"});
        let started = feed(&mut c, &item("item/started", "ws4", "tauri 2.9", action.clone()));
        let now: Vec<&str> = of(&started, "ws4").iter().filter(|e| e["type"] == "tool_call.started").filter_map(|e| e["title"].as_str()).collect();
        assert!(matches!(&now[..], [t] if t.starts_with("搜网页") && t.contains("tauri 2.9")), "开始时就有搜索词的当场出：{started:?}");
        let mut events = started.clone();
        events.extend(feed(&mut c, &item("item/completed", "ws4", "tauri 2.9", action)));
        let title = final_title(&events, "ws4");
        assert!(title.starts_with("搜网页") && title.contains("tauri 2.9"), "要「搜网页 <关键词>」，实际：{title}");
    }
}
