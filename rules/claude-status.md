---
title: claude-status
sources:
  - src/status.rs
  - src/bin/oko-hook.rs
  - src/iterm/watch.rs
covers: >
  how a Claude Code tab reports what it is doing — the hook binary and the events it
  answers to, the status file's path and format, the identity join to a row, the two clocks
  a value ages on, which sessions are written at all, what deletes a file, and the holes that
  remain
max_lines: 200
generated: 2026-08-16
---

# Claude status

**The coupling is one directory of small files, in one direction.** Claude Code decides
when a hook runs and runs it, and never knows Oko exists. Oko reads one thing back: the session
file of a tab whose prompt is open ("An answered prompt", below).

## The hook

`oko-hook` (`src/bin/oko-hook.rs`), registered in `~/.claude/settings.json` with an
absolute path that `oko-hook --print-settings` fills in from `std::env::current_exe`. Oko
never edits that file itself. A binary, not a shell script, because parsing the event JSON
in shell needs `jq`.

`--help`/`-h` prints its two forms and exits 0, matched **ahead of the stdin read** — on
nothing but `--print-settings` it answered `--help` by blocking in `read_to_string` forever.

| Event (matcher) | Writes |
|---|---|
| `SessionStart` (`startup`, `resume`) | `ready` |
| `SessionStart` (`clear`) | `ready`, **keeping the count of background tasks the file held** |
| `UserPromptSubmit` | `working` |
| `PreToolUse` (`*`) | `working`, **and the tool's name** |
| `PostToolUse` (`*`) | `working`, tool cleared |
| `PermissionDenied` (`*`) — **auto mode** denied a call; the agent runs on | `working` |
| `Notification` (`permission_prompt`, `agent_needs_input`, `elicitation_dialog`, `elicitation_url_dialog`) | `waiting` |
| `Notification` (`elicitation_complete`, `elicitation_response`) | `working` |
| `Stop`, `StopFailure` | `ready`, **and the count of background tasks running** |
| `SessionEnd` (reason `clear`) | nothing |
| `SessionEnd` (any other) | deletes the file |

**Every matcher is load-bearing**, and `src/bin/oko-hook.rs:action` repeats them as a
second line of defence — it is also the *only* filter for the two `Notification` rows,
which write opposite statuses and cannot be split by matcher. `Notification` fires for nine
types, one of them `idle_prompt`, about a minute after every turn: registered bare, `ready`
becomes unreachable and `waiting` stops meaning *this agent is blocked*. `SessionStart`
fires on `compact` — auto-compaction, **mid-turn** — which bare would announce a working
agent as done. `fork` is excluded as ambiguous.

Two facts govern how the block is written. A matcher of only letters, digits, `_`, `-`,
spaces, `,` and `|` is an exact string or `|`-list, **not a regex**, and each event matches
a different field (`tool_name`, `notification_type`, `source`); `UserPromptSubmit` and
`Stop` take no matcher at all. And `timeout` is 5 s everywhere except `SessionEnd`, whose
hooks share a 1.5 s budget that a longer per-hook timeout would *raise*.

**The hook is silent on both streams and exits 0 on every path**, its own errors included.
Stdout becomes Claude's context on `UserPromptSubmit` and `SessionStart`; stderr is shown
to the user on `SessionStart` and `SessionEnd`. `OKO_HOOK_DEBUG` diverts errors to
`~/.oko/hook.log`.

## The file, and the join

`~/.oko/status/<iterm-uuid>.json`, absolute because a hook's `cwd` is whichever project
that session is in (`src/status.rs:status_dir`). Written temp-file-plus-rename in the same
directory (`src/status.rs:write`) — Oko reads it concurrently, and the rename is also what
moves the directory's mtime.

    {"iterm_session_id":"F79BC…","claude_session_id":"…","status":"working","at":"…Z"}
    {…,"status":"working","at":"…Z","tool":"Bash"}      ← PreToolUse only
    {…,"status":"ready","at":"…Z","background":1}       ← Stop with work running
    {…,"status":"waiting","at":"…Z","session_file":"/…/sessions/123.json"}   ← prompt open

`tool`, `background` and `session_file` are **absent** rather than null or zero when there is none, so every
file Phase 3 wrote still reads: `src/status.rs:Entry::from_json` takes them through optional
accessors, not the required-field closure the other four use.

The join key is the UUID after the colon in `TERM_SESSION_ID`, then `ITERM_SESSION_ID` — the
same two names in the same order as `src/iterm/watch.rs:resolve_own_session`. **With neither
set, no file is written at all**: Terminal.app has no iTerm2 identity, and a file nothing
can match is a file nothing can sweep. The Claude session id is not the join — it tells one
pane's successive sessions apart, which is what makes `src/status.rs:remove_if_owned` safe.
`/clear` fires `SessionEnd` and the successor's `SessionStart` in an order nothing documents, and
only the second does anything.

**A session is a Claude tab iff this directory holds a file for it** (exact UUID match on
`src/iterm/watch.rs:Row.session_id`), never by a process name.

## Which sessions are written

**The variable names a pane, not where the session is**: editors, multiplexers, daemons and
headless children inherit it. A write needs **the parent of Claude's session leader to be
iTerm2** (`src/bin/oko-hook.rs:place`): `CLAUDE_PID` → `getsid` → that leader's parent,
named `iTerm2` or `iTermServer…` (rename those and every status goes). One session is written
from elsewhere: a tab's own conversation after `←`, below.

| Answer (`src/bin/oko-hook.rs:effect`) | An event that writes | `SessionEnd` |
|---|---|---|
| in the pane | writes | deletes if owned |
| elsewhere | **deletes the file if this session owns it**, then the moved tab | the same |
| unknown — no `CLAUDE_PID`, or a lookup failed | nothing | deletes if owned |

The delete from elsewhere repairs an earlier build's wrong file. **No status, on purpose**:
VS Code (extension and terminal), a nested `claude -p`, `tmux`, `screen`, `script`, any
other nested terminal even inside its own pane, a background session that is no tab's own
conversation (`--bg`, `/bg`, `claude attach`), and Claude Code before 2.1.214. `OKO_HOOK_DEBUG` logs each refusal.

### A tab whose conversation moved to the background

`←` moves a tab's conversation to a daemon process with a new session id. The tab's `claude`
stays and fires nothing until it exits. `src/bin/oko-hook.rs:write_moved_tabs` follows the link
in Claude Code's `<config>/sessions/<pid>.json` files: the background process's `jobId` equals
the tab's `parkedJobId`. The tab's process must itself be in a pane, and its status file is the
one its `sessionId` owns (`src/status.rs:pane_owned_by`, newest `at` of several). **The write
keeps that owner**, so the tab's own exit still deletes the file. **`TERM_SESSION_ID` is not
used**: a background process carries the id of the tab that started the *daemon*.

`SessionEnd` (not `clear`) writes `ready` there rather than deleting: the tab's `claude` is still open, and the
file is the only record of its pane. Claude Code may delete the process's file before that hook
runs, so `src/bin/oko-hook.rs:job_of` falls back to `CLAUDE_JOB_DIR`, unless another process
holds the job, which is how a nested `claude -p` ending is told apart.

## What removes a status, and what ages one out

1. `SessionEnd` deletes the file, conditionally as above, and not on `/clear`.
2. `src/iterm/watch.rs:sweep_status` deletes any file whose session is in **no window of
   the whole `ListSessions` response** — not Oko's rows, which are window-scoped: sweeping
   against those would destroy Claude tabs' status in other windows, and two Okos would
   delete each other's files continuously. **Buried sessions count as alive.** It runs in
   `rescan`, the only place a closing tab produces an event, and covers a `kill -9`.
3. An answered prompt ends a `waiting`, below. The file is not rewritten.
4. `working` older than its threshold renders `◌ stale`. **`waiting`, `ready` and
   `background` never age** — an agent waiting twenty minutes is the answer the product
   exists to give, and `ready` is legitimately hours old.

## The two clocks, and the ladder

Which threshold a `working` expires on is the one thing `tool` decides
(`src/status.rs:Entry::shown`). Without one, `OKO_STALE_AFTER` — 10 minutes. With one,
`OKO_TOOL_STALE_AFTER` — **45 minutes**, because a tool in flight is not silence: a quiet
fifteen-minute build reports `◐ working >10m` rather than `◌ stale`.

**`PreToolUse` sets the field and every other event clears it.** That rule is total over the
table above by construction — `src/status.rs:write` builds a whole `Entry` and renames it, so
there is no "leave this field alone" — and it stays total when a row is added. It is safe
because the field is consulted only on `working`, and the other statuses never age.

**45 is off the ladder deliberately** (OQ-6). At 30 minutes or 1 hour the bucket fires at the
same instant staleness does and that rung can never render; off it, a long build legibly
climbs `>5m` → `>10m` → `>30m` first. The ladder itself (`src/status.rs:Age`) is `None` under
five minutes, then `>5m`, `>10m`, `>30m`, `>1h`, and every status carries it — one clock with
one meaning, `now - at`, or since the answer for an answered prompt. Buckets rather than seconds because a live counter would redraw the
table every second forever.

**One tool slot, and it degrades off.** Parallel calls mean the first `PostToolUse` clears
the field while the others run, and the row falls back to the 10-minute clock — Phase 3's
behaviour, not a wrong answer. Pressing Esc *during* a tool leaves it outstanding, so that
row claims `working` for up to the longer threshold; the next `UserPromptSubmit` corrects it
within seconds, which is why interrupt-then-walk-away is the accepted cost.

## Background work

A turn can end with work still running — a `run_in_background` shell, a `Monitor`, a
background subagent. `src/bin/oko-hook.rs:background_tasks` counts `Stop`'s
`background_tasks` entries whose `status` is `"running"`, the one word measured (OQ-18), and
never reads `type` (a `Monitor` is listed as `"shell"`). A `ready` with a count above zero
shows **`◔ background`** (`src/status.rs:Entry::shown`) — **derived, never written**, like
`stale`, since `from_json` refuses a word it does not know and an older dashboard would drop
the row. **`Stop` and `StopFailure` set the count; every other event clears it, but for a `/clear`**
(`src/bin/oko-hook.rs:Action`), which reads it back from the file it replaces
(`src/status.rs:background_of`): the work runs on, and neither of its events lists it. A finished
task wakes the agent into one turn, `UserPromptSubmit` → `Stop` (OQ-19), whose list holds
only what still runs: `background` → `working` → `background` with one fewer, or `ready`. A
background subagent's tool calls write `working` while it works. Crons do not count.

## An answered prompt

**No hook fires when a human answers a prompt**, and the next one comes when the tool ends. Claude
Code's session file does say: `waiting`, then `busy`, `idle` or `shell`. So a hook writing `waiting`
names that file in `session_file`, **only if it says `waiting` then** (`src/bin/oko-hook.rs:prompt_file`):
its own, or in a moved tab its parked job's and never the tab's (`src/bin/oko-hook.rs:open_prompt`).
`src/status.rs:Store::refresh` watches it: `busy` shows `working` on the longer clock, `idle` `ready`,
`shell` `background` (`src/status.rs:answer_of`). **Anything else stays `waiting`**, a missing file too.

## Holes, stated

- **A user interrupt fires `Interrupt`, which is not registered** (OQ-29), and no `Stop`, so the row
  is left saying `working`. Staleness covers it.
- **A prompt whose file did not say `waiting`** when the hook looked has no `session_file`, and waits for
  the next hook. MCP elicitations are unmeasured (OQ-28).
- `PermissionRequest` was rejected for `waiting`: it fires whenever a call needs a decision,
  including auto-approved ones, and a row flashing `waiting` on every tool call is noise.
  `Notification`'s ~6 s delay is treated as a filter instead.
- Unsettled: whether Claude Code runs other tools in a batch while a permission dialog is
  open, which would let a `PostToolUse` overwrite a live `waiting`.
- **A background task stopped from `/tasks` fires nothing**, so the row says `background`
  until the human's next prompt, whose `Stop` lists only what still runs. `/clear` keeps it too.
- **A `/clear` while a background subagent is in a tool call** reads `ready` until its next event:
  its `PreToolUse` had already written over the count. `/resume` is unmeasured (OQ-26).
- **A Claude that stays in the pane's session passes** (OQ-22), so one spawned by an MCP
  server, or a pre-2.1.214 one under a newer one, could write over its parent's file.
- **`sessions/` is undocumented**, measured on 2.1.358. If `parkedJobId` goes, a moved tab keeps
  its last status, usually a false `ready`; if `status` goes, an approved command reads `waiting`
  until it ends. Look there first.
- **A tab displaying some other background session** reports its own conversation (OQ-24).
