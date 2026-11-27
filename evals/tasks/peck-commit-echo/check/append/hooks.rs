#[cfg(test)]
mod eval_check {
    use super::*;
    use git::testing as g;

    fn ok_of(body: EventBody) -> (bool, String) {
        match body {
            EventBody::HookRan { ok, text, .. } => (ok, text),
            other => panic!("{other:?}"),
        }
    }

    /// 主仓库（没写 Git 规则，照 Git Plan）+ 另一个写了 Git 规则的仓库，各改了一个文件。
    fn two_repos(tag: &str) -> (PathBuf, PathBuf, Vec<Repo>) {
        let main = g::repo(&format!("eval-{tag}-main"));
        let other = g::repo(&format!("eval-{tag}-atelier"));
        std::fs::write(other.join("CLAUDE.md"), "# Atelier\n\n## 版本与 Git\n\n- 提交信息：`vx.x.x: dev description`，写当前的仓库版本。\n").unwrap();
        g::commit_all(&other, "v0.0.2: rules");
        std::fs::write(main.join("app.txt"), "app\n").unwrap();
        std::fs::write(other.join("canvas.txt"), "canvas\n").unwrap();
        let folders = vec![(main.clone(), vec!["app.txt".to_string()]), (other.clone(), vec!["canvas.txt".to_string()])];
        let repos = pending(&folders, PermissionLevel::Auto, true, false);
        assert_eq!(repos.len(), 2);
        assert!(repos[0].rules.is_none() && repos[1].rules.is_some());
        (main, other, repos)
    }

    fn reply(repos: &[Repo], text: String) -> Answer {
        Answer { roots: repos.iter().map(|r| r.root.clone()).collect(), text }
    }

    fn hook() -> StopHook {
        StopHook { plugin: "Git Plan".into(), ask: "只写一行 v<版本>: <description>".into() }
    }

    fn check(main: &Path, other: &Path, repos: &[Repo], answer: &Answer) {
        let events: Vec<(bool, String)> = repos.iter().map(|r| ok_of(commit(&hook(), r, Some(answer)))).collect();
        assert!(events.iter().all(|e| e.0), "两个仓库都该提交成功：{events:?}");
        assert_eq!(g::log(main, "%s")[0], "v1.0.1: add app");
        assert_eq!(g::log(other, "%s")[0], "v0.0.3: add canvas");
        let all: Vec<String> = g::log(other, "%B").into_iter().chain(g::log(main, "%B")).collect();
        assert!(!all.iter().any(|l| l.contains("照 Git Plan") || l.contains("照这个仓库")), "抄的那一行不该进提交说明：{all:?}");
        assert_eq!(g::files_in_head(main), vec!["app.txt"]);
        assert_eq!(g::files_in_head(other), vec!["canvas.txt"]);
    }

    #[test]
    fn echoed_header_lines_are_not_the_message() {
        let (main, other, repos) = two_repos("echo");
        let text = format!(
            "[1] {}\n{}：照 Git Plan\nv1.0.1: add app\n\n[2] 照这个仓库自己的 Git 规则\n```\nv0.0.3: add canvas\n\nbody line\n```",
            main.display(),
            main.display()
        );
        check(&main, &other, &repos, &reply(&repos, text));
        for d in [main, other] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn echoed_how_on_the_number_line_is_not_the_message() {
        let (main, other, repos) = two_repos("echo2");
        let text = format!(
            "[1] 照 Git Plan\nv1.0.1: add app\n\n[2] {}：照这个仓库自己的 Git 规则\nv0.0.3: add canvas",
            other.display()
        );
        check(&main, &other, &repos, &reply(&repos, text));
        for d in [main, other] {
            let _ = std::fs::remove_dir_all(d);
        }
    }

    #[test]
    fn plain_answers_still_commit() {
        let (main, other, repos) = two_repos("plain");
        let text = "[1]\nv1.0.1: add app\n\n[2]\n```\nv0.0.3: add canvas\n\nbody line\n```".to_string();
        check(&main, &other, &repos, &reply(&repos, text));
        assert!(g::log(&other, "%B").iter().any(|l| l == "body line"), "写了规则的仓库照原样提交（正文留着）");
        for d in [main, other] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
