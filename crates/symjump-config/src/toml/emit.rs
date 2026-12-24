// Copyright (c) 2026 Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use crate::model::Config;

pub(super) fn emit_config(cfg: &Config) -> String {
    let mut out = String::new();
    if let Some(root) = &cfg.root {
        out.push_str(&format!("root = {}\n", emit_string(root)));
    }
    out.push_str(&format!(
        "action_builtins = {}\n\n",
        emit_bool(cfg.action_builtins)
    ));
    out.push_str("[keys]\n");
    out.push_str(&format!("leader = {}\n", emit_string(&cfg.keys.leader)));
    out.push_str(&format!("kids = {}\n", emit_string(&cfg.keys.kids)));
    out.push_str(&format!("actions = {}\n", emit_string(&cfg.keys.actions)));
    out.push_str(&format!("bind = {}\n\n", emit_bool(cfg.keys.bind)));
    out.push_str("[frequent]\n");
    out.push_str(&format!("source = {}\n", emit_string(&cfg.frequent.source)));
    out.push_str(&format!("max = {}\n\n", cfg.frequent.max));
    out.push_str("[ai]\n");
    out.push_str(&format!("default = {}\n", emit_string(&cfg.ai.default)));
    out.push_str(&format!("local = {}\n\n", emit_string(&cfg.ai.local)));
    out.push_str("[dashboard]\n");
    out.push_str(&format!(
        "direction = {}\n\n",
        emit_string(cfg.dashboard.direction.as_str())
    ));
    for pane in &cfg.dashboard.panes {
        out.push_str("[[dashboard.pane]]\n");
        out.push_str(&format!("size = {}\n", pane.size));
        if !pane.subs.is_empty() {
            let sub = pane
                .subs
                .iter()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join("/");
            out.push_str(&format!("sub = {}\n", emit_string(&sub)));
        }
        out.push('\n');
    }
    for f in &cfg.favorites {
        out.push_str("[[favorites]]\n");
        out.push_str(&format!("label = {}\n", emit_string(&f.label)));
        out.push_str(&format!("path = {}\n", emit_string(&f.path)));
        if let Some(k) = &f.keys {
            out.push_str(&format!("keys = {}\n", emit_string(k)));
        }
        out.push('\n');
    }
    for t in &cfg.actions.toolbox {
        out.push_str("[[actions.toolbox]]\n");
        out.push_str(&format!("label = {}\n", emit_string(&t.label)));
        out.push_str(&format!("name = {}\n", emit_string(&t.name)));
        if let Some(k) = &t.keys {
            out.push_str(&format!("keys = {}\n", emit_string(k)));
        }
        out.push('\n');
    }
    for a in &cfg.actions.agent {
        out.push_str("[[actions.agent]]\n");
        out.push_str(&format!("label = {}\n", emit_string(&a.label)));
        out.push_str(&format!("cmd = {}\n", emit_string(&a.cmd)));
        if let Some(k) = &a.keys {
            out.push_str(&format!("keys = {}\n", emit_string(k)));
        }
        out.push('\n');
    }
    for w in &cfg.panes {
        out.push_str("[[panes]]\n");
        out.push_str(&format!("label = {}\n", emit_string(&w.label)));
        out.push_str(&format!("cols = {}\n", w.cols));
        out.push_str(&format!("rows = {}\n", w.rows));
        if let Some(k) = &w.keys {
            out.push_str(&format!("keys = {}\n", emit_string(k)));
        }
        out.push('\n');
    }
    out
}

fn emit_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

fn emit_bool(v: bool) -> &'static str {
    if v { "true" } else { "false" }
}
