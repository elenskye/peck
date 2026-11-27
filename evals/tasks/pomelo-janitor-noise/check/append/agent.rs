#[cfg(test)]
mod eval_check {
    use super::*;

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
    fn a_clicked_command_shows_only_its_own_output() {
        let home = noisy_home("agent");
        std::env::set_var("HOME", &home);
        std::env::remove_var("ZDOTDIR");
        std::env::remove_var("EVAL_MARK");

        let cmd = Cmd::default();
        let (state, code, _) = shell("printenv EVAL_MARK", &home, &cmd);
        let out = cmd.output.lock().unwrap().clone();
        assert!(!out.contains("EVAL-NOISE"), "startup files' output leaked in: {out:?}");
        assert_eq!(out.trim(), "ok", "the startup files still load, and only the command's output: {out:?}");
        assert_eq!((state, code), ("done", Some(0)));

        let cmd = Cmd::default();
        let (state, code, error) = shell("echo first; ls /eval-no-such-dir-xyz", &home, &cmd);
        let out = cmd.output.lock().unwrap().clone();
        assert!(!out.contains("EVAL-NOISE"), "startup files' output leaked in: {out:?}");
        assert!(out.contains("first"), "the command's stdout is kept: {out:?}");
        assert!(out.contains("eval-no-such-dir-xyz") && out.contains("No such file"), "the command's own stderr is kept: {out:?}");
        assert_eq!((state, code), ("failed", Some(1)));
        assert!(error.unwrap_or_default().contains('1'), "the exit code is still said");

        let _ = std::fs::remove_dir_all(&home);
    }
}
