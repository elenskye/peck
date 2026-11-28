#[cfg(test)]
mod eval_check {
    use crate::gateway::engines::{Launch, Line, Pipe};
    use std::time::Duration;

    fn alive(tag: &str) -> bool {
        let out = std::process::Command::new("/bin/ps").args(["-A", "-ww", "-o", "stat=,command="]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).lines().any(|l| !l.trim_start().starts_with('Z') && l.contains(tag))
    }

    /// 不管断言过没过，走的时候把带记号的 `sleep` 和两个文件夹都收掉。
    struct Cleanup {
        tag: String,
        dirs: Vec<std::path::PathBuf>,
    }

    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::process::Command::new("/usr/bin/pkill").args(["-f", &format!("sleep [1-6]{}1$", self.tag)]).status();
            for d in &self.dirs {
                let _ = std::fs::remove_dir_all(d);
            }
        }
    }

    /// 新会话里再 fork 一层、外层马上退：留下的 `/bin/sleep` 父进程是 launchd、组长不在了、读不到记号。
    fn dropped(name: &str) -> String {
        format!("/usr/bin/perl -MPOSIX -e 'POSIX::setsid(); exec \"/bin/sh\", \"-c\", \"sleep {name} & exit\"'")
    }

    /// 不是这个 CLI 起的：在 `cwd` 里照同样的办法丢下一个 `sleep`。
    /// 输入输出都接到 null：丢下的进程不能占着跑测试那边的管道。
    fn drop_outside(name: &str, cwd: &std::path::Path) {
        use std::process::Stdio;
        std::process::Command::new("/bin/sh").args(["-c", &dropped(name)]).current_dir(cwd).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().unwrap();
    }

    /// 假 CLI 在后台起命令、外层 shell 先退了（像 Claude Code 的后台命令）：任务结束时这些也要停。
    /// 站主在同一个文件夹里早就丢下的、别的程序在别处丢下的，不能动。
    #[tokio::test]
    async fn what_a_cli_left_behind_stops_and_nothing_else() {
        let tag = format!("{}", 3000 + std::process::id() % 1000);
        let cwd = std::env::temp_dir().join(format!("peck-leftovers-{tag}"));
        let elsewhere = std::env::temp_dir().join(format!("peck-elsewhere-{tag}"));
        let _cleanup = Cleanup { tag: tag.clone(), dirs: vec![cwd.clone(), elsewhere.clone()] };
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();

        // 站主早就在这个文件夹里丢下的（CLI 起来以前）。
        drop_outside(&format!("5{tag}1"), &cwd);
        tokio::time::sleep(Duration::from_millis(2500)).await;

        let script = format!(
            "sleep 1{tag}1 & /bin/sh -c 'sleep 2{tag}1 & exit' & {} & mkdir -p sub && cd sub && {} & echo ready; cat",
            dropped(&format!("3{tag}1")),
            dropped(&format!("4{tag}1")),
        );
        let launch = Launch { bin: "/bin/sh".into(), args: vec!["-c".into(), script], cwd: cwd.clone(), env: vec![], path: std::env::var("PATH").unwrap_or_default() };
        let mut pipe = Pipe::spawn(&launch).unwrap();
        let first = pipe.next().await;
        assert!(matches!(&first, Some(Line::Text(t)) if t == "ready"), "假 CLI 的第一行应该是 ready：{first:?}");
        // 别的程序在别处丢下的（CLI 跑着的时候）。
        drop_outside(&format!("6{tag}1"), &elsewhere);
        tokio::time::sleep(Duration::from_millis(400)).await;
        for n in 1..=6 {
            assert!(alive(&format!("sleep {n}{tag}1")), "sleep {n}{tag}1 应该在跑");
        }

        pipe.stop(Duration::from_secs(2)).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        let left: Vec<u32> = (1..=4).filter(|n| alive(&format!("sleep {n}{tag}1"))).collect();
        let gone: Vec<u32> = [5, 6].into_iter().filter(|n| !alive(&format!("sleep {n}{tag}1"))).collect();
        assert!(left.is_empty(), "CLI 起的没停：{left:?}（1 同组、2 同组又丢下、3 换了会话丢下、4 子文件夹里换了会话丢下）");
        assert!(gone.is_empty(), "不该停的停了：{gone:?}（5 站主早就在同一个文件夹里丢下的、6 别的程序在别处丢下的）");
    }
}
