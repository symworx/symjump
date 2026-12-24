// Copyright (c) 2026 Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use symjump_config::Config;
use symjump_core::reserved_meta_letters;

#[cfg(test)]
mod tests;

const TEMPLATE: &str = include_str!("template.sh");

const READLINE_BINDS: &str = r#"if [ -n "${BASH_VERSION:-}" ] && case $- in *i*) true ;; *) false ;; esac; then
  bind '"\ep": "\C-ujmp\C-m"'
  bind '"\eP": "\C-usjmp_kids\C-m"'
  # M-x opens the palette when readline receives it. vterm keeps M-x
  # for Emacs, so the shared actions chord there is M-Enter.
  bind '"\ex": "\C-usjmp_actions\C-m"'
  # Terminals send Enter as CR or LF.
  bind '"\e\C-m": "\C-usjmp_actions\C-m"'
  bind '"\e\C-j": "\C-usjmp_actions\C-m"'
"#;

const ACTION_BUILTINS: &str = r#"  # Built-in rows use a free key. Align once so they share columns with the list.
  if ! printf '%s\n' "$rows" | awk '$1 == "t" { found = 1 } END { exit !found }'; then
    rows="${rows:+$rows$'\n'}t tmux session sjmp_tmux"
  fi
  if ! printf '%s\n' "$rows" | awk '$1 == "a" { found = 1 } END { exit !found }'; then
    rows="${rows:+$rows$'\n'}a agent agent sjmp_tmux_here"
  fi
  if ! printf '%s\n' "$rows" | awk '$1 == "w" { found = 1 } END { exit !found }'; then
    rows="${rows:+$rows$'\n'}w panes panes sjmp_panes"
  fi
"#;

pub fn bash_hook(cfg: &Config) -> String {
    let cmd = cfg.ai.command().unwrap_or_else(|_| "grok".into());
    let local = cfg.ai.local_command().unwrap_or_else(|_| "ollama".into());
    let name = cmd.split_whitespace().next().unwrap_or("grok");
    let local_name = local.split_whitespace().next().unwrap_or("ollama");
    let readline = if cfg.keys.bind {
        let mut binds = READLINE_BINDS.to_string();
        binds.push_str(&favorite_meta_binds(cfg));
        binds.push_str("fi\n");
        binds
    } else {
        String::new()
    };
    let builtins = if cfg.action_builtins {
        ACTION_BUILTINS
    } else {
        ""
    };
    TEMPLATE
        .replace("__SJMP_READLINE_BINDS__\n", &readline)
        .replace("__SJMP_ACTION_BUILTINS__\n", builtins)
        .replace("__SJMP_AI_LOCAL_NAME__", local_name)
        .replace("__SJMP_AI_LOCAL__", &bash_single(&local))
        .replace("__SJMP_AI_CMD__", &bash_single(&cmd))
        .replace("__SJMP_AI_NAME__", name)
}

fn bash_single(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn favorite_meta_binds(cfg: &Config) -> String {
    let mut seen = reserved_meta_letters(cfg);
    let mut out = String::new();
    for fav in &cfg.favorites {
        let Some(k) = fav.keys.as_deref() else {
            continue;
        };
        let mut chars = k.chars();
        let Some(c) = chars.next() else { continue };
        if chars.next().is_some() || !c.is_ascii_alphabetic() || !seen.insert(c) {
            continue;
        }
        // Macro (not bind -x): cd inside bind -x is reverted when the widget ends.
        // No space after \C-u: that space is typed onto the line before jmp.
        out.push_str(&format!("  bind '\"\\e{c}\": \"\\C-ujmp {k}\\C-m\"'\n"));
    }
    out
}
