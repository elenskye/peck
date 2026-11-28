#[cfg(test)]
mod eval_check {
    use super::*;
    use crate::db::tests::temp_dir;

    /// 假的 rclone：每次调用记下参数和 `RCLONE_PIKPAK_ENCODING`、`RCLONE_CONFIG_PIKPAK_ENCODING`，加密配置、about、lsjson 给个像样的回答，别的都成功。
    fn fake_rclone(dir: &Path) -> (PathBuf, PathBuf) {
        // 不放在 `<data>/rclone`：那是配置的文件夹。
        std::fs::create_dir_all(dir.join("fake-bin")).unwrap();
        let log = dir.join("fake-bin").join("calls.log");
        let bin = dir.join("fake-bin").join("rclone");
        let script = format!(
            r#"#!/bin/sh
{{ printf 'CALL\n'; printf 'ENV %s\n' "${{RCLONE_PIKPAK_ENCODING-<unset>}}"; printf 'ENVR %s\n' "${{RCLONE_CONFIG_PIKPAK_ENCODING-<unset>}}"; for a in "$@"; do printf 'ARG %s\n' "$a"; done; }} >> '{log}'
conf=""; prev=""
for a in "$@"; do [ "$prev" = "--config" ] && conf="$a"; prev="$a"; done
case " $* " in
  *" encryption set "*) printf '# Encrypted rclone configuration File\n\nRCLONE_ENCRYPT_V0:\nxx\n' > "$conf" ;;
  *" about "*) echo '{{"used":1,"total":2}}' ;;
  *" lsjson "*) echo '[]' ;;
esac
exit 0
"#,
            log = log.display()
        );
        std::fs::write(&bin, script).unwrap();
        std::fs::set_permissions(&bin, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
        (bin, log)
    }

    struct Call {
        /// `RCLONE_PIKPAK_ENCODING`（这个后端的默认）。
        env: Option<String>,
        /// `RCLONE_CONFIG_PIKPAK_ENCODING`（叫 pikpak 的这个 remote）。
        env_remote: Option<String>,
        args: Vec<String>,
    }

    fn calls(log: &Path) -> Vec<Call> {
        let mut out: Vec<Call> = Vec::new();
        for line in std::fs::read_to_string(log).unwrap_or_default().lines() {
            if line == "CALL" {
                out.push(Call { env: None, env_remote: None, args: vec![] });
            } else if let (Some(v), Some(c)) = (line.strip_prefix("ENV "), out.last_mut()) {
                c.env = (v != "<unset>").then(|| v.to_string());
            } else if let (Some(v), Some(c)) = (line.strip_prefix("ENVR "), out.last_mut()) {
                c.env_remote = (v != "<unset>").then(|| v.to_string());
            } else if let (Some(a), Some(c)) = (line.strip_prefix("ARG "), out.last_mut()) {
                c.args.push(a.to_string());
            }
        }
        out
    }

    /// `--pikpak-encoding V` / `--pikpak-encoding=V`，连接串 `pikpak,encoding=V:` 里的，`config create|update … encoding V` 里的。
    fn flag(args: &[String]) -> Option<String> {
        for (i, a) in args.iter().enumerate() {
            if a == "--pikpak-encoding" {
                return args.get(i + 1).cloned();
            }
            if let Some(v) = a.strip_prefix("--pikpak-encoding=") {
                return Some(v.to_string());
            }
            if let Some(rest) = a.strip_prefix(&format!("{REMOTE},")) {
                if let Some(at) = rest.find("encoding=") {
                    let v: String = rest[at + 9..].trim_start_matches(['\'', '"']).chars().take_while(|c| !matches!(c, '\'' | '"' | ',' | ':')).collect();
                    return Some(v);
                }
            }
        }
        None
    }

    fn in_config(cs: &[Call]) -> Option<String> {
        let mut found = None;
        for c in cs {
            let a = &c.args;
            let Some(at) = a.iter().position(|x| x == "config") else { continue };
            if !matches!(a.get(at + 1).map(String::as_str), Some("create" | "update")) || a.get(at + 2).map(String::as_str) != Some(REMOTE) {
                continue;
            }
            for (i, x) in a.iter().enumerate().skip(at + 3) {
                if x == "encoding" {
                    found = a.get(i + 1).cloned();
                } else if let Some(v) = x.strip_prefix("encoding=") {
                    found = Some(v.to_string());
                }
            }
        }
        found
    }

    /// 题面点名的 `: ? *`（和它们的全角）；`| < > " \` 题面没说，不考。
    const STAND_INS: [&str; 3] = ["Colon", "Question", "Asterisk"];

    #[test]
    fn pikpak_names_go_up_and_come_back_as_typed() {
        let dir = temp_dir("eval-pikpak-names");
        let j = Janitor::new(Mode::Real, Path::new("/Users/nobody"), &dir);
        let Ok(mut r) = Rclone::new(&j, Some("pw".into())) else {
            panic!("这台机器上没有 Homebrew 的 rclone");
        };
        let (bin, log) = fake_rclone(&dir);
        r.bin = bin;
        r.login("me@example.com", "secret").unwrap();
        let tops = vec!["Docs".to_string()];
        r.list("Backup", &tops).unwrap();
        let src = dir.join("drive");
        std::fs::create_dir_all(src.join("Docs")).unwrap();
        let _ = r.sync(&src, "Backup", &tops, 0, 100, "2026-11-27", &Progress::new());

        let cs = calls(&log);
        let config = in_config(&cs);
        let touching: Vec<&Call> = cs.iter().filter(|c| c.args.iter().any(|a| a.starts_with(&format!("{REMOTE}:")) || a.starts_with(&format!("{REMOTE},")))).collect();
        for verb in ["about", "lsjson", "sync"] {
            assert!(touching.iter().any(|c| c.args.iter().any(|a| a == verb)), "没看到对 PikPak 的 {verb}：{:?}", cs.iter().map(|c| c.args.join(" ")).collect::<Vec<_>>());
        }
        // 只查碰文件名的（列、传）：`about` 只读用量，编码带不带都一样。
        for c in touching.into_iter().filter(|c| !c.args.iter().any(|a| a == "about")) {
            // rclone 的先后：连接串和命令行参数 > remote 的环境变量 > 后端的环境变量 > 配置文件。
            let used = flag(&c.args).or_else(|| c.env_remote.clone()).or_else(|| c.env.clone()).or_else(|| config.clone());
            let line = c.args.join(" ");
            let used = used.unwrap_or_else(|| panic!("用的是 rclone 默认的 PikPak 名字编码（: ? * 换成全角）：{line}"));
            for s in STAND_INS {
                assert!(!used.split(',').any(|p| p.trim() == s), "PikPak 名字编码里还有 {s}（{used}）：{line}");
            }
        }
    }
}
