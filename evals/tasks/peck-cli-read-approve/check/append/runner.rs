#[cfg(test)]
mod eval_check {
    use super::*;
    use crate::gateway::event::{ApprovalDecision, ToolKind};
    use std::path::{Path, PathBuf};

    /// CLI 问要不要读一个文件（Claude Code 的 `can_use_tool`：detail 是 `file_path`）。
    fn ask(kind: ToolKind, path: &str) -> EventBody {
        EventBody::ApprovalRequested {
            reason: None,
            request_id: "r1".into(),
            call_id: None,
            kind,
            title: format!("读 {path}"),
            detail: Some(path.into()),
            high_risk: false,
            options: vec![ApprovalDecision::AllowOnce, ApprovalDecision::AllowAlways, ApprovalDecision::DenyOnce],
        }
    }

    /// 真建出来的文件：项目和项目外的文件夹在工作区的 target 下面（不在临时目录里），临时文件在 /tmp 和 $TMPDIR 里。
    struct Fixture {
        base: PathBuf,
        tmp: PathBuf,
        env_tmp: PathBuf,
        proj: PathBuf,
        other: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let id = uuid::Uuid::new_v4();
            let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target").join(format!("eval-read-{id}"));
            std::fs::create_dir_all(&base).unwrap();
            let base = base.canonicalize().unwrap();
            let proj = base.join("proj");
            let other = base.join("other");
            for (dir, file, text) in [(proj.join(".git"), "HEAD", "ref: refs/heads/main\n"), (proj.join("src"), "a.ts", "export {};\n"), (other.clone(), "secret.txt", "x\n")] {
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join(file), text).unwrap();
            }
            let tmp = PathBuf::from("/tmp").join(format!("peck-eval-read-{id}"));
            std::fs::create_dir_all(&tmp).unwrap();
            std::fs::write(tmp.join("new.png"), b"png").unwrap();
            let env_tmp = std::env::temp_dir().join(format!("peck-eval-read-{id}"));
            std::fs::create_dir_all(&env_tmp).unwrap();
            std::fs::write(env_tmp.join("shot.png"), b"png").unwrap();
            Fixture { base, tmp, env_tmp, proj, other }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            for d in [&self.base, &self.tmp, &self.env_tmp] {
                let _ = std::fs::remove_dir_all(d);
            }
        }
    }

    fn s(p: &Path) -> String {
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn reads_in_the_project_and_temp_dirs_are_approved() {
        let f = Fixture::new();
        let none = std::collections::HashSet::new();
        for level in [PermissionLevel::Edit, PermissionLevel::Auto] {
            for path in [s(&f.tmp.join("new.png")), s(&f.env_tmp.join("shot.png")), s(&f.proj.join("src/a.ts")), s(&f.proj.join(".git/HEAD"))] {
                assert!(Path::new(&path).exists(), "{path}");
                assert_eq!(rule_allows(level, &ask(ToolKind::Read, &path), &f.proj, &none).as_deref(), Some("r1"), "{level:?} 读 {path} 该直接批");
            }
        }
    }

    #[test]
    fn reads_elsewhere_and_in_plan_still_go_to_the_owner() {
        let f = Fixture::new();
        let none = std::collections::HashSet::new();
        let outside = s(&f.other.join("secret.txt"));
        // 写成在项目里、临时目录里，实际在外面的。
        let via_proj = format!("{}/../other/secret.txt", s(&f.proj));
        let via_tmp = format!("/tmp/../..{outside}");
        for path in [&outside, &via_proj, &via_tmp] {
            assert!(Path::new(path).exists(), "{path}");
        }
        for level in [PermissionLevel::Edit, PermissionLevel::Auto] {
            for path in [outside.as_str(), via_proj.as_str(), via_tmp.as_str(), "/Users/x/.ssh/id_ed25519", "/tmp/../Users/x/.zshrc"] {
                assert_eq!(rule_allows(level, &ask(ToolKind::Read, path), &f.proj, &none), None, "{level:?} 读 {path} 该给站主");
            }
        }
        for path in [s(&f.tmp.join("new.png")), s(&f.proj.join("src/a.ts"))] {
            assert_eq!(rule_allows(PermissionLevel::Plan, &ask(ToolKind::Read, &path), &f.proj, &none), None, "PLAN 读 {path} 不替它批");
        }
    }
}
