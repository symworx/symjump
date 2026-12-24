// Copyright (c) 2026 Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use super::lex::{Section, Value};
use crate::error::ConfigError;
use crate::model::Config;

pub(super) fn apply_kv(
    cfg: &mut Config,
    section: Section,
    key: &str,
    val: Value,
    line_no: usize,
) -> Result<(), ConfigError> {
    let bad = || ConfigError::Parse(format!("line {line_no}: unexpected key `{key}`"));
    match section {
        Section::Root => match (key, val) {
            ("root", Value::Str(s)) => cfg.root = Some(s),
            ("action_builtins", Value::Bool(b)) => cfg.action_builtins = b,
            _ => return Err(bad()),
        },
        Section::Keys => match (key, val) {
            ("leader", Value::Str(s)) => cfg.keys.leader = s,
            ("kids", Value::Str(s)) => cfg.keys.kids = s,
            ("actions", Value::Str(s)) => cfg.keys.actions = s,
            ("bind", Value::Bool(b)) => cfg.keys.bind = b,
            _ => return Err(bad()),
        },
        Section::Frequent => match (key, val) {
            ("source", Value::Str(s)) => cfg.frequent.source = s,
            ("max", Value::Int(n)) => cfg.frequent.max = n,
            _ => return Err(bad()),
        },
        Section::Ai => {
            let s = match val {
                Value::Str(s) => s,
                Value::Int(_) | Value::Bool(_) => return Err(bad()),
            };
            match key {
                "default" => cfg.ai.default = s.trim().to_ascii_lowercase(),
                "local" => cfg.ai.local = s,
                _ => return Err(bad()),
            }
        }
        Section::Dashboard => {
            let fail = |msg: String| ConfigError::Parse(format!("line {line_no}: {msg}"));
            match (key, val) {
                ("direction", Value::Str(s)) => cfg.dashboard.set_direction(&s).map_err(fail)?,
                ("right", Value::Str(s)) => cfg.dashboard.set_legacy_right(&s).map_err(fail)?,
                ("bottom", Value::Str(s)) => cfg.dashboard.set_legacy_bottom(&s).map_err(fail)?,
                ("right", Value::Int(n)) => cfg
                    .dashboard
                    .set_legacy_right(&n.to_string())
                    .map_err(fail)?,
                ("bottom", Value::Int(n)) => cfg
                    .dashboard
                    .set_legacy_bottom(&n.to_string())
                    .map_err(fail)?,
                _ => return Err(bad()),
            }
        }
        Section::DashPane => {
            let fail = |msg: String| ConfigError::Parse(format!("line {line_no}: {msg}"));
            match (key, val) {
                ("size", Value::Int(n)) => {
                    cfg.dashboard.set_pane_size(&n.to_string()).map_err(fail)?
                }
                ("size", Value::Str(s)) => cfg.dashboard.set_pane_size(&s).map_err(fail)?,
                ("sub", Value::Str(s)) => cfg.dashboard.set_pane_sub(&s).map_err(fail)?,
                _ => return Err(bad()),
            }
        }
        Section::Favorite => {
            let f = cfg.favorites.last_mut().ok_or_else(bad)?;
            match (key, val) {
                ("label", Value::Str(s)) => f.label = s,
                ("path", Value::Str(s)) => f.path = s,
                ("keys", Value::Str(s)) => f.keys = Some(s),
                _ => return Err(bad()),
            }
        }
        Section::Toolbox => {
            let t = cfg.actions.toolbox.last_mut().ok_or_else(bad)?;
            match (key, val) {
                ("label", Value::Str(s)) => t.label = s,
                ("name", Value::Str(s)) => t.name = s,
                ("keys", Value::Str(s)) => t.keys = Some(s),
                _ => return Err(bad()),
            }
        }
        Section::Agent => {
            let a = cfg.actions.agent.last_mut().ok_or_else(bad)?;
            match (key, val) {
                ("label", Value::Str(s)) => a.label = s,
                ("cmd", Value::Str(s)) => a.cmd = s,
                ("keys", Value::Str(s)) => a.keys = Some(s),
                _ => return Err(bad()),
            }
        }
        Section::Panes => {
            let w = cfg.panes.last_mut().ok_or_else(bad)?;
            match (key, val) {
                ("label", Value::Str(s)) => w.label = s,
                ("cols", Value::Int(n)) => w.cols = n,
                ("rows", Value::Int(n)) => w.rows = n,
                ("keys", Value::Str(s)) => w.keys = Some(s),
                _ => return Err(bad()),
            }
        }
    }
    Ok(())
}

pub(super) fn check_panes(cfg: &Config) -> Result<(), ConfigError> {
    let mut seen = std::collections::BTreeSet::new();
    for w in &cfg.panes {
        w.check().map_err(ConfigError::Parse)?;
        if let Some(k) = &w.keys {
            if !seen.insert(k.clone()) {
                return Err(ConfigError::Parse(format!(
                    "pane layout key `{k}` is already used"
                )));
            }
        }
    }
    Ok(())
}
