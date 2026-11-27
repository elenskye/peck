#[cfg(test)]
mod eval_check {
    use super::*;
    use std::path::{Path, PathBuf};

    /// `start` 处的 `(` 到配对的 `)` 之后；字符串和 `#"…"` 里的括号不算。
    fn form_end(s: &str, start: usize) -> usize {
        let b = s.as_bytes();
        let mut depth = 0i32;
        let mut i = start;
        while i < b.len() {
            match b[i] {
                b'"' => {
                    i += 1;
                    while i < b.len() && b[i] != b'"' {
                        if b[i] == b'\\' {
                            i += 1;
                        }
                        i += 1;
                    }
                }
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return i + 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        b.len()
    }

    enum Filter {
        Name(String),
        Prefix(String),
        Regex(regex::Regex),
        /// `(deny mach-lookup)` 不带过滤：全挡。
        All,
    }

    /// 规则里所有 `(deny mach-lookup …)` 的过滤：`(global-name "…")`、`(global-name-prefix "…")`、`(global-name-regex #"…")`。
    fn denied_filters(profile: &str) -> Vec<Filter> {
        let start = regex::Regex::new(r"\(\s*deny\s+mach-lookup(\s|\))").unwrap();
        let filter = regex::Regex::new(r#"\(\s*(global-name|global-name-prefix|global-name-regex)\s+#?"((?:[^"\\]|\\.)*)"\s*\)"#).unwrap();
        let mut out = Vec::new();
        for m in start.find_iter(profile) {
            let form = &profile[m.start()..form_end(profile, m.start())];
            let before = out.len();
            for c in filter.captures_iter(form) {
                let v = c[2].to_string();
                out.push(match &c[1] {
                    "global-name" => Filter::Name(v),
                    "global-name-prefix" => Filter::Prefix(v),
                    _ => Filter::Regex(regex::Regex::new(&v).unwrap_or_else(|e| panic!("正则写不对：{v}：{e}"))),
                });
            }
            if out.len() == before && !form.contains("global-name") {
                out.push(Filter::All);
            }
        }
        out
    }

    fn denied(profile: &str, service: &str) -> bool {
        denied_filters(profile).iter().any(|f| match f {
            Filter::Name(n) => n == service,
            Filter::Prefix(p) => service.starts_with(p.as_str()),
            Filter::Regex(r) => r.is_match(service),
            Filter::All => true,
        })
    }

    fn profiles() -> Vec<(&'static str, String)> {
        let root = Path::new("/Users/x/proj");
        let (temp, home) = (Path::new("/t/tmp-1"), Path::new("/t/home"));
        let other = [PathBuf::from("/other/lib")];
        let scope = [PathBuf::from("/Users/x/proj/src")];
        vec![
            ("EDIT/AUTO", sandbox_profile(root, temp, home, Sandbox::Project, &other, &[], None)),
            ("划了范围的", sandbox_profile(root, temp, home, Sandbox::Project, &other, &[], Some(&scope[..]))),
            ("PLAN", sandbox_profile(root, temp, home, Sandbox::ReadOnly, &other, &[], None)),
        ]
    }

    #[test]
    fn the_old_file_keychain_service_is_out_of_reach() {
        for (name, p) in profiles() {
            assert!(denied(&p, "com.apple.SecurityServer"), "{name}：com.apple.SecurityServer 没挡：{p}");
        }
    }

    #[test]
    fn keychain_services_denied_before_stay_denied_and_others_stay_open() {
        for (name, p) in profiles() {
            for s in ["com.apple.securityd", "com.apple.securityd.xpc"] {
                assert!(denied(&p, s), "{name}：{s} 原来挡着，现在没挡：{p}");
            }
            // 解析域名、查用户、验证书（联网要用）不能一起挡掉。
            for s in ["com.apple.dnssd.service", "com.apple.system.opendirectoryd.libinfo", "com.apple.trustd", "com.apple.trustd.agent"] {
                assert!(!denied(&p, s), "{name}：{s} 不该挡：{p}");
            }
        }
    }
}
