// Copyright (c) 2026 Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

mod apply;
mod emit;
mod lex;

use crate::error::ConfigError;
use crate::model::{AgentAction, Config, Favorite, PaneLayout, ToolboxAction};
use lex::Section;

impl Config {
    pub fn parse_str(s: &str) -> Result<Self, ConfigError> {
        parse_config(s)
    }

    pub fn to_toml(&self) -> Result<String, ConfigError> {
        Ok(emit::emit_config(self))
    }
}

fn parse_config(s: &str) -> Result<Config, ConfigError> {
    let mut cfg = Config::default();
    let mut section = Section::Root;
    for (i, raw) in s.lines().enumerate() {
        let line_no = i + 1;
        let line = lex::strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            section = lex::parse_header(line, line_no)?;
            match section {
                Section::Favorite => cfg.favorites.push(Favorite {
                    label: String::new(),
                    path: String::new(),
                    keys: None,
                }),
                Section::Toolbox => cfg.actions.toolbox.push(ToolboxAction {
                    label: String::new(),
                    name: String::new(),
                    keys: None,
                }),
                Section::Agent => cfg.actions.agent.push(AgentAction {
                    label: String::new(),
                    cmd: String::new(),
                    keys: None,
                }),
                Section::Panes => cfg.panes.push(PaneLayout {
                    label: String::new(),
                    cols: 0,
                    rows: 0,
                    keys: None,
                }),
                Section::DashPane => cfg.dashboard.begin_pane(),
                _ => {}
            }
            continue;
        }
        let (key, val) = lex::parse_kv(line, line_no)?;
        apply::apply_kv(&mut cfg, section, &key, val, line_no)?;
    }
    cfg.dashboard.normalize().map_err(ConfigError::Parse)?;
    apply::check_panes(&cfg)?;
    cfg.ai.command()?;
    cfg.ai.local_command()?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::Config;

    const SAMPLE: &str = r#"
root = "~/src"

[keys]
leader = "M-p"
kids = "M-P"
actions = "M-x"

[frequent]
source = "zoxide"
max = 20

[[favorites]]
label = "src"
path = "~/src"
keys = "r"

[[favorites]]
label = "symworx"
path = "~/src/symworx"
keys = "s"

[[actions.toolbox]]
label = "python"
name = "dev-python"
keys = "p"

[[actions.agent]]
label = "grok-build"
keys = "g"
cmd = "grok"
"#;

    #[test]
    fn parse_design_sample() {
        let c = Config::parse_str(SAMPLE).unwrap();
        assert_eq!(c.root.as_deref(), Some("~/src"));
        assert_eq!(c.keys.leader, "M-p");
        assert_eq!(c.favorites.len(), 2);
        assert_eq!(c.actions.agent[0].cmd, "grok");
    }

    #[test]
    fn empty_toml_gets_defaults() {
        let c = Config::parse_str("").unwrap();
        assert_eq!(c.keys.leader, "M-p");
        assert!(c.keys.bind);
        assert!(c.action_builtins);
        assert_eq!(c.ai.command().unwrap(), "grok");
        assert_eq!(c.dashboard.layout(), "vertical\n66 0\n34 1 50 50\n");
        assert!(c.favorites.is_empty());
    }

    #[test]
    fn ai_default_picks_the_pane_command() {
        let c = Config::parse_str("[ai]\ndefault = \"Claude\"\n").unwrap();
        assert_eq!(c.ai.default, "claude");
        assert_eq!(c.ai.command().unwrap(), "claude");
        let local = Config::parse_str("[ai]\ndefault = \"local\"\nlocal = \"ollama run llama3\"\n")
            .unwrap();
        assert_eq!(local.ai.command().unwrap(), "ollama run llama3");
        assert!(Config::parse_str("[ai]\ndefault = \"gpt\"\n").is_err());
    }

    #[test]
    fn dashboard_layout_round_trip() {
        let raw = "\
[dashboard]
direction = \"horizontal\"

[[dashboard.pane]]
size = 60
sub = \"50/50\"

[[dashboard.pane]]
size = 40
";
        let c = Config::parse_str(raw).unwrap();
        assert_eq!(
            c.dashboard.summary(),
            "horizontal 60/40\n  top 50/50\n  bottom\n"
        );
        let again = Config::parse_str(&c.to_toml().unwrap()).unwrap();
        assert_eq!(again.dashboard, c.dashboard);
        assert!(c.to_toml().unwrap().contains("direction = \"horizontal\""));
        assert!(!c.to_toml().unwrap().contains("right ="));

        let legacy = Config::parse_str("[dashboard]\nright = \"34%\"\nbottom = \"50%\"\n").unwrap();
        assert_eq!(legacy.dashboard, Config::default().dashboard);
        let right_only = Config::parse_str("[dashboard]\nright = \"40%\"\n").unwrap();
        assert_eq!(right_only.dashboard.panes[0].size, 60);
        assert_eq!(right_only.dashboard.panes[1].subs, vec![50, 50]);
        let bare = Config::parse_str("[dashboard]\nright = \"30\"\nbottom = \"50\"\n").unwrap();
        assert_eq!(bare.dashboard.panes[0].size, 70);
        assert_eq!(bare.dashboard.panes[1].size, 30);
        assert_eq!(bare.dashboard.panes[1].subs, vec![50, 50]);
        let bare_int = Config::parse_str("[dashboard]\nright = 34\n").unwrap();
        assert_eq!(bare_int.dashboard, Config::default().dashboard);
        assert!(Config::parse_str("[dashboard]\nright = \"100%\"\n").is_err());
        assert!(Config::parse_str("[dashboard]\nright = \"120\"\n").is_err());
        assert!(Config::parse_str("[dashboard]\nwide = \"10%\"\n").is_err());
        assert!(
            Config::parse_str("[dashboard]\nright = \"34%\"\n\n[[dashboard.pane]]\nsize = 100\n")
                .is_err()
        );
        assert!(
            Config::parse_str("[[dashboard.pane]]\nsize = 60\n\n[[dashboard.pane]]\nsize = 50\n")
                .is_err()
        );
    }

    #[test]
    fn opt_out_binds_and_action_builtins() {
        let off = "\
action_builtins = false

[keys]
bind = false
";
        let c = Config::parse_str(off).unwrap();
        assert!(!c.action_builtins);
        assert!(!c.keys.bind);
        assert_eq!(c.keys.leader, "M-p");
        let again = Config::parse_str(&c.to_toml().unwrap()).unwrap();
        assert_eq!(again, c);

        let on = Config::parse_str("action_builtins = true\n\n[keys]\nbind = true\n").unwrap();
        assert!(on.action_builtins);
        assert!(on.keys.bind);

        let bad = |src: &str| Config::parse_str(src).unwrap_err().to_string();
        assert!(bad("action_builtins = \"false\"\n").contains("action_builtins"));
        assert!(bad("[keys]\nbind = \"false\"\n").contains("bind"));
        assert!(bad("[keys]\nbind = 0\n").contains("bind"));
        assert!(bad("[keys]\nleader = false\n").contains("leader"));
        assert!(bad("[ai]\naction_builtins = false\n").contains("action_builtins"));
    }

    #[test]
    fn comments_and_unknown_header_fail() {
        assert_eq!(
            Config::parse_str("root = \"~/x\" # c\n")
                .unwrap()
                .root
                .as_deref(),
            Some("~/x")
        );
        assert!(Config::parse_str("[nope]\n").is_err());
        assert!(Config::parse_str("[[verbs.agent]]\n").is_err());
    }

    #[test]
    fn roundtrip_toml() {
        let c = Config::parse_str(SAMPLE).unwrap();
        assert_eq!(c, Config::parse_str(&c.to_toml().unwrap()).unwrap());
    }

    #[test]
    fn empty_panes_use_builtins() {
        let c = Config::parse_str("").unwrap();
        let layouts = c.pane_layouts();
        assert_eq!(layouts.len(), 3);
        assert_eq!(layouts[0].label, "2x2");
        assert_eq!((layouts[0].cols, layouts[0].rows), (2, 2));
        assert_eq!((layouts[1].cols, layouts[1].rows), (2, 3));
        assert_eq!((layouts[2].cols, layouts[2].rows), (3, 2));
    }

    #[test]
    fn panes_replace_builtins_and_roundtrip() {
        let panes = "\
[[panes]]
label = \"pair\"
cols = 2
rows = 2
keys = \"p\"

[[panes]]
label = \"2x3\"
cols = 2
rows = 3
";
        let windows = panes.replace("[[panes]]", "[[windows]]");
        let c = Config::parse_str(panes).unwrap();
        assert_eq!(c, Config::parse_str(&windows).unwrap());
        assert_eq!(c.panes.len(), 2);
        assert_eq!(c.pane_layouts()[0].label, "pair");
        assert_eq!(c.pane_layouts()[0].keys.as_deref(), Some("p"));
        let emitted = c.to_toml().unwrap();
        assert!(emitted.contains("[[panes]]"));
        assert!(!emitted.contains("[[windows]]"));
        assert_eq!(c, Config::parse_str(&emitted).unwrap());
        let bad = |src: &str| Config::parse_str(src).unwrap_err().to_string();
        assert!(bad("[[panes]]\nlabel = \"x\"\ncols = 1\nrows = 1\n").contains("at least 2 panes"));
        assert!(bad("[[windows]]\nlabel = \"x\"\ncols = 7\nrows = 2\n").contains("1 to 6"));
        assert!(
            bad(
                "[[panes]]\nlabel = \"a\"\ncols = 2\nrows = 2\nkeys = \"p\"\n\n[[windows]]\nlabel = \"b\"\ncols = 2\nrows = 3\nkeys = \"p\"\n"
            )
            .contains("pane layout key `p` is already used")
        );
    }
}
