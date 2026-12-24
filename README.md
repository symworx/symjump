# symjump
    
Pinned places and a few actions for a real terminal. Binary: `sjmp`.

Not an emulator, not a project.el replacement, not your git/docker aliases.
`eval "$(sjmp init bash)"` is the hook. It runs in a normal shell and in Emacs vterm (`INSIDE_EMACS=vterm`). Other Emacs shells skip it.

## Why

Tired of aliases? I was.  
Prefer keybindings? I do.  

My bash aliases were getting out of hand and while it worked for me, I started to see 
some drift and some outdated/unused aliases. I wanted a simpler solution so I took some 
learnings from [omarchy](https://omarchy.org) and created `symjump`. 

## Install

```bash
cargo install sjmp
sjmp                       # first run writes ~/.config/symjump/favorites.toml
eval "$(sjmp init bash)"   # defines jmp; binds M-p / M-P / M-x / M-Enter
sjmp pin --current --label src --keys r
sjmp action add agent --cmd grok --keys g --label grok-build
sjmp action add toolbox --name dev-python --keys p --label python
sjmp list
```

From a git checkout: `cargo install --path crates/sjmp`.

`cargo install` only puts `sjmp` on `PATH`. The binary creates the config file
on first run (default path only; `--config` is left alone) and will not
overwrite an existing file. That first run also reports whether `fzf` and `tmux`
are on `PATH`. `sjmp check` prints the report again. `sjmp doctor` adds the
install links. If `sjmp` is missing from `PATH`, the hook does nothing.

```bash
sjmp action rm grok-build
sjmp action rm agent python   # pass agent|toolbox when the query matches both
```

`sjmp --help`, `sjmp pin --help`, `sjmp action --help`, and `sjmp config --help` cover the rest.
A fuller sample is [examples/favorites.toml](examples/favorites.toml).

## Bindings

Meta, not Control. The same chords work in a bare terminal, in tmux, and in Emacs vterm. vterm keeps `M-x` for Emacs, so actions there are `M-Enter`. See [docs/DESIGN.md](docs/DESIGN.md).

| Chord | Action |
|---|---|
| `M-p` | favorites / places |
| `M-P` | kids of `$PWD` |
| `M-Enter` | action palette in a bare terminal, tmux, and vterm |
| `M-x` | same palette when readline receives it (vterm keeps this key) |
| `M-<key>` | jump the favorite with that `keys` letter |
| Enter | in the places or kids picker: `cd` |
| `a` | in those pickers, query empty: dashboard for `[ai] default` (grok, claude, or codex) |
| `l` | in those pickers, query empty: dashboard for `[ai] local` |
| letter | in the action palette, query empty: run the action with that key. `t` is a plain tmux session unless that key is already set. `a` opens the agent dashboard for `$PWD` unless that key is already set. `w` opens the panes list for `$PWD` unless that key is already set |
| Esc | on a later picker: back to the previous one. On the first picker: close |

`[keys] bind = false` installs no readline binds: no `M-p`, `M-P`, `M-x`, `M-Enter`, and no `M-<key>`. `jmp` and `sjmp` still work. `a` and `l` in the places and kids pickers stay.

`action_builtins = false` drops the built-in action rows `t`, `a`, and `w`. Actions you added stay.

The dashboard is a tmux window. `a` starts `[ai] default`. `l` starts `[ai] local` (default `ollama`). Bare `ollama` lists local models in the left pane and loads one only after you pick it. `ollama run <name>` starts that model. The default split is left | right `66/34`, and the right pane is `50/50` top / bottom. `sjmp config` walks a different layout: primary direction, how many splits, a secondary split on each pane, then percentages such as `60/40` or `50/50`. The first pane keeps the agent. The layout is read when the dashboard opens. Inside tmux it is a new window, unless this pane or another pane in the session is already that directory or that git work tree. Then sjmp stays on the current pane, or selects the existing one, and does not add a window or a pane. Outside tmux it is session `sjmp-<directory>`. If that session already has a pane there, a later open attaches to it. If tmux is not installed, sjmp says so and stops.

`M-x` or `M-Enter`, then a letter, runs the action with that key while the query is empty. The filter matches the key and the label. It does not match the kind word. `t` opens a plain tmux session for the current directory. No agent and no extra panes. That default row is kind `session`. Outside tmux this attaches to `sjmp-<directory>` or creates it. Inside tmux it adds a background window in the current session and leaves the current panes on screen. An action whose key is already `t` replaces that default. `sjmp_tmux '{path}'` still asks for a favorite, then opens that directory. `a` opens the agent dashboard for the current directory. The row label is `agent`. It always adds a tmux window, including when this pane is already that directory. An action whose key is already `a` replaces that default. `w` opens a pane grid for the current directory. The row label is `panes`. Built-in layouts are `2x2`, `2x3` (2 columns and 3 rows), and `3x2`. `[[panes]]` replaces that list: `label`, `cols`, `rows`, and an optional `keys` letter. `[[windows]]` still loads. An action whose key is already `w` replaces that default.

`M-Enter` or `M-x`, then `a`, opens that agent window for the current directory. `sjmp_tmux_dash '{path}'` still asks for a place and then opens the default dashboard. On that place list, Enter uses the pin. Tab lists one level of children of the highlighted pin. Each child row is numbered `01`, `02`, and so on. Type that number or the name and press Enter. `01` selects the first row and `10` selects row 10. Enter on a child uses that directory. Esc on the child list returns to the pins. A pin with no children stays on the place list. `Esc` from the place list returns to the action palette. `Esc` on that palette closes it. `M-Enter` or `M-x`, then `l`, opens the local one when the action is `sjmp_tmux_dash '{path}' local`. `SJMP_AGENT_CMD` overrides that default for one shell, not `l`. Other actions are unchanged: Enter there still runs the highlighted action. Inside tmux, a root binding on `M-Enter` runs first. This config leaves `M-Enter` unbound, so it reaches the shell. In vterm, `M-Enter` is the actions chord. `M-x` stays Emacs.

`pin --keys` refuses `p` / `P` / `x` (sjmp chords), `b` / `f` / `d` / `y`
(readline), and letters already used by another favorite.

The fzf picker accepts numbered picks `1`–`9` only while the query is empty. The child list is numbered `01`, `02`, and so on, and those digit keys stay in the query.

**SymWorx org standard** (GitHub Flow):

| Branch | Role |
|---|---|
| `worx` | Default. Feature PRs land here. |
| `release/vX.Y.Z` | Optional freeze |

## Docs

- [docs/DESIGN.md](docs/DESIGN.md) — architecture, chords, config
- [docs/ROADMAP.md](docs/ROADMAP.md) — shipped vs next
- [CONTRIBUTING.md](CONTRIBUTING.md) — PRs target `worx`
- [DEVELOPMENT.md](DEVELOPMENT.md) — build and release path

## License

[Apache License 2.0](LICENSE).
