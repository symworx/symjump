// Copyright (c) 2026 Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sjmp"))
}

fn write_cfg(dir: &std::path::Path) -> std::path::PathBuf {
    let path = dir.join("favorites.toml");
    let mut f = fs::File::create(&path).unwrap();
    writeln!(f, "[[favorites]]\nlabel = \"symworx\"\npath = \"~/src/symworx\"\nkeys = \"s\"\n\n[[actions.toolbox]]\nlabel = \"python\"\nname = \"dev-python\"\nkeys = \"p\"\n\n[[actions.agent]]\nlabel = \"codex\"\nkeys = \"c\"\ncmd = \"codex -C {{path}}\"").unwrap();
    path
}

fn scratch(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("sjmp-cli-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

/// Same preference as `sjmp toolbox enter`: toolbox, then distrobox.
fn enter_backend_on_path() -> Option<&'static str> {
    fn on_path(cmd: &str) -> bool {
        Command::new("which")
            .arg(cmd)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }
    if on_path("toolbox") {
        Some("toolbox")
    } else if on_path("distrobox") {
        Some("distrobox")
    } else {
        None
    }
}

#[test]
fn help_menus() {
    let tmp = scratch("help");
    let cfg = tmp.join("favorites.toml");
    let c = cfg.to_str().unwrap();
    let top = bin().args(["--config", c, "--help"]).output().unwrap();
    assert!(
        top.status.success(),
        "{}",
        String::from_utf8_lossy(&top.stderr)
    );
    let top_s = String::from_utf8_lossy(&top.stdout);
    assert!(top_s.contains("sjmp pin --help"));
    assert!(top_s.contains("sjmp action --help"));
    assert!(top_s.contains("sjmp config --help"));
    assert!(top_s.contains("sjmp help [pin|action|config|check]"));
    assert!(top_s.contains("sjmp check --help"));

    let pin = bin()
        .args(["--config", c, "pin", "--help"])
        .output()
        .unwrap();
    assert!(
        pin.status.success(),
        "{}",
        String::from_utf8_lossy(&pin.stderr)
    );
    let pin_s = String::from_utf8_lossy(&pin.stdout);
    assert!(pin_s.contains("sjmp pin --current --label src --keys r"));
    assert!(pin_s.contains("sjmp unpin w"));
    assert!(pin_s.contains("--keys refuses"));
    assert!(!cfg.exists(), "pin --help must not write the config");

    let pin_topic = bin().args(["--config", c, "help", "pin"]).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&pin_topic.stdout), pin_s);

    let action = bin()
        .args(["--config", c, "action", "--help"])
        .output()
        .unwrap();
    assert!(
        action.status.success(),
        "{}",
        String::from_utf8_lossy(&action.stderr)
    );
    let action_s = String::from_utf8_lossy(&action.stdout);
    assert!(action_s.contains("sjmp action add agent --cmd grok --keys g --label grok-build"));
    assert!(action_s.contains("sjmp action rm agent python"));
    assert!(action_s.contains("sjmp action list"));

    let action_bare = bin().args(["--config", c, "action"]).output().unwrap();
    assert!(action_bare.status.success());
    assert_eq!(String::from_utf8_lossy(&action_bare.stdout), action_s);
    let action_topic = bin()
        .args(["--config", c, "help", "action"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&action_topic.stdout), action_s);

    let add_help = bin()
        .args(["--config", c, "action", "add", "--help"])
        .output()
        .unwrap();
    assert!(add_help.status.success());
    assert_eq!(String::from_utf8_lossy(&add_help.stdout), action_s);

    let config_help = bin()
        .args(["--config", c, "config", "--help"])
        .output()
        .unwrap();
    assert!(config_help.status.success());
    let config_s = String::from_utf8_lossy(&config_help.stdout);
    assert!(config_s.contains("sjmp config --sizes 60/40 --secondary 50/50 --secondary none"));
    assert!(config_s.contains("sjmp pin and sjmp unpin"));
    let config_topic = bin()
        .args(["--config", c, "help", "config"])
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&config_topic.stdout), config_s);
    assert!(!cfg.exists(), "config --help must not write the config");

    let bad = bin()
        .args(["--config", c, "help", "jump"])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn jump_list_exec_toolbox() {
    let tmp = scratch("jump");
    let cfg = write_cfg(&tmp);
    let c = cfg.to_str().unwrap();
    let list = bin()
        .args(["--config", c, "list"])
        .env("HOME", "/home/user")
        .output()
        .unwrap();
    assert!(list.status.success());
    assert!(String::from_utf8_lossy(&list.stdout).contains("s  symworx  /home/user/src/symworx"));
    let jump = bin()
        .args(["--config", c, "jump", "s"])
        .env("HOME", "/home/user")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&jump.stdout).trim(),
        "/home/user/src/symworx"
    );
    let bad = bin()
        .args(["--config", c, "jump", "zzz"])
        .env("HOME", "/h")
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let ex = bin()
        .args(["--config", c, "exec", "s", "--cmd", "grok"])
        .env("HOME", "/home/user")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&ex.stdout).contains("cd /home/user/src/symworx && grok"));
    let tb = bin()
        .args(["--config", c, "toolbox", "enter", "p"])
        .output()
        .unwrap();
    match enter_backend_on_path() {
        Some(name) => {
            assert!(
                tb.status.success(),
                "{}",
                String::from_utf8_lossy(&tb.stderr)
            );
            assert_eq!(
                String::from_utf8_lossy(&tb.stdout).trim(),
                format!("{name} enter dev-python")
            );
        }
        None => {
            assert!(!tb.status.success());
            assert!(String::from_utf8_lossy(&tb.stderr).contains("neither toolbox nor distrobox"));
        }
    }
    let va = bin()
        .args(["--config", c, "action", "agent", "c", "s"])
        .env("HOME", "/home/user")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&va.stdout).contains("codex -C /home/user/src/symworx"));
    let add = bin()
        .args([
            "--config",
            c,
            "action",
            "add",
            "agent",
            "--cmd",
            "grok",
            "--keys",
            "g",
            "--label",
            "grok-build",
        ])
        .output()
        .unwrap();
    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );
    let listed = bin()
        .args(["--config", c, "action", "list"])
        .output()
        .unwrap();
    let listed_s = String::from_utf8_lossy(&listed.stdout);
    assert!(!listed_s.contains('\t'), "{listed_s}");
    assert!(listed_s.contains("c  codex       agent    codex -C {path}"));
    assert!(listed_s.contains("g  grok-build  agent    grok"));
    assert!(listed_s.contains("p  python      toolbox  dev-python"));
    let taken = bin()
        .args([
            "--config", c, "action", "add", "agent", "--cmd", "echo", "--keys", "c",
        ])
        .output()
        .unwrap();
    assert!(!taken.status.success());
    let tb_add = bin()
        .args([
            "--config", c, "action", "add", "toolbox", "--name", "dev-rust", "--keys", "r",
            "--label", "rust",
        ])
        .output()
        .unwrap();
    assert!(
        tb_add.status.success(),
        "{}",
        String::from_utf8_lossy(&tb_add.stderr)
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn action_rm() {
    let tmp = scratch("action-rm");
    let cfg = write_cfg(&tmp);
    let c = cfg.to_str().unwrap();
    let rm = bin()
        .args(["--config", c, "action", "rm", "c"])
        .output()
        .unwrap();
    assert!(
        rm.status.success(),
        "{}",
        String::from_utf8_lossy(&rm.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&rm.stdout).trim(), "agent\tcodex");
    let listed = bin()
        .args(["--config", c, "action", "list"])
        .output()
        .unwrap();
    let listed_s = String::from_utf8_lossy(&listed.stdout);
    assert!(!listed_s.contains("codex"));
    assert!(listed_s.contains("python"));
    let tb = bin()
        .args(["--config", c, "action", "rm", "python"])
        .output()
        .unwrap();
    assert!(
        tb.status.success(),
        "{}",
        String::from_utf8_lossy(&tb.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&tb.stdout).trim(),
        "toolbox\tpython"
    );
    let missing = bin()
        .args(["--config", c, "action", "rm", "nope"])
        .output()
        .unwrap();
    assert!(!missing.status.success());
    fs::write(
        &cfg,
        "[[actions.agent]]\nlabel = \"python\"\nkeys = \"a\"\ncmd = \"echo\"\n\n[[actions.toolbox]]\nlabel = \"python\"\nname = \"dev-python\"\nkeys = \"t\"\n",
    )
    .unwrap();
    let amb = bin()
        .args(["--config", c, "action", "rm", "python"])
        .output()
        .unwrap();
    assert!(!amb.status.success());
    assert!(String::from_utf8_lossy(&amb.stderr).contains("ambiguous"));
    let agent = bin()
        .args(["--config", c, "action", "rm", "agent", "python"])
        .output()
        .unwrap();
    assert!(
        agent.status.success(),
        "{}",
        String::from_utf8_lossy(&agent.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&agent.stdout).trim(),
        "agent\tpython"
    );
    let toolbox = bin()
        .args(["--config", c, "action", "remove", "toolbox", "t"])
        .output()
        .unwrap();
    assert!(
        toolbox.status.success(),
        "{}",
        String::from_utf8_lossy(&toolbox.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&toolbox.stdout).trim(),
        "toolbox\tpython"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn init_bash() {
    let tmp = scratch("init");
    let xdg = tmp.join("xdg");
    let out = bin()
        .args(["init", "bash"])
        .env("HOME", tmp.to_str().unwrap())
        .env("XDG_CONFIG_HOME", xdg.to_str().unwrap())
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(s.contains("INSIDE_EMACS"));
    assert!(s.contains(r#"bind '"\ep": "\C-ujmp\C-m"'"#));
    assert!(s.contains(r#"bind '"\eP": "\C-usjmp_kids\C-m"'"#));
    assert!(s.contains(r#"bind '"\ex": "\C-usjmp_actions\C-m"'"#));
    assert!(s.contains(r#"bind '"\e\C-m": "\C-usjmp_actions\C-m"'"#));
    assert!(s.contains(r#"bind '"\e\C-j": "\C-usjmp_actions\C-m"'"#));
    assert!(s.contains("action list"));
    assert!(!s.contains("verb list"));
    assert!(s.contains("pos(1)+accept"));
    let cfg = xdg.join("symjump").join("favorites.toml");
    assert!(cfg.is_file(), "init should create {}", cfg.display());
    let body = fs::read_to_string(&cfg).unwrap();
    assert!(body.contains("[keys]"));
    assert!(String::from_utf8_lossy(&out.stderr).contains("created"));
    fs::write(&cfg, "root = \"~/kept\"\n").unwrap();
    let again = bin()
        .args(["init", "bash"])
        .env("HOME", tmp.to_str().unwrap())
        .env("XDG_CONFIG_HOME", xdg.to_str().unwrap())
        .output()
        .unwrap();
    assert!(again.status.success());
    assert_eq!(fs::read_to_string(&cfg).unwrap(), "root = \"~/kept\"\n");
    assert!(!String::from_utf8_lossy(&again.stderr).contains("created"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn init_bash_binds_favorite_meta_keys() {
    let tmp = scratch("hotkeys");
    let cfg = tmp.join("favorites.toml");
    fs::write(
        &cfg,
        "[[favorites]]\nlabel = \"worx\"\npath = \"~/worx\"\nkeys = \"w\"\n\n[[favorites]]\nlabel = \"symworx\"\npath = \"~/src/symworx\"\nkeys = \"s\"\n\n[[favorites]]\nlabel = \"places\"\npath = \"~/p\"\nkeys = \"p\"\n",
    )
    .unwrap();
    let out = bin()
        .args(["--config", cfg.to_str().unwrap(), "init", "bash"])
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(s.contains(r#"bind '"\ew": "\C-ujmp w\C-m"'"#));
    assert!(s.contains(r#"bind '"\es": "\C-ujmp s\C-m"'"#));
    assert!(!s.contains(r#"jmp p"#));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn init_bash_opt_out_skips_binds_and_builtin_rows() {
    let tmp = scratch("opt-out");
    let cfg = tmp.join("favorites.toml");
    fs::write(
        &cfg,
        "\
action_builtins = false

[keys]
bind = false

[[favorites]]
label = \"worx\"
path = \"~/worx\"
keys = \"w\"

[[actions.agent]]
label = \"grok-build\"
keys = \"g\"
cmd = \"grok\"
",
    )
    .unwrap();
    let out = bin()
        .args(["--config", cfg.to_str().unwrap(), "init", "bash"])
        .output()
        .unwrap();
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!s.contains("bind '\""));
    assert!(!s.contains("t tmux session sjmp_tmux"));
    assert!(!s.contains("a agent agent sjmp_tmux_here"));
    assert!(!s.contains("w panes panes sjmp_panes"));
    assert!(s.contains("jmp()"));
    assert!(s.contains("sjmp_actions()"));
    assert!(s.contains("action list"));
    assert!(s.contains("enter: cd   a: grok   l: ollama"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn first_run_creates_default_config() {
    let tmp = scratch("first-run");
    let xdg = tmp.join("xdg");
    let cfg = xdg.join("symjump").join("favorites.toml");
    assert!(!cfg.exists());
    let tools = tmp.join("bin");
    exe(&tools, "fzf");
    let out = bin()
        .args(["list"])
        .env("HOME", tmp.to_str().unwrap())
        .env("XDG_CONFIG_HOME", xdg.to_str().unwrap())
        .env("PATH", tools.to_str().unwrap())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(cfg.is_file());
    let created = fs::read_to_string(&cfg).unwrap();
    assert!(created.contains("[keys]"));
    assert!(created.contains("[dashboard]"));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("created"));
    assert!(err.contains("fzf   found"));
    assert!(err.contains("tmux  missing"));
    assert!(err.contains("https://github.com/tmux/tmux/wiki/Installing"));
    assert!(!err.contains("https://github.com/junegunn/fzf#installation"));
    let loc = bin()
        .args(["init"])
        .env("HOME", tmp.to_str().unwrap())
        .env("XDG_CONFIG_HOME", xdg.to_str().unwrap())
        .output()
        .unwrap();
    assert!(loc.status.success());
    assert_eq!(
        String::from_utf8_lossy(&loc.stdout).trim(),
        cfg.to_str().unwrap()
    );
    assert!(!String::from_utf8_lossy(&loc.stderr).contains("created"));
    let _ = fs::remove_dir_all(&tmp);
}

fn exe(dir: &Path, name: &str) {
    fs::create_dir_all(dir).unwrap();
    let path = dir.join(name);
    fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
    let mut perms = fs::metadata(&path).unwrap().permissions();
    perms.set_mode(0o755);
    fs::set_permissions(&path, perms).unwrap();
}

#[test]
fn check_and_doctor_report_fzf_and_tmux() {
    let tmp = scratch("check");
    let cfg = tmp.join("favorites.toml");
    fs::write(&cfg, "root = \"~/src\"\n").unwrap();
    let c = cfg.to_str().unwrap();
    let tools = tmp.join("bin");
    exe(&tools, "fzf");
    exe(&tools, "tmux");
    let path = tools.to_str().unwrap();

    let check = bin()
        .args(["--config", c, "check"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        check.status.success(),
        "{}",
        String::from_utf8_lossy(&check.stderr)
    );
    let check_s = String::from_utf8_lossy(&check.stdout);
    assert_eq!(
        check_s,
        "\
fzf   found
tmux  found
"
    );

    let doctor = bin()
        .args(["--config", c, "doctor"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(
        doctor.status.success(),
        "{}",
        String::from_utf8_lossy(&doctor.stderr)
    );
    let doctor_s = String::from_utf8_lossy(&doctor.stdout);
    assert!(doctor_s.contains("fzf   found"));
    assert!(doctor_s.contains("https://github.com/junegunn/fzf#installation"));
    assert!(doctor_s.contains("tmux  found"));
    assert!(doctor_s.contains("https://github.com/tmux/tmux/wiki/Installing"));

    let help = bin()
        .args(["--config", c, "check", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("sjmp doctor"));

    fs::remove_file(tools.join("tmux")).unwrap();
    let missing = bin()
        .args(["--config", c, "check"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(1));
    let missing_s = String::from_utf8_lossy(&missing.stdout);
    assert!(missing_s.contains("fzf   found"));
    assert!(missing_s.contains("tmux  missing"));
    assert!(missing_s.contains("https://github.com/tmux/tmux/wiki/Installing"));
    assert!(!missing_s.contains("https://github.com/junegunn/fzf#installation"));
    assert!(String::from_utf8_lossy(&missing.stderr).is_empty());
    let _ = fs::remove_dir_all(&tmp);
}

fn output_with_stdin(args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = bin()
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn dashboard_config_split() {
    let tmp = scratch("dash");
    let cfg = write_cfg(&tmp);
    let c = cfg.to_str().unwrap();
    let before = fs::read_to_string(&cfg).unwrap();
    let show = bin()
        .args(["--config", c, "config", "show"])
        .output()
        .unwrap();
    assert!(
        show.status.success(),
        "{}",
        String::from_utf8_lossy(&show.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "vertical 66/34\n  left\n  right 50/50\n"
    );
    assert_eq!(fs::read_to_string(&cfg).unwrap(), before);

    let set = bin()
        .args([
            "--config",
            c,
            "config",
            "--sizes",
            "60/40",
            "--secondary",
            "50/50",
            "--secondary",
            "none",
        ])
        .output()
        .unwrap();
    assert!(
        set.status.success(),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&set.stdout),
        "vertical 60/40\n  left 50/50\n  right\n"
    );
    let body = fs::read_to_string(&cfg).unwrap();
    assert!(body.contains("size = 60"));
    assert!(body.contains("sub = \"50/50\""));
    assert!(body.contains("size = 40"));
    assert!(body.contains("symworx"));
    assert!(body.contains("dev-python"));
    let lay = bin()
        .args(["--config", c, "config", "layout"])
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&lay.stdout),
        "vertical\n60 1 50 50\n40 0\n"
    );

    let bad = bin()
        .args([
            "--config",
            c,
            "config",
            "--sizes",
            "60/50",
            "--secondary",
            "none",
            "--secondary",
            "none",
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("sum to 100"));
    assert_eq!(fs::read_to_string(&cfg).unwrap(), body);

    let inject = bin()
        .args([
            "--config",
            c,
            "config",
            "--sizes",
            "60/40;touch",
            "--secondary",
            "none",
            "--secondary",
            "none",
        ])
        .output()
        .unwrap();
    assert!(!inject.status.success());
    assert_eq!(fs::read_to_string(&cfg).unwrap(), body);

    let short = bin()
        .args([
            "--config",
            c,
            "config",
            "--sizes",
            "60/40",
            "--secondary",
            "none",
        ])
        .output()
        .unwrap();
    assert!(!short.status.success());
    assert!(String::from_utf8_lossy(&short.stderr).contains("one --secondary"));
    assert_eq!(fs::read_to_string(&cfg).unwrap(), body);

    let walk = output_with_stdin(&["--config", c, "config"], b"horizontal\n1\n0\n0\n70/30\n");
    assert!(
        walk.status.success(),
        "{}",
        String::from_utf8_lossy(&walk.stderr)
    );
    assert!(String::from_utf8_lossy(&walk.stderr).contains("Top-bottom percents [60/40]"));
    assert!(String::from_utf8_lossy(&walk.stderr).contains("left/right splits on top [1]"));
    assert_eq!(
        String::from_utf8_lossy(&walk.stdout),
        "horizontal 70/30\n  top\n  bottom\n"
    );
    assert!(fs::read_to_string(&cfg).unwrap().contains("symworx"));

    let kept = fs::read_to_string(&cfg).unwrap();
    let cancel = output_with_stdin(&["--config", c, "config"], b"");
    assert!(!cancel.status.success());
    assert!(String::from_utf8_lossy(&cancel.stderr).contains("cancelled"));
    assert_eq!(fs::read_to_string(&cfg).unwrap(), kept);

    let jump = bin()
        .args(["--config", c, "jump", "s"])
        .env("HOME", "/home/user")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&jump.stdout).trim(),
        "/home/user/src/symworx"
    );
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pin_then_jump() {
    let tmp = scratch("pin");
    let cfg = tmp.join("favorites.toml");
    let dest = tmp.join("lab");
    fs::create_dir(&dest).unwrap();
    let pin = bin()
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pin",
            dest.to_str().unwrap(),
            "--label",
            "lab",
            "--keys",
            "l",
        ])
        .output()
        .unwrap();
    assert!(
        pin.status.success(),
        "{}",
        String::from_utf8_lossy(&pin.stderr)
    );
    let out = bin()
        .args(["--config", cfg.to_str().unwrap(), "jump", "l"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&out.stdout).contains(dest.to_string_lossy().as_ref()));
    let un = bin()
        .args(["--config", cfg.to_str().unwrap(), "unpin", "l"])
        .output()
        .unwrap();
    assert!(
        un.status.success(),
        "{}",
        String::from_utf8_lossy(&un.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&un.stdout).trim(), "lab");
    let gone = bin()
        .args(["--config", cfg.to_str().unwrap(), "jump", "l"])
        .output()
        .unwrap();
    assert!(!gone.status.success());
    let missing = bin()
        .args(["--config", cfg.to_str().unwrap(), "unpin", "nope"])
        .output()
        .unwrap();
    assert!(!missing.status.success());
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn panes_list_presets_and_keep_windows_alias() {
    let tmp = scratch("panes");
    let cfg = tmp.join("favorites.toml");
    let c = cfg.to_str().unwrap();
    let builtins = "-\t2\t2\t2x2\n-\t2\t3\t2x3\n-\t3\t2\t3x2\n";
    for cmd in ["panes", "windows"] {
        let out = bin().args(["--config", c, cmd]).output().unwrap();
        assert!(
            out.status.success(),
            "{cmd}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&out.stdout), builtins);
    }
    fs::write(
        &cfg,
        "[[windows]]\nlabel = \"pair\"\ncols = 2\nrows = 2\nkeys = \"q\"\n",
    )
    .unwrap();
    let custom = "q\t2\t2\tpair\n";
    for cmd in ["panes", "windows"] {
        let out = bin().args(["--config", c, cmd]).output().unwrap();
        assert!(out.status.success(), "{cmd}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), custom);
    }
    fs::write(&cfg, "[[panes]]\nlabel = \"stack\"\ncols = 1\nrows = 3\n").unwrap();
    let out = bin().args(["--config", c, "windows"]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "-\t1\t3\tstack\n");
    let extra = bin()
        .args(["--config", c, "panes", "nope"])
        .output()
        .unwrap();
    assert!(!extra.status.success());
    assert!(String::from_utf8_lossy(&extra.stderr).contains("sjmp panes takes no arguments"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pin_rejects_reserved_key() {
    let tmp = scratch("pin-reserved");
    let cfg = tmp.join("favorites.toml");
    let dest = tmp.join("lab");
    fs::create_dir(&dest).unwrap();
    let x = bin()
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pin",
            dest.to_str().unwrap(),
            "--label",
            "sym",
            "--keys",
            "x",
        ])
        .output()
        .unwrap();
    assert!(!x.status.success());
    assert!(String::from_utf8_lossy(&x.stderr).contains("reserved"));
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn pin_current() {
    let tmp = scratch("pin-current");
    let cfg = tmp.join("favorites.toml");
    let here = tmp.join("here");
    fs::create_dir(&here).unwrap();
    let pin = bin()
        .current_dir(&here)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pin",
            "--current",
            "--label",
            "here",
            "--keys",
            "h",
        ])
        .output()
        .unwrap();
    assert!(
        pin.status.success(),
        "{}",
        String::from_utf8_lossy(&pin.stderr)
    );
    assert!(String::from_utf8_lossy(&pin.stdout).contains(here.to_string_lossy().as_ref()));
    let jump = bin()
        .args(["--config", cfg.to_str().unwrap(), "jump", "h"])
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&jump.stdout).contains(here.to_string_lossy().as_ref()));
    let bad = bin()
        .current_dir(&here)
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "pin",
            "--current",
            here.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    let _ = fs::remove_dir_all(&tmp);
}
