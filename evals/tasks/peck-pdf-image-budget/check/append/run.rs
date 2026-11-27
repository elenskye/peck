#[cfg(test)]
mod eval_check {
    use super::*;
    use crate::gateway::mock::{ScriptTurn, ScriptedModel};
    use crate::flow::DispatchPlan;
    use crate::gateway::event::TokenUsage;
    use crate::gateway::Part;
    use std::time::Duration;

    /// 一份 `n` 页、没有文字层的 PDF（每页只画一个方块，像扫描件）。
    fn scanned_pdf(n: usize) -> Vec<u8> {
        let mut objs: Vec<String> = vec![
            "<< /Type /Catalog /Pages 2 0 R >>".into(),
            format!("<< /Type /Pages /Count {n} /Kids [{}] >>", (0..n).map(|i| format!("{} 0 R", 3 + 2 * i)).collect::<Vec<_>>().join(" ")),
        ];
        for i in 0..n {
            objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Contents {} 0 R >>", 4 + 2 * i));
            let draw = format!("0.2 g {} 40 120 160 re f", 20 + i * 5);
            objs.push(format!("<< /Length {} >>\nstream\n{draw}\nendstream", draw.len()));
        }
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut offsets = vec![];
        for (i, o) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
        for off in offsets {
            out.extend(format!("{off:010} 00000 n \n").as_bytes());
        }
        out.extend(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
        out
    }

    fn turn(text: &str, tools: Vec<(String, serde_json::Value)>) -> ScriptTurn {
        ScriptTurn { reasoning: None, text: Some(text.into()), tool_calls: tools, usage: TokenUsage { input: Some(2000), output: Some(50), ..Default::default() } }
    }

    /// 让 `model_id` 读一份 20 页的扫描件，数它下一次请求里带了几张图。
    async fn images_sent(model_id: &str, number: u64) -> usize {
        let root = std::env::temp_dir().join(format!("peck-eval-pdf-{}", uuid::Uuid::new_v4()));
        let ws_dir = root.join("ws");
        std::fs::create_dir_all(&ws_dir).unwrap();
        std::fs::write(ws_dir.join("scan.pdf"), scanned_pdf(20)).unwrap();
        let mut store = Store::open(&root.join("peck.db")).unwrap();
        let ws = crate::workspace::Workspace { id: format!("w{number}"), path: ws_dir.to_string_lossy().into_owned(), name: "扫描件".into(), last_opened_at: 0, git_branch: None, hidden: false, settings: Default::default() };
        store.save_workspace(&ws).unwrap();
        let session = store.create_session(&ws.id, None).unwrap();
        store.create_run(&session.id, "占号", number, &DispatchPlan { steps: vec![] }).unwrap();
        let store = Arc::new(Mutex::new(store));
        let model = Arc::new(ScriptedModel::new(
            model_id,
            vec![
                turn("先读一下。", vec![("read_pdf".into(), serde_json::json!({ "path": "scan.pdf", "pages": "1-20" }))]),
                turn("读完了。", vec![]),
            ],
            Duration::ZERO,
        ));
        let requests = model.requests.clone();
        let active: Arc<Mutex<HashMap<String, ActiveRunContext>>> = Arc::default();
        let run = PeckRun {
            store: store.clone(),
            active_runs: active.clone(),
            session_id: session.id.clone(),
            prompt: "看看这份扫描件".into(),
            who: format!("api:{model_id}"),
            permission: Some("plan".into()),
            level: PermissionLevel::Plan,
            model_id: model_id.into(),
            effort: None,
            cost_cap: None,
            env: vec![("PATH".into(), std::env::var("PATH").unwrap_or_default())],
            worktree: false,
            team: None,
            team_notes: vec![],
            images: vec![],
            search: Default::default(),
            compact: None,
        };
        let (tx, mut rx) = mpsc::unbounded_channel::<AgentEvent>();
        start_peck_run(run, model, move |e| {
            let _ = tx.send(e.clone());
        })
        .unwrap();
        let deadline = tokio::time::Instant::now() + Duration::from_secs(120);
        loop {
            let e = tokio::time::timeout_at(deadline, rx.recv()).await.expect("跑太久了").expect("事件断了");
            if matches!(e.body, EventBody::TurnCompleted { .. }) && e.subagent_id.is_none() {
                break;
            }
        }
        for _ in 0..300 {
            if active.lock().unwrap().is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let reqs = requests.lock().unwrap();
        assert!(reqs.len() >= 2, "模型只被问了 {} 次", reqs.len());
        let n = reqs[1].messages.iter().flat_map(|m| m.parts.iter()).filter(|p| matches!(p, Part::Image { .. })).count();
        let _ = std::fs::remove_dir_all(&root);
        n
    }

    #[tokio::test]
    async fn a_million_token_model_gets_all_twenty_page_images() {
        let spec = crate::gateway::catalog::catalog().model("anthropic/claude-haiku-5-5").unwrap();
        assert!(spec.vision && spec.context_window.unwrap_or(0) >= 1_000_000, "前提：这是个能看图、100 万窗口的模型");
        assert_eq!(images_sent("anthropic/claude-haiku-5-5", 980_501).await, 20, "100 万的模型一次 20 页要给满 20 张");
    }
}
