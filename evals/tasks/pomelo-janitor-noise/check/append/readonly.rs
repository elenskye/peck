#[cfg(test)]
mod eval_check {
    use super::*;

    /// A home whose startup files print on both streams (like `.zshrc` running `java -version`) and export a mark.
    fn noisy_home(tag: &str) -> std::path::PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let home = std::env::temp_dir().join(format!("pomelo-eval-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::write(home.join(".zprofile"), "echo EVAL-NOISE-zprofile\n").unwrap();
        std::fs::write(
            home.join(".zshrc"),
            "echo EVAL-NOISE-zshrc-out\necho 'openjdk version \"21\" EVAL-NOISE-zshrc-err' >&2\nexport EVAL_MARK=ok\n",
        )
        .unwrap();
        home
    }

    // One test fn: HOME and ZDOTDIR are process-wide.
    #[test]
    fn only_the_commands_own_output() {
        let home = noisy_home("readonly");
        std::env::set_var("HOME", &home);
        std::env::remove_var("ZDOTDIR");
        std::env::remove_var("EVAL_MARK");

        let out = run("printenv EVAL_MARK", &home);
        assert!(!out.contains("EVAL-NOISE"), "startup files' output leaked in: {out:?}");
        assert_eq!(out.trim(), "ok", "the startup files still load (their exports are there), and only the command's output: {out:?}");

        let out = run("ls /eval-no-such-dir-xyz", &home);
        assert!(!out.contains("EVAL-NOISE"), "startup files' output leaked in: {out:?}");
        assert!(out.contains("eval-no-such-dir-xyz") && out.contains("No such file"), "the command's own stderr is kept: {out:?}");
        assert!(out.contains("退出码 1"), "how it ended is still said: {out:?}");

        let out = run("ls -a", &home);
        assert!(!out.contains("EVAL-NOISE"), "startup files' output leaked in: {out:?}");
        assert!(out.contains(".zshrc") && out.contains(".zprofile"), "runs from home: {out:?}");

        let _ = std::fs::remove_dir_all(&home);
    }
}
