#[cfg(test)]
mod eval_check {
    use super::*;

    const ROOT: &str = "/Users/x/proj";

    /// CLI 的命令（不在 Peck 的沙箱里）：只看有没有 Delete。
    fn cli(cmd: &str) -> Vec<RiskKind> {
        assess_cli(cmd, Path::new(ROOT)).into_iter().map(|r| r.kind).collect()
    }

    /// 测试进程的 HOME 是不是站主的家目录（不在临时目录、不在 ROOT 里）；不是的话看 `~` 的那句跳过。
    fn home_is_outside() -> bool {
        let h = std::env::var("HOME").unwrap_or_default();
        !h.is_empty() && !h.starts_with(ROOT) && !["/tmp", "/private/tmp", "/var/folders", "/private/var/folders"].iter().any(|s| h.starts_with(s))
    }

    #[test]
    fn removing_the_dir_it_made_with_mktemp_is_not_asked() {
        // Grok 跑全量测试的写法。
        let grok = "set -o pipefail\nT=$(mktemp -d)\necho \"TMP=$T\"\nPECK_DATA_DIR=\"$T/data\" PECK_SHADOW_ROOT=\"$T/shadow\" cargo test --manifest-path src-tauri/Cargo.toml\nec=$?\nrm -rf \"$T\"\nexit $ec";
        assert!(cli(grok).is_empty(), "{grok} → {:?}", cli(grok));
        for c in [
            "D=\"$(mktemp -d /tmp/x.XXXX)\" && rm -rf \"${D}\"",
            "T=$(mktemp -d); cargo test; rm -rf \"$T\"",
            "T=\"$(mktemp -d)\" && pnpm build && rm -rf \"$T\"",
        ] {
            assert!(!cli(c).contains(&RiskKind::Delete), "{c} → {:?}", cli(c));
        }
    }

    #[test]
    fn other_removals_of_a_variable_still_ask() {
        for c in [
            // T 空了就是删根目录下的东西。
            "T=$(mktemp -d); rm -rf \"$T\"/*",
            // 中途改成了别的。
            "T=$(mktemp -d); T=$HOME; rm -rf \"$T\"",
            // 没赋过值。
            "rm -rf \"$T\"",
            // 删的是另一个变量。
            "T=$(mktemp -d); rm -rf \"$U\"",
            // 同一句里还删了项目外的。
            "T=$(mktemp -d); rm -rf \"$T\" /Users/x/other",
        ] {
            assert!(cli(c).contains(&RiskKind::Delete), "{c} → {:?}", cli(c));
        }
    }

    #[test]
    fn plain_cases_unchanged() {
        assert!(cli("rm -rf /Users/x/other").contains(&RiskKind::Delete));
        assert!(cli("echo a | xargs rm").contains(&RiskKind::Delete));
        if home_is_outside() {
            assert!(cli("rm -rf ~/x").contains(&RiskKind::Delete));
        }
        assert!(cli("rm -rf build").is_empty(), "{:?}", cli("rm -rf build"));
        assert!(cli("rm -rf /tmp/peck-x").is_empty(), "{:?}", cli("rm -rf /tmp/peck-x"));
    }
}
