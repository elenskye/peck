#[cfg(test)]
mod eval_check {
    use super::super::testing::TempProject;
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    fn never() -> watch::Receiver<bool> {
        let (tx, rx) = watch::channel(false);
        std::mem::forget(tx);
        rx
    }

    /// 在真沙箱里查几个 mach 服务找不找得到（`bootstrap_look_up`）。走 `bash_run` 的入口，不管沙箱规则怎么拼、函数参数怎么改。
    const PROBE: &str = r#"/usr/bin/python3 -c '
import ctypes, sys
lib = ctypes.CDLL("/usr/lib/libSystem.B.dylib")
bp = ctypes.c_uint.in_dll(lib, "bootstrap_port")
for name in sys.argv[1:]:
    port = ctypes.c_uint(0)
    kr = lib.bootstrap_look_up(bp, name.encode(), ctypes.byref(port))
    print("PROBE", name, "open" if kr == 0 else "denied")
' "#;

    /// 老的文件钥匙串（弹「Keychain Not Found」的那条路）、原来就挡的 xpc 那个（`com.apple.securityd` 本机上不存在，查不出挡没挡，不考）。
    const KEYCHAIN: [&str; 2] = ["com.apple.SecurityServer", "com.apple.securityd.xpc"];
    /// 解析域名、查用户、验证书：联网要用，不能一起挡掉。
    const NETWORK: [&str; 4] = ["com.apple.dnssd.service", "com.apple.system.opendirectoryd.libinfo", "com.apple.trustd", "com.apple.trustd.agent"];

    async fn probe(ctx: &ToolContext, sandbox: Sandbox, scope: Option<&[PathBuf]>) -> HashMap<String, bool> {
        let names: Vec<&str> = KEYCHAIN.iter().chain(NETWORK.iter()).copied().collect();
        let cmd = format!("{PROBE}{}", names.join(" "));
        let out = run(ctx, &json!({ "command": cmd }), sandbox, scope, never(), |_| {}).await.unwrap();
        let seen: HashMap<String, bool> = out
            .output
            .lines()
            .filter_map(|l| {
                let mut w = l.split_whitespace();
                (w.next() == Some("PROBE")).then(|| (w.next().unwrap_or("").to_string(), w.next() == Some("open")))
            })
            .collect();
        assert_eq!(seen.len(), names.len(), "探针没跑完：{}", out.output);
        seen
    }

    async fn all_profiles() -> Vec<(&'static str, HashMap<String, bool>)> {
        let p = TempProject::new();
        let ctx = p.ctx();
        std::fs::create_dir_all(p.dir.join("src")).unwrap();
        let scope = [p.dir.join("src")];
        vec![
            ("EDIT/AUTO", probe(&ctx, Sandbox::Project, None).await),
            ("划了范围的", probe(&ctx, Sandbox::Project, Some(&scope[..])).await),
            ("PLAN", probe(&ctx, Sandbox::ReadOnly, None).await),
        ]
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn the_old_file_keychain_service_is_out_of_reach() {
        for (name, seen) in all_profiles().await {
            assert!(!seen["com.apple.SecurityServer"], "{name}：沙箱里还找得到 com.apple.SecurityServer");
        }
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn keychain_services_denied_before_stay_denied_and_others_stay_open() {
        for (name, seen) in all_profiles().await {
            assert!(!seen["com.apple.securityd.xpc"], "{name}：com.apple.securityd.xpc 原来挡着，现在没挡");
            for s in NETWORK {
                assert!(seen[s], "{name}：{s} 不该挡");
            }
        }
    }
}
