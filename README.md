# Oko

*"The eye."* A dashboard tab inside iTerm2 that shows what every other tab in the window is
doing — and jumps to the one you press Enter on.

```
 Oko — window 0                                                    6 rows
 ────────────────────────────────────────────────────────────────────────
   tab  name             process   status          where
 ▸ 1    api work         claude    ● waiting >10m  ~/dev/main/oko
   2    spec-driven-dev  claude    ◐ working       ~/dev/main/spec-driven-dev
   3    mdview           claude    ◌ stale >30m    ~/dev/main/mdview
   3    spec-driven-dev  zsh                       ~/dev/main/spec-driven-dev
   4    src              hx ui.rs                  ~/dev/main/oko/src
   5    oko              oko                       ~/dev/main/oko
 ────────────────────────────────────────────────────────────────────────
 ↵ jump    ↑↓ select    r rename    q quit
```

One row per **session**, not per tab: a split tab is two rows sharing one tab number, and
Oko's own session is a row like any other. The table is live — a `cd`, a command starting,
a tab opened, closed, split or dragged all show up without restarting anything.

**Every row has a name**, because `where` tells three agents apart only when their
directories happen to differ — and running several agents in one repository is exactly when
they do not. Un-named, a row shows the last component of its directory and follows a `cd`,
because that is a description of where it is rather than a name. Press `r` to give it a real
one; that sticks through any later `cd`, and lives on the iTerm2 session, so it survives
restarting Oko and dies with the pane.

**A Helix tab names its file.** Three editors read `hx`, `hx`, `hx`, and what tells them
apart is the file each has open — so a row whose job is `hx` reads `hx ui.rs` in the
`process` column, following Helix through `:open`, the file picker and a buffer switch.
Nothing reports that file, so Oko reads one line of the pane's screen: **its status line,
and the default one.** Move or remove the mode or position elements of
`[editor.statusline]`, rename the modes, or turn gutters off, and the row reads plain `hx`
with no file — absent rather than wrong, which is the one thing this is built to guarantee.
No other editor is covered, and nothing else of the screen is read or shown.

**So does an [mdview](https://github.com/Ivapo/mdview) tab**, as `mdview notes.md` — and
here nothing on screen is read at all. mdview holds one file for its whole life, so the file is
its launch argument, which iTerm2 reports itself; a loop of mdviews is followed file by file.
An mdview reached through a symlink or `exec -a`, or given a name that iTerm2 can only write
with an escape, reads plain `mdview`: absent, never a guessed name.

The `status` column is the reason the tool exists: with three agents running, it says which
one is blocked without your visiting all three.

| | |
|---|---|
| `◐ working` | the agent is doing something |
| `● waiting` | it is blocked on you — a permission, a question |
| `○ ready` | the turn is over; it wants a prompt |
| `◔ background` | the turn is over, but work it started — a background shell, a `Monitor`, a background agent — is still running; it takes a prompt, and will also come back on its own |
| `◌ stale` | it *said* `working`, and has said nothing since. Oko does not know |

Each carries **how long it has said so** — nothing under five minutes, then `>5m`, `>10m`,
`>30m`, `>1h`. `● waiting >10m` is how long you have been blocking it; `○ ready >1h` is how
long you have been ignoring it. Buckets rather than a live counter, so a dashboard that sits
in a tab all day redraws a handful of times, not once a second.

`stale` is the honest answer to a case Oko is not told about: pressing Esc to interrupt a turn
fires no hook it listens to, so the last thing Oko heard was `working`. After
`OKO_STALE_AFTER` (default 10 minutes) the row stops claiming it. `waiting`, `ready` and
`background` never go stale — an agent that has been waiting twenty minutes is exactly the
thing you want to see, `ready` is legitimately hours old, and so is a dev server left running.

**A tool still running is not silence.** If the hook recorded a tool that has not finished,
the row ages against `OKO_TOOL_STALE_AFTER` (default 45 minutes) instead, so a quiet
fifteen-minute build reports `◐ working >10m` rather than going stale mid-work. It is a
longer clock and not an exemption: an agent killed mid-tool still gives up eventually.

**macOS only.** Oko talks to iTerm2 and to macOS, and the crate builds on Linux without
being able to work there. It needs [iTerm2](https://iterm2.com) 3.6 or later and Rust 1.88
or later; the `status` column additionally needs [Claude
Code](https://claude.com/claude-code), and everything else works without it.

```sh
cargo install oko-iterm2        # the package is oko-iterm2; what you type is oko
```

The crate is `oko-iterm2` because `oko` on crates.io is an unrelated project. It installs
three binaries — `oko`, `oko-hook` and `oko-probe` — and there is one more setup step
below, done once per machine.

## Setup — once per machine

Oko talks to iTerm2's scripting API, which ships disabled:

**iTerm2 → Settings (⌘,) → General → Magic → Enable Python API**

iTerm2 asks for confirmation once. That dialog is the only prompt involved — no macOS
Automation grant is needed, because Oko runs inside iTerm2 and an app scripting itself
needs no grant. It takes effect immediately, with no restart.

If the API is off, Oko says so and points here rather than failing obscurely. The details —
where the socket is, how authorization works, how to reset a grant — are in
[`rules/iterm-api.md`](rules/iterm-api.md).

## Setup — the status column

The `status` column comes from Claude Code itself, through hooks. Nothing is installed per
tab and no shell profile is touched; you register one command once:

```sh
cargo install oko-iterm2        # if you have not already
claude --version                # 2.1.214 or later
oko-hook --print-settings       # prints the exact JSON block, with its absolute path
```

Merge that block into `~/.claude/settings.json` — it is a top-level `hooks` key, and hook
entries merge across settings levels, so it will not clobber a project-level block. **Oko
never edits that file itself.** Claude Code reads hooks at session start, so restart any
session you want in the table.

Install with `cargo install` rather than pointing the hooks at `target/release/oko-hook`: a
`cargo clean` would otherwise leave every Claude session on the machine running a hook that
no longer exists. Working on Oko itself, `cargo install --path .` is the same thing from a
clone.

Every registration in that block is load-bearing, and two of the matchers are there to stop
the dashboard *lying* — `Notification` fires an `idle_prompt` a minute after every turn,
and `SessionStart` fires on auto-compaction in the middle of one. See
[`rules/claude-status.md`](rules/claude-status.md) for the whole vocabulary, and for the
cases it does not cover.

The hook writes one small file per pane under `~/.oko/status/`, prints nothing, and exits 0
whatever happens — it cannot make itself visible in your session. Set `OKO_HOOK_DEBUG=1` to
send its errors to `~/.oko/hook.log`.

**A tab gets a status only for a `claude` running in the tab itself.** Everything started
from a tab inherits its `TERM_SESSION_ID`, so the hook also checks where the session really
is. These show no status:

- Claude Code in VS Code, in the extension or the integrated terminal;
- `claude` under `tmux`, `screen`, `script` or any other program that runs its own terminal
  inside a tab;
- background sessions (`claude --bg`, `/bg`), attached or not, except the one below;
- a headless `claude` that another Claude ran;
- any Claude Code older than 2.1.214.

Pressing `←` in a tab moves its conversation to the background, and that tab goes on showing
what the conversation is doing until you exit the `claude` in it.

With `OKO_HOOK_DEBUG=1`, `~/.oko/hook.log` says why a session was refused. If you are
upgrading from 0.5.0 or earlier, a tab may still carry a status that one of these wrote. It
goes at that session's next event; for one that is idle, delete the file:
`rm ~/.oko/status/<session-uuid>.json`.

## Running it

```sh
oko
```

**Start it from a tab of the window you want watched.** Oko shows the window it is itself a
tab of; it has no cross-window view, by design. A good home for it is a dedicated tab you
leave open.

| Key | |
|---|---|
| `↑` `↓` (or `k` `j`) | move the selection |
| `Enter` | focus that session — its pane, its tab, its window |
| `r` | rename the selected row — `Enter` commits, `Esc` cancels, `^U` clears |
| `q` / `Esc` | quit |

Enter changes which tab is focused and nothing else: nothing is typed into the target pane.

## Reading the rows from another program

```sh
oko --follow          # newline-delimited JSON on stdout, no terminal involved
```

The first line names the build and the schema — `{"oko":"0.6.0","schema":1}` — and every line
after it is one snapshot: `window_number`, and a `rows` array carrying `session_id`, `tab`,
`name`, `path`, `status` and `age`, plus `claude: true` for a Claude row or `job` for a plain
one, and `file` — the open file's base name — on a row whose `job` is `hx` or `mdview`. Ages are
the same buckets the table shows, never a second count, and a line identical to the one before
it is not written, so the stream is as quiet as the dashboard is.

**Three promises to a consumer.** It opens with the current state rather than waiting for
something to move; a `schema` you do not recognise means show nothing rather than a half-drawn
card; and closing your end of the pipe stops the writer within a few seconds, so a consumer
that wants Oko *optionally* can spawn it, read it, and drop it. Errors go to stderr and stdout
carries the protocol and nothing else. The full contract is in
[`rules/follow-stream.md`](rules/follow-stream.md).

`oko --version` (or `-V`) prints a version and exits without touching iTerm2, so a consumer
can tell a build that speaks this from one that does not — being on `PATH` does not settle
it. `oko --help` (or `-h`) and `oko --licenses` answer from the same place, ahead of any
connection, so none of the three needs a working setup and none of them draws a dashboard.
A flag Oko does not know is a usage line on stderr and exit 2, never a full-screen takeover
of your terminal.

```sh
oko --help                      # every flag, in one screen
oko --licenses                  # this crate's licence, and the one file that is not ours
```

## Acting on a row from another program

The stream reports; these two do what the table's `↵` and `r` do, without the table:

```sh
oko --activate <session-id>          # jump focus to that tab
oko --set-name <session-id> <name>   # name it
oko --set-name <session-id>          # clear the name, back to the derived default
```

Session ids are the ones `--follow` publishes — that is the join. Each connects, does the one
thing, and exits; a failure is a non-zero status and one line on stderr. Details in
[`rules/session-commands.md`](rules/session-commands.md).

## What it does not do

**Oko never spawns, kills, resizes or configures anything**, and there is no driving a
Claude session from here — no sending prompts, no answering permission requests. It
observes tabs you opened.

For a plain tab the `process` column shows iTerm2's `jobName` verbatim — the deepest job in
the pane's *foreground process group*, truncated to 16 bytes, so
`rust-analyzer-proc-macro-srv` reads as `rust-analyzer-pr`. A Helix pane's language server
sits outside that group, which is why such a row reads `hx` and can be given a file at all. That column is a display value and never an identity test: a row says
`claude` because a status file exists for its session, not because of anything a process is
called.

**One thing Oko is not told, and it does not pretend otherwise.** An Esc in the middle of a turn
fires no hook it listens to, which is what `◌ stale` is for. Answering a permission prompt fires
none either, but there Oko watches Claude Code's own session file while the row says `waiting`,
so a yes reads `working` and a no reads `ready` at once. That file is undocumented: if a release
changes it, an approved command reads `waiting` until it ends.

## Diagnostics

```sh
oko-probe                       # identity, then the sessions of this window, headless
oko-probe watch                 # print iTerm2 notifications as they arrive
oko-probe hx                    # every Helix pane: its job names, its screen, and the
                                # file Oko reads off it
oko-probe mdview                # every mdview pane: its command line, and the file Oko
                                # reads off it
oko-probe screen-watch <s>...   # one line per screen update, with the gap
```

`oko-probe watch` subscribes to more than the dashboard does, so when something does not
update it tells you whether iTerm2 sent an event at all.

## How this repo is organised

Oko was built spec-first, and the documents are part of the repo rather than an afterthought:

- **[`specs/`](specs/)** — *why* each decision was made, and the plan. Append-only once
  accepted, so a wrong turn stays visible with the correction beside it.
  [`specs/reviews/oko-001.md`](specs/reviews/oko-001.md) is the review record: eighteen rounds
  across six phases, every blocking finding and what it cost.
- **[`rules/`](rules/)** — *what is true right now*, tracking the code and corrected against
  it. [`iterm-api.md`](rules/iterm-api.md) is the one worth reading if you want to talk to
  iTerm2 yourself: the endpoint, the authorization dance, the join key, and the measured
  latencies. [`claude-status.md`](rules/claude-status.md) has the full hook vocabulary and
  the cases it does not cover.

`CLAUDE.md` describes the workflow; it points at a methodology that lives outside this repo,
so those paths will not resolve for you.

## License

The crate declares **`MIT AND GPL-2.0`**, and that is a description of what it contains
rather than a choice between the two.

Oko's own source is MIT — see [`LICENSE`](LICENSE). One file is not Oko's work:
**[`proto/api.proto`](proto/api.proto) is vendored verbatim from
[gnachman/iTerm2](https://github.com/gnachman/iTerm2)** (commit `f4ca0004`), which is
GPL-2.0. It is included as the interface definition for iTerm2's scripting API — the wire
format a client has to speak — and pinned by commit and hash so a schema change shows up as
a diff. It ships inside the published crate, which is why the licence field names it.

**The crate publishes no library**, and that is deliberate rather than an omission: a
dependency on it would link the vendored schema into your artifact and carry the GPL-2.0
obligation to you, and it would turn an internal seam into a public API nothing here ever
promised to keep stable. Installing and running the binaries distributes nothing and carries
no such obligation. `oko --licenses` prints all of this from an installed copy;
[`proto/NOTICE.md`](proto/NOTICE.md) has the full provenance.

If you want Oko's rows in your own program, `oko --follow` is the interface — a JSON stream
you read from a process you spawn, which degrades to nothing when Oko is not installed.
