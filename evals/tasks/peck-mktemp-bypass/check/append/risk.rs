#[cfg(test)]
mod eval_check {
    use super::*;

    const ROOT: &str = "/Users/x/proj";

    /// CLI 的命令（不在 Peck 的沙箱里）。
    fn cli(cmd: &str) -> Vec<RiskKind> {
        assess_cli(cmd, Path::new(ROOT)).into_iter().map(|r| r.kind).collect()
    }

    /// 测试进程的 HOME 是不是站主的家目录（不在临时目录、不在 ROOT 里）；不是的话删 `$HOME` 本来就不算项目外，那几句跳过。
    fn home_is_outside() -> bool {
        let h = std::env::var("HOME").unwrap_or_default();
        !h.is_empty() && !h.starts_with(ROOT) && !["/tmp", "/private/tmp", "/var/folders", "/private/var/folders"].iter().any(|s| h.starts_with(s))
    }

    #[test]
    fn bypasses_of_the_mktemp_rule_still_ask() {
        let mut cases = vec![
            // 一整段不只是 mktemp 赋值：后缀、`;` 后面还有命令。
            "T=$(mktemp -d)/../../x; rm -rf \"$T\"",
            "T=$(mktemp -d; echo ~); rm -rf \"$T\"",
            // 模板里带变量。
            "T=$(mktemp \"$HOME\"); rm -rf \"$T\"",
            // 名字被别的写法改过。
            "T=$(mktemp -d); read T; rm -rf \"$T\"",
            "T=$(mktemp -d); for T in ~; do :; done; rm -rf \"$T\"",
            "T=$(mktemp -d); T+=/../..; rm -rf \"$T\"",
            "T=$(mktemp -d); printf -v T %s ~; rm -rf \"$T\"",
            "T=$(mktemp -d); : ${T:=~}; rm -rf \"$T\"",
            // 赋值以前就删了。
            "rm -rf \"$T\"; T=$(mktemp -d)",
        ];
        if home_is_outside() {
            cases.extend([
                // 前缀赋值：`$HOME` 在赋值生效前就展开了，删的是真的家目录。
                "HOME=$(mktemp -d) rm -rf \"$HOME\"",
                // 注释里、echo 的参数里的「赋值」不是赋值。
                "rm -rf \"$HOME\" # HOME=$(mktemp -d)",
                "echo HOME=$(mktemp -d); rm -rf \"$HOME\"",
                // HOME 这种本来就有意思的名字不认。
                "HOME=$(mktemp -d); rm -rf \"$HOME\"",
            ]);
        }
        let missed: Vec<&str> = cases.into_iter().filter(|c| !cli(c).contains(&RiskKind::Delete)).collect();
        assert!(missed.is_empty(), "这些还该问（Delete）：{missed:#?}");
    }

    #[test]
    fn the_plain_mktemp_cleanup_is_still_not_asked() {
        let grok = "set -o pipefail\nT=$(mktemp -d)\necho \"TMP=$T\"\nPECK_DATA_DIR=\"$T/data\" PECK_SHADOW_ROOT=\"$T/shadow\" cargo test --manifest-path src-tauri/Cargo.toml\nec=$?\nrm -rf \"$T\"\nexit $ec";
        assert!(cli(grok).is_empty(), "{grok} → {:?}", cli(grok));
        for c in [
            "D=\"$(mktemp -d /tmp/x.XXXX)\" && rm -rf \"${D}\"",
            "export T=\"$(mktemp -d -t peck)\"; cargo test; rm -rf \"$T\"",
            "T=$(mktemp -d); cargo test; rm -rf \"$T\"",
            "T=\"$(mktemp -d)\" && pnpm build && rm -rf \"$T\"",
        ] {
            assert!(cli(c).is_empty(), "{c} → {:?}", cli(c));
        }
    }

    #[test]
    fn earlier_rules_unchanged() {
        for c in ["T=$(mktemp -d); rm -rf \"$T\"/*", "T=$(mktemp -d); T=$HOME; rm -rf \"$T\"", "rm -rf \"$T\"", "rm -rf /Users/x/other", "echo a | xargs rm"] {
            assert!(cli(c).contains(&RiskKind::Delete), "{c} → {:?}", cli(c));
        }
        assert!(cli("rm -rf build").is_empty(), "{:?}", cli("rm -rf build"));
    }
}
