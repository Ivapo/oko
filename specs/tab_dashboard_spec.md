---
id: oko-001
title: tab-dashboard
note: >
  The iTerm2 dashboard tab — live per-tab directory, process, the file open in a Helix or
  mdview tab and Claude Code status for every tab in the window, with Enter to jump to the
  selected one.
status: accepted
last_updated: 2026-12-30

phases:
  - name: "Phase 1 — transport spike: reach the iTerm2 API from Rust"
    reviewed: 2026-08-14
    shipped: 2026-08-14
    cut: null
    by: null
  - name: "Phase 2 — live tab table with Enter-to-jump"
    reviewed: 2026-08-14
    shipped: 2026-08-15
    cut: null
    by: null
  - name: "Phase 3 — Claude Code status from hooks"
    reviewed: 2026-08-15
    shipped: 2026-08-15
    cut: null
    by: null
  - name: "Phase 4 — what a row says: a name, and how long it has said it"
    reviewed: 2026-08-15
    shipped: 2026-08-16
    cut: null
    by: null
  - name: "Phase 5 — a stream another program can draw"
    reviewed: 2026-08-16
    shipped: 2026-08-16
    cut: null
    by: null
  - name: "Phase 6 — acting on a row from outside the dashboard"
    reviewed: 2026-08-17
    shipped: 2026-08-17
    cut: null
    by: null
  - name: "Phase 7 — publishing it: a crate a stranger can install, and what it says it is"
    reviewed: 2026-09-02
    shipped: 2026-09-02
    cut: null
    by: null
  - name: "Phase 8 — the binaries are the product: no library surface in the published crate"
    reviewed: 2026-09-02
    shipped: 2026-09-02
    cut: null
    by: null
  - name: "Phase 9 — what a Helix tab has open"
    reviewed: 2026-09-17
    shipped: 2026-09-17
    cut: null
    by: null
  - name: "Phase 10 — the Helix file on the stream"
    reviewed: 2026-09-17
    shipped: 2026-09-19
    cut: null
    by: null
  - name: "Phase 11 — what an mdview tab has open"
    reviewed: 2026-09-20
    shipped: 2026-09-21
    cut: null
    by: null
  - name: "Phase 12 — ready is not idle: work left running in the background"
    reviewed: 2026-10-18
    shipped: 2026-10-18
    cut: null
    by: null
  - name: "Phase 13 — a status only from the pane it names"
    reviewed: 2026-12-05
    shipped: 2026-12-05
    cut: null
    by: null
  - name: "Phase 14 — a tab whose conversation moved to the background"
    reviewed: 2026-12-23
    shipped: null
    cut: null
    by: null
  - name: "Phase 15 — background work outlives a clear"
    reviewed: 2026-12-24
    shipped: 2026-12-24
    cut: null
    by: null
  - name: "Phase 16 — a prompt that was answered"
    reviewed: 2026-12-29
    shipped: null
    cut: null
    by: null

extends: null
supersedes: null
superseded_by: null
related: []
reference: >
  herdr, a tmux-like manager for multiple agent sessions. Out of scope from it: spawning,
  killing, resizing or otherwise managing sessions. Oko only observes tabs a human opened.
---

# Tab Dashboard

## 1. Goal

One tab in an iTerm2 window that answers, at a glance, **which of my other tabs needs me
right now** — and gets me there in one keystroke.

**The observable is the dashboard itself:** a live table showing what every other tab in
the window is doing — working directory and foreground process for a plain tab, and
`working` / `waiting for input` / `ready` for a tab running Claude Code — where pressing
Enter on a row moves iTerm2's focus to that tab. Anything that does not end up visible in
that table, or does not make jumping to a tab work, is mechanism rather than product.

**CORRECTED 2026-08-15 (Phase 3's review round; swept in at its close-out).** That
vocabulary is three values and the shipped one is four. `◌ stale` is the fourth — a
`working` that has stopped being refreshed, which is what an Esc interrupt leaves behind
because it fires no hook at all (OQ-4 (c)). The sentence above and the sketch below both
predate it, and the sketch's header line predates the status column itself, naming three
columns for a table that draws four.

**CORRECTED 2026-10-18 (Phase 12's close-out).** Five, now: `◔ background` is a `ready` whose
turn left work running — a background shell, a `Monitor`, a background subagent — derived
from `Stop`'s `background_tasks` and never written (§2.20). The sketch was re-read and needs
no change, since none of its rows has background work.

The end state, sketched — **corrected to what shipped**:

```
 Oko — window 0                                                    5 rows
 ────────────────────────────────────────────────────────────────────────
   tab  name             process   status          where
 ▸ 1    api work         claude    ● waiting >10m  ~/dev/main/oko
   2    spec-driven-dev  claude    ◐ working       ~/dev/main/spec-driven-dev
   3    mdview           claude    ◌ stale >30m    ~/dev/main/mdview
   4    src              nvim                      ~/dev/main/oko/src
   5    oko              oko                       ~/dev/main/oko
 ────────────────────────────────────────────────────────────────────────
 ↵ jump    ↑↓ select    r rename    q quit
```

**CORRECTED 2026-08-16 (Phase 4's close-out).** The sketch above now carries the `name`
column and the age, both of which Phase 4 added; row 1 is named and rows 2–5 show the derived
default, the last component of `where`. Nothing else about it changed.

Row 4 is a plain tab: it gets a process name and a directory and no status, because
nothing reports one for it. Row 5 is Oko itself — it is a session in the window like any
other and is not special-cased out. Rows 1–3 are Claude Code tabs, and the status column
is the reason the tool exists: a human running three agents wants to know which one is
blocked without visiting all three. Row 3 shows the fourth value: Oko heard `working` and
has heard nothing since, and says so rather than keeping a claim it can no longer support.

**Two things in that sketch are end-state, not intermediate.** The `claude` label on rows
1–3 comes from the status file, not from the process name — iTerm2 reports a *descendant*
of `claude` for those tabs, which on this machine is `node` (§2.2, OQ-2) — so before
Phase 3 exists those rows read whatever that descendant is. And the status column arrives
only with Phase 3.

### 1.1 Non-goals

- **Oko does not spawn, kill, resize or configure sessions.** It observes tabs that a
  human opened. This is the whole difference from herdr, and it is what keeps the design
  small enough to be worth building.
- **No cross-window view.** Rows are the sessions of the window Oko itself is in. A
  multi-window rollup is a different product and a different set of identity problems.
- **No scrollback, no screen content, no output preview.** See §2.7.
- **No control of a Claude Code session from the dashboard** — no sending prompts, no
  answering permission requests. Enter changes which tab is focused and nothing else.
- **Not a general process monitor.** The plain-tab row exists to give context to the
  Claude rows, not to compete with `htop`.

**CORRECTED 2026-09-17 (added with Phase 9, which narrows the third bullet).** Oko still
*shows* no scrollback, no screen content and no output preview, and that half of the bullet
stays true. What Phase 9 adds is *reading* one line of a Helix pane's screen — its status
line — to derive one word, the open file's name, for a row whose job is `hx`. No text of the
pane is displayed and no status is inferred from it. §2.17 is the argument; §2.7's decision
for Claude rows is untouched. Left as written because it is still true of everything Oko
draws, and a reader stopping here needs to know it no longer describes everything Oko reads.

## 2. Design

### 2.1 Where the tab list comes from, and how Oko reaches it

iTerm2 exposes a local scripting API that reports windows, tabs and sessions, and reports
them **live** rather than only on request — it supports variable-change subscriptions, so
OQ-3's push branch is real and not an assumption.

Three facts about that API were checked on this machine (iTerm2 3.6.11, 2026-08-14) and
each one costs the implementer something:

1. **The API endpoint is not the socket in the iTerm2 support directory.**
   `~/Library/Application Support/iTerm2/iterm2-daemon-1.socket` is held by
   `iTermServer-3.6.11` — the session-restoration multiserver that keeps ttys alive
   across restarts — and is unrelated to scripting. The scripting API is a **separate
   WebSocket server inside iTerm2 itself**. Discovering its actual endpoint is a
   deliverable of Phase 1, not an assumption this document is entitled to make.
2. **The API is off by default and is off here.** Neither `EnableAPIServer` nor
   `NoSyncEnableAPIServer` exists in `com.googlecode.iterm2`, and iTerm2 holds no
   listening TCP socket. A human must turn it on.
3. **A client must authorize.** iTerm2 gates API clients behind a per-process
   authorization step with a cookie and a user-facing confirmation prompt. This sits
   between the implementer and every gate check in every phase, so it is scope, not
   background.

Oko connects to that API, finds the window it is running in, and builds one row per
session in it (§2.8).

**Finding its own window is itself unverified, and everything else rests on it.** The
intended mechanism is: take the UUID after the colon in `TERM_SESSION_ID` (§2.4), ask the
API which window contains that session. That requires the UUID iTerm2 exports into the
pane's environment to be *the same identifier* the API calls a session id. Plausible,
unconfirmable while the API is off, and load-bearing three times over — window scoping
here, navigation in §2.5, and Phase 3's status join in §2.4.

So **Phase 1 establishes the join key before it enumerates anything**, and carries
fallbacks rather than assuming the first one works. In order: the `TERM_SESSION_ID` UUID
against the API's session id; failing that, the pane's tty device, which the probe can
read for itself and which a session must know; failing that, the `wNtMpK` prefix, which
is a position and would work only until a tab is moved. **Whichever one joins is named in
§2.4 and in `rules/iterm-api.md`** — the key is a design output of the phase, not an
incidental.

### 2.2 What a plain tab reports

For each session the API exposes live per-session variables, two of which matter: the
session's current working directory, and the name of the job running in the foreground.
Oko reads those two and renders them.

**The foreground job is the *deepest* one, not the tab's top-level command.** iTerm2
resolves the foreground process group and reports the deepest job in it. A tab running
Claude Code therefore reports **a descendant of `claude`**, not `claude` itself, whenever
one exists: on this machine that is `node`, because the session runs an MCP server subtree
(`claude` → `npm exec` → `node`). A session with no MCP servers configured would surface
`claude`. The name is therefore a function of the user's configuration, which is exactly
why it cannot be an identity test. This is the single most consequential correction in
this section: it is why §1's sketch labels Claude rows from the status file rather than
the job name, and it is what OQ-2 is really about.

**CORRECTED 2026-09-17 (Phase 9's close-out, and it refines OQ-15 rather than repeating
it).** The word doing the work in the paragraph above is **foreground**, and OQ-15 read past
it: that question concluded this section was contradicted, because `jobName` stays `hx` over a
Helix pane running a language server, where "the deepest job" would predict `node` or
`rust-analyzer-pr`. Measured again at close-out, on two live panes and their process trees:
`jobName` follows a descendant when the descendant is in the session's **foreground process
group** — this machine's own Claude Code pane reads `caffeinate`, a child of `claude` — and
stays at the top-level job when the descendant is not, which is where an editor's language
server lives. `deepestJob` is the variable that descends regardless. **So the sentence above
is right and OQ-15's "does not fit" is the part that was wrong**; what neither said is which
descendants count, and that distinction is exactly what lets Phase 9 gate on `jobName` at
all. §2.2's conclusion is untouched either way: the name is a function of the user's
configuration and never an identity test (OQ-2).

**No per-tab installation, no shell cooperation, nothing sourced in a profile** — a plain
row costs the user nothing beyond enabling the API once (§2.1). That is the contrast with
the hook machinery of §2.3, and it is why the table exists before any of it. It is *not*
a claim that Oko needs no setup at all.

### 2.3 What a Claude Code tab reports

A directory and a process name do not distinguish an agent that is thinking from one that
has been waiting twenty minutes for a permission answer. That distinction is the product,
and it has to come from Claude Code itself.

Claude Code runs a **hook** — a command of our choosing — on named events. Ten registrations
carry the status vocabulary, and the shape of the table is *not* three events for three
statuses. **Every matcher below is load-bearing**; each was verified against Claude Code's
hooks reference on 2026-08-15, and the ones that are missing are what make a row lie.

| Event (matcher) | What it means | Writes |
|---|---|---|
| `SessionStart` (`startup`, `resume`, `clear`) | a session began or was reset | `ready` |
| `UserPromptSubmit` | a prompt was just submitted | `working` |
| `PreToolUse` (any tool) | a tool call is starting | `working` |
| `Notification` (`permission_prompt`, `agent_needs_input`, `elicitation_dialog`, `elicitation_url_dialog`) | Claude is blocked on a human | `waiting` |
| `Notification` (`elicitation_complete`, `elicitation_response`) | the human answered it | `working` |
| `PostToolUse` (any tool) | a tool ran, so a permission was granted | `working` |
| `PermissionDenied` (any tool) | **auto mode** denied a call; the agent runs on | `working` |
| `Stop` | the turn finished; ready for the next prompt | `ready` |
| `StopFailure` | the turn ended on an API error | `ready` |
| `SessionEnd` | the session is over | deletes the file |

**CORRECTED 2026-12-24 (Phase 15).** `/clear` has rows of its own: `SessionStart` (`clear`) writes
`ready` **and keeps the count of background tasks the file held**, and `SessionEnd` with reason
`clear` does nothing (§2.23).

**CORRECTED 2026-10-18 (Phase 12's close-out).** The `Stop` row's gloss is no longer the
whole story: a turn can finish with work it started still running, and "ready for the next
prompt" then hides that the agent will come back on its own. Both rows still write `ready`,
now with a count of the background tasks still running, and a count above zero shows
`◔ background` — §2.20.

**Most of those rows exist because the naive three-event version writes a status that
lies**, which §2.7 rejects screen-scraping to avoid — so they are corrections, not
completeness for its own sake:

- **`Notification` must carry a matcher.** It fires for nine notification types, and one of
  them is `idle_prompt` — "Claude finished responding about 60 seconds ago and you haven't
  typed since". Subscribed bare, every idle agent flips `ready` → `waiting` a minute after
  each turn, `ready` becomes unreachable in the steady state, and `waiting` stops meaning
  *this agent is blocked* — the one distinction §1 says the tool exists for. Gate check 9
  is the check that sees it; nothing shorter can.
- **`SessionStart` must carry one too**, for the same reason in the opposite direction. Its
  matchers are `startup`, `resume`, `clear`, `compact` and `fork`, and **`compact` fires on
  auto-compaction in the middle of a turn** — registered bare, every compaction of a long
  turn tells a human "this agent is done, go prompt it" while it works. `fork` is excluded
  as ambiguous rather than wrong; the next real event corrects it either way.
- **Something has to clear `waiting`.** Granting a permission fires no notification of its
  own, so without `PostToolUse` the row reads `waiting` for the rest of a turn the agent is
  actively working through.

**CORRECTED 2026-08-15 (during Phase 3's implementation): `elicitation_url_dialog` was
missing.** The reference documents nine notification types; the round-2 rebuild of this
table read five of them into the `waiting` matcher and did not carry this one, which fires
when an MCP server asks the human to open a browser URL and is `elicitation_dialog`'s exact
sibling — same blocked-on-a-human meaning, same ~6 s gate. Left out, that row reads
`working` while it waits, which is the confidently-wrong failure §2.7 rejects
screen-scraping to avoid. Added to the table above and to the matcher. This is the third
correction to arrive by the same route as round 2's two: **an event was reasoned about
without its full list of types being read.**

**Two endings fire nothing, and both are recorded as holes rather than papered over:**

- **A human denying a permission.** `PermissionDenied` is *not* that event — it fires "when
  auto mode denies a tool call" — and `PostToolUseFailure` fires only for a tool that ran
  and errored, which a denied call never does. Nothing announces a human's *no*. The
  bound is `PreToolUse`, which is in the table for this reason: it fires before the next
  tool call (the documented order is `PreToolUse` → `PermissionRequest` → `PostToolUse`),
  so a denial that Claude follows with another tool call clears within one call, and one it
  follows with plain text clears at `Stop`. In between, the row says `waiting` while the
  agent works. That window is the residual lie, and it is smaller than the turn.
  **CORRECTED 2026-12-29:** on Claude Code 2.1.358 a human's *no* ends the turn. It fires
  `Interrupt`, which is not registered here, and no `Stop`, so the row says `waiting` until the
  next prompt, however long that is. §2.24 measures it and closes it.
- **A user interrupt (Esc).** `Stop` hooks "don't fire on user interrupts" and an API error
  fires `StopFailure` instead, so an interrupted turn is left saying `working` with nothing
  to correct it. **Nothing covers this**, and it is what OQ-4's staleness rule is for rather
  than something an eleventh registration fixes.

`PermissionRequest` was considered for `waiting` and rejected: it fires whenever a tool
call *needs a decision*, which on a permissive settings file may include calls that are
auto-approved, and a row that flashes `waiting` on every tool call is noise. `Notification`
fires when the human-facing prompt actually appears — about six seconds after Claude stops
seeing typing, which is a delay the gate has to know about (check 2) and is arguably the
right filter anyway: a permission answered in three seconds never needed a dashboard.

**The hook writes nothing to standard output.** For `UserPromptSubmit` and `SessionStart`,
Claude Code adds plain-text stdout to Claude's context — so a stray `echo` in this hook
silently prepends text to the user's prompt in every Claude session on the machine. It
writes its file, and exits 0 whatever happens.

Each firing writes one small status file. Oko reads those files and merges them into the
table. **Claude Code decides when a hook runs and runs it; Oko never queries Claude Code
and Claude Code never knows Oko exists.** The coupling is one directory of small files,
in one direction.

`~/.claude/settings.json` exists on this machine and has **no `hooks` key** today
(checked 2026-08-14, re-confirmed 2026-08-15), and this repo has no project-level
`.claude/settings.json` to collide with, so Phase 3 adds a key rather than merging into an
existing configuration.

### 2.4 Matching a status update to a row

A status file is useless unless Oko can say *which row it belongs to*. Two identifiers
meet in the hook, and only in the hook:

- **Claude Code's session id**, passed to every hook as JSON on standard input.
- **iTerm2's `TERM_SESSION_ID`**, exported into every pane's environment. Observed shape:
  `w0t2p0:F79BC39C-B1C1-47C3-9E9D-6820789978D9` — a window/tab/pane triple, a colon, then
  a session UUID.

The hook script runs *inside the pane*, so it can read both, and it writes both into the
status file. The UUID is what joins a status file to a row; the Claude session id is what
lets one pane's successive sessions be told apart. The window/tab/pane prefix is
deliberately **not** the join key — it encodes a position, and positions change when tabs
are reordered or moved between windows.

**CORRECTED 2026-12-05 (Phase 13, §2.21).** "The hook script runs inside the pane" is not
given. `TERM_SESSION_ID` is inherited by anything started from a pane, wherever it then runs,
so a session can carry a pane's id without being in it. The id still says which pane; §2.21
adds the check that it can be believed.

This join inherits §2.1's unverified identity claim: it works only if that UUID is the
API's session id. **Phase 1 settles it and writes the answer back into this section** —
if the UUID is not the key, the sentence above naming it as the join is what gets
corrected, and the hook writes whichever identifier does join.

**CONFIRMED 2026-08-14 (Phase 1).** It is the UUID. A session's `id` variable equals the
part of `TERM_SESSION_ID` after the colon, so nothing above needed correcting. Both
fallbacks also join and are recorded in `rules/iterm-api.md`, which matters because it
makes "none of the three joins" a real failure rather than a formality — but `id` is the
key, and Phase 3's hook writes that.

**And it is one identifier, not two.** `ListSessions`' `unique_identifier` and the
session's `id` variable carry the same string, so a row stores one id and §2.5's activate
takes the same value the status join uses. Worth stating because the two arrive by
different paths and an implementer holding both would be right to wonder. **The evidence
is narrower than the claim sounds**, and the difference matters to Phase 3 rather than to
Phase 2: the probe prints both values only for the four sessions of its own window, plus a
mismatch diagnostic on the joined session that never fired. Four sessions and one
assertion, not eleven.

### 2.5 Navigation

Each row carries the iTerm2 session id it was built from. On Enter, Oko calls the API's
activate operation for that session, which focuses the session, its tab, and raises its
window. The API's activate request does carry session selection, tab selection and
window-ordering flags, so the operation §1 depends on exists. Nothing else is sent, and
no key is injected into the target pane.

### 2.6 Why a dashboard tab, and not a side panel (decision, recorded)

A side panel means a split pane, and a split pane lives inside exactly one tab. To be
visible from every tab it would have to be repeated in every tab — a separate running
copy of Oko per tab, each connected to the API, each rendering the same table.

The dashboard tab pays a real cost for avoiding that: it is not visible at the same time
as your work. One copy of the program, in one fixed tab, reachable from anywhere, is the
trade taken.

### 2.7 Why hooks, and not reading the screen (decision, recorded)

The same API can return a pane's visible text, and a program could scan it for a spinner
or a permission prompt. That needs no cooperation from Claude Code at all, which is a
genuine advantage and the reason this is recorded rather than assumed.

It is rejected because the thing being matched is a **user interface**, which changes
without notice and without a version number. A cosmetic change to a spinner silently
turns every Claude row into a wrong answer — and a status dashboard that is confidently
wrong is worse than one that is absent, because it is trusted. Hooks deliver structured
data on events Claude Code names and documents; the failure mode is a status that stops
updating, which is visible, rather than one that lies.

**CORRECTED 2026-09-17 (added with Phase 9).** This stays the decision for *status*, and for
Claude rows nothing here moves. Phase 9 does read a screen — one status line of a Helix
pane, for a file name — and §2.17 argues why neither of this section's grounds reaches it:
there, a structured source existed and the screen would have been a worse copy of it; for
Helix no structured source exists, and a file name is context rather than the call to action
a status is. The sentence this section ends on is the one §2.17 is built to keep — a value
that stops updating, not one that lies.

### 2.8 One row per session, not per tab (decision, recorded)

A tab split into two panes is **two sessions**. Rows are sessions, because every
identifier this design turns on is a session identifier: `TERM_SESSION_ID` is per pane,
the status file's join key is per pane, and the activate operation targets a session. A
tab row would have to pick one of its panes' directories and statuses to show, and the
case where that choice is wrong — two agents running side by side in one split tab — is
precisely the case the product exists for.

The `tab` column therefore shows the **tab index**, and two sessions in a split tab share
one tab index while occupying two rows. Phase 2's gate checks this directly, because a
gate with no split in it would pass either implementation.

**Where that index comes from (established 2026-08-14, during Phase 2's review round).**
**The API exposes no tab index, so it is the 1-based position of the tab in
`ListSessionsResponse.Window.tabs[]` and nothing else.** Two other sources are within
reach and both are wrong. `ListSessionsResponse.Tab` carries `tab_id`, an opaque string,
and tab scope has only `id`, `title` and the `titleOverride`/tmux fields — no index
anywhere. The sibling `Window` message *does* carry `number`, which makes the absence look
deliberate rather than an oversight; and the `tabIndex` and `tabNumber` symbols in the
iTerm2 3.6.11 binary are Objective-C selectors and ivars
(`asyncCreateTabWithProfile:…tabIndex:`, `_tabNumberForItermSessionId`), not variable
names. And the `t` component of `termid` is a **monotonically increasing id, not a
position**: Phase 1 observed `t0 t1 t2 t3 t4 t5 t8` across seven tabs of one window, so it
already disagreed with the tab bar by three before anyone tried to use it.

That leaves one unverified property, and it is the reason Phase 2's gate says what it
says: **nothing has established that `tabs[]` is in tab-bar display order** rather than
creation order or something else, and reordering tabs is the case that would tell them
apart. So the gate compares the column against iTerm2's own tab bar rather than against
itself — a check that two split rows merely *share* a number passes for all three
candidate sources, including the two ruled out here.

### 2.9 Rust and ratatui (decision, recorded)

The dashboard is a Rust binary rendering with ratatui. It is a long-lived foreground TUI
that redraws on events and does approximately no computation, so the choice is about the
author's fluency and a single self-contained binary, not about performance.

**This decision is independent of OQ-1.** Two of that question's three transports keep a
Rust/ratatui host untouched and change only how it talks to iTerm2. Only the third —
abandoning the API for `osascript` — would reshape the program, and it is the candidate
least likely to survive.

### 2.10 What a row is called (decision, recorded — added by Phase 4)

Three agents in three repositories are told apart by `where`. **Three agents in one
repository are not** — two worktrees of the same checkout, two panes of a split tab, or
simply two `claude` sessions started in the same directory — and that is precisely the case
§1 exists for: a human running several agents wants to know *which one* needs them. The
`where` column answers that only by accident of the directories happening to differ.

Nor does iTerm2's own tab bar help. A Claude Code tab's title is whatever iTerm2 derives
from the job, which §2.2 established is some unfamiliar descendant — `node`,
`rust-analyzer-pr`. The tab bar is the one place a human already looks, and for these tabs
it says nothing.

So every row carries a **name**.

**The default is derived, not stored.** An un-named row shows the last component of its
`path`, computed at render time. `cd` somewhere else and the label follows, because it is
not a name — it is a description of where the row currently is. Storing that default at
first sight would freeze it to whatever directory the pane happened to be in when Oko
started, which is the wrong answer for a shell a human navigates.

**An explicit rename is stored, and it is then the name** — through any subsequent `cd`,
because at that point a human has said what this row *is*, which no directory change
invalidates.

**Where it is stored: `user.okoName`, a variable on the iTerm2 session itself**, set through
`VariableRequest`'s `set` field, which `src/iterm/client.rs:variables` already carries and
has never used. Names set this way must begin with `user.` (`VariableResponse.INVALID_NAME`
says so), which is why the key is spelled that way.

The alternative — a file, as §2.3's statuses use — was rejected, and the reason is that
Phase 3 already paid for the lesson. A file keyed by session id needs its own sweep, its own
answer to "what if the pane is gone", and its own concurrent-write discipline; OQ-4 needed
*three* mechanisms to make that safe for statuses. A session variable needs none of them: it
dies with the pane, so nothing sweeps it; iTerm2 owns the concurrency; and **two Oko
instances see one value with no sync protocol at all**, which is what makes a name set in
one place appear in another.

**Renaming does not touch the real tab title.** `session.set_name` and `tab.set_title` both
exist in the API and both are deliberately unused here: changing what a human sees in their
own tab bar is configuring a session they opened, which §1.1 rules out, and a title set by a
program that then exits stays set. Recorded so a later pass does not quietly regress it —
mirroring the name into the tab bar is a decision to re-argue §1.1, not a convenience.

**Clearing a name is setting it to JSON `null`**, which unsets the variable and reads back
*absent* — measured, not assumed (OQ-5). The empty string is deliberately not the encoding:
`src/iterm/client.rs:decode_json_value` maps `""` to `Some("")`, which satisfies "the
variable if set" and would render a blank name that no further rename could escape.

A name dies with its pane. That is correct rather than a limitation: it names *this agent's
work*, and the next thing to occupy that pane is not that work.

### 2.11 How long it has been true (decision, recorded — added by Phase 4)

§1's motivating sentence is "an agent that has been **waiting twenty minutes**". The shipped
table shows no minutes at all. A row blocked for twenty seconds and one blocked for twenty
minutes render identically, and only one of them is a question.

So every status carries an age, and **it is one clock with one meaning**: time since the
last hook fired for that session — `now - at`, the same subtraction staleness already makes
(§2.3, OQ-4 (c)). Read across the four values it stays coherent:

| | reads as |
|---|---|
| `● waiting >10m` | how long you have been blocking it |
| `◐ working >5m` | how long since it last did anything |
| `○ ready >30m` | how long you have been ignoring it |
| `◌ stale >10m` | how long since the last credible signal — here the age *is* the reason |

**It is shown in buckets, not in seconds, and the buckets are load-bearing.** Nothing under
five minutes, then `>5m`, `>10m`, `>30m`, `>1h`. An age only appears once it starts being a
question, so a row that just changed stays clean.

**This is what keeps Oko quiet, which is a requirement and not a preference.** A live
seconds counter would redraw the table every second, forever, for a program whose whole
purpose is to sit in a tab all day. With buckets the *displayed* value changes a handful of
times a day, and `src/iterm/watch.rs:emit_if_changed` — which already rebuilds the merged
view on every tick and emits only on a difference — fires exactly at a boundary and is
silent otherwise. **No timer is added and none is wanted**: a periodic re-render would
redraw when nothing had changed, which is the same defect wearing a different hat.

One interaction to know. With `OKO_STALE_AFTER` at its 10-minute default, a `working` can
only ever reach `>5m` before becoming `stale`, so the upper rungs are exercised by
`waiting`, `ready` and `stale`. That is not a bug, and §2.12 is why it is not the whole
story either.

### 2.12 A tool in flight is not silence (decision, recorded — added by Phase 4)

OQ-4 (c) ages a `working` out because a user interrupt fires no hook, and it accepts in
writing that "**one quiet 15-minute build goes stale mid-work**". That acceptance was right
when the only evidence was a timestamp. It is no longer, because the hook is already told
`tool_name` on `PreToolUse` and `PostToolUse` and therefore knows something the timestamp
cannot express: whether a tool is **outstanding** — started, not yet finished.

So the status records the tool in flight, and **a row with one does not go stale on the
ordinary clock**. A fifteen-minute build reports `◐ working >10m`, which is true, instead of
`◌ stale`, which is false.

**The lifecycle is one sentence, and it has to be, because the writer has no third option.**
`src/status.rs:write` builds a whole `Entry` and renames it over the file, so there is no
"leave this field alone" — every event that writes a status decides the field. Rather than
enumerate ten answers and leave the eleventh event to a guess: **`PreToolUse` sets it, and
every other event clears it.** That is total over §2.3's table by construction, and it stays
total when a row is added to that table.

**The field is only ever consulted on `working`**, which is what makes the simple rule safe.
`waiting` and `ready` are already staleness-exempt (OQ-4 c), so a `Notification` clearing a
tool that is genuinely still running costs nothing — that row is not ageing anyway. The one
case the rule gives up is `elicitation_complete` → `working`, which returns to the ordinary
10-minute clock while an MCP call may still be running; that is exactly today's behaviour,
so it is a non-regression rather than a new hole.

**It is a longer clock, not an exemption.** If an agent is killed mid-tool no `PostToolUse`
ever arrives, and an unbounded exemption would leave that row claiming `working` forever —
trading §2.7's confidently-wrong failure for a slower version of itself. A second threshold,
`OKO_TOOL_STALE_AFTER` (default **45 minutes**, derived in OQ-6), bounds it.

**Parallel tool calls degrade it, safely.** One slot holds one tool, so if Claude Code runs
several at once the first `PostToolUse` clears the field while the others are still running,
and the row falls back to the 10-minute clock. That is this mechanism failing *off* — back
to the behaviour Phase 3 shipped — rather than failing into a wrong answer, which is why one
slot is enough. `rules/claude-status.md` already logs the batching question as unsettled.

**The residual, stated.** Pressing Esc *during* a tool call leaves that tool outstanding, so
such a row claims `working` for up to the longer threshold rather than the shorter one —
strictly worse than today for that case. It is accepted because of when it happens: a human
who has just pressed Esc is at the keyboard and about to type, and the next
`UserPromptSubmit` corrects the row within seconds. The case this hurts is interrupt-then-
walk-away, which is rarer than the quiet build it fixes. Phase 3's gate check 7 **almost
certainly** still passes — it interrupts a turn that has submitted a prompt, and the first
tool call rarely lands inside the one second before the Esc — but that is a timing
likelihood rather than a guarantee, and if a `PreToolUse` does land in that window the check
fails for this reason rather than a real defect.

### 2.13 A stream, not a library (decision, recorded — added by Phase 5)

Oko's rows are useful to something other than Oko. The first consumer is **panex-tui**, the
terminal build of PanEx (`~/dev/main/panex/crates/panex-tui`), which wants to draw them as
cards behind a keyboard shortcut. Both programs are Rust, and `src/lib.rs` already exposes
`iterm` and `status`, so panex-tui *could* depend on the `oko` crate and call
`Watcher::connect` directly — no subprocess, no serialization, no second API client.

**That is rejected, and the reason is a requirement rather than a preference.** The feature is
meant to degrade to nothing: a person running panex-tui without Oko installed should see no
card view and no error. A compile-time dependency is always present, so there would be no
absence to degrade to. Wanting the feature to be optional is what forces a separate process
and a serialized interface; it is not an implementation detail that happened to be chosen.

So the coupling is **one JSON stream, in one direction**, and the whole contract is two facts:
that a binary named `oko` may be on `PATH`, and the shape of the lines it writes. Neither
program links the other. This is deliberately the same shape as §2.3's coupling with Claude
Code — one directory of small files, one direction — and for the same reason: the failure mode
is a consumer that sees nothing, which is visible, rather than one that sees something wrong.

**Two constraints this design gets for free, and both would have been real problems for the
Tauri build of PanEx rather than the terminal one.** panex-tui runs in an iTerm2 pane, so a
child it spawns inherits `TERM_SESSION_ID` and `src/iterm/watch.rs:resolve_own_session` works
unchanged — the stream is scoped to panex-tui's own window, and §1.1's no-cross-window
non-goal is untouched. And that child sits inside iTerm2's process tree, so macOS attributes
its `osascript` call to iTerm2 and no Automation grant is involved (`rules/iterm-api.md`).
A GUI process spawning Oko from outside iTerm2 has neither property, which is why **this phase
is scoped to panex-tui and a card view in the Tauri app is not in it.**

**Two Oko instances in one window are already safe**, which this design needs and did not have
to arrange: §2.10 turns on two instances seeing one `user.okoName` with no sync protocol, and
OQ-4 (b) scopes the status sweep to the whole `ListSessions` response *precisely* so two Okos
do not delete each other's files. A dashboard tab and a panex-tui card view can therefore run
side by side. That fell out of Phases 3 and 4 without this use case in mind.

**What Oko does not do here.** It does not spawn panex-tui, know panex-tui exists, or change
behaviour when one is watching. §1.1's non-goals hold: the stream observes and reports, and
nothing in it lets a consumer act on a session except by reading. §2.6 rejected a side panel
because a split pane lives in one tab and would need one copy per tab; a separate program
reading a stream is not that, so that argument does not reach this.

**CORRECTED 2026-09-02 (Phase 8).** One sentence above describes a thing that no longer
exists: `src/lib.rs` does *not* expose `iterm` and `status`, because there is no library
target at all — panex-tui **could not** depend on the `oko` crate today, and neither could
anyone else (§2.16, OQ-13). **The decision this paragraph records is untouched, and that is
the point of correcting it here rather than striking it**: the argument was that a
compile-time dependency has no absence to degrade to, and Phase 8 agrees with it hard enough
to remove the dependency's *possibility*. What went stale is the premise the argument was
made against, not the argument. Left in place because a reader meeting "could depend on the
`oko` crate" needs to know it is no longer true where they read it.

**CORRECTED 2026-08-17 (Phase 6).** Two sentences above are now misleading, and in opposite
directions — one understates the contract, the other overstates the conclusion.

- **"the whole contract is two facts"** is three. `--version` is the third, and it is not a
  convenience: a `PATH` lookup cannot tell a build that speaks this stream from one that
  predates it, and the older build answers `--follow` by falling through to the dashboard,
  where `ratatui::init()` meets a pipe and panics. See §2.14.
- **"nothing in it lets a consumer act on a session except by reading"** stays true of *the
  stream* — no request channel was added, no reader became a writer — but is now the wrong
  thing to conclude about *Oko*, which a reader stopping here would. A consumer can act, by
  a second short-lived process rather than through this pipe; §2.14 is the argument, and it
  is what preserves the sentence's literal claim rather than contradicting it.

The paragraph is otherwise untouched, and its §1.1 sentence needs no correction for a reason
worth stating: the two commands Phase 6 adds are `↵` and `r`, which the table already did.
No non-goal moved — **on the reading that §1.1's cross-window non-goal is about the view**,
which is the literal one and is the reading OQ-11 declines to settle. If OQ-11 lands the other
way, §1.1 is what changes, and this sentence is what will be wrong.

### 2.14 Acting is a second invocation, not a second direction (decision, recorded — added by Phase 6)

§2.13 gave a consumer rows it can draw and no way to act on what it drew. That held for
exactly as long as nobody drew them. panex-tui's card view (`Ivapo/PanEx#3`) renders one card
per row and then wants what a human looking at the same rows wants — jump to that tab, name
it — and the only answer Oko had was *go to the dashboard tab and press a key*, which asks a
person to leave the view they are in to act on the view they are in.

**Two ways to fix that, and the difference between them is the direction of the pipe.**

1. **Widen the stream.** `--follow`'s stdin is unused; a consumer could write requests into it
   and the writer could act on them.
2. **A second process per action.** The stream stays one-directional; a consumer that wants to
   act spawns `oko --activate <id>` or `oko --set-name <id> [name]`, which connects, does the
   one thing, and exits.

**(2), and the reason is the same requirement that produced §2.13 rather than a new one.**
One-directionality is not an accident of the pipe, it is what makes the failure mode visible:
a stream that only ever writes fails by stopping, which a consumer sees. Give the reader a
way to write back and the interface acquires request/response — correlation, timeouts, and a
failed command that has to be reported *inside* a protocol whose only rule today is "every
non-blank line is a snapshot". §2.13 bought a contract small enough to state in two sentences;
routing commands through it spends that. And the asymmetry is real in the other direction too:
a consumer that only wants to act — a keybinding that jumps to a session it already knows the
id of — would have to open and hold a stream to send one message.

The cost is stated rather than hidden: **every command pays a fresh connection and a fresh
authorization** (`src/iterm/client.rs:Client::connect` → `request_cookie_and_key`, then
`src/iterm/watch.rs:Watcher::connect`'s `list_sessions`, `resolve_own_session`, `rescan` and
its per-session subscriptions), all to send one request and exit. That is cheap for one
keypress and it is now the interface, which is OQ-10.

**Why these two commands and no others.** `--activate` and `--set-name` are `↵` and `r`,
exactly — the same `src/iterm/watch.rs:Cmd` variants the dashboard has sent since Phases 2 and
4, reaching iTerm2 through the same `src/iterm/watch.rs:Watcher::execute`. Nothing new became
possible; a second door opened onto the same two things. **That claim is only true if the two
doors also refuse the same things**, and one of them did not: the dashboard's editor trims its
buffer and maps empty to `Cmd::Rename(_, None)` (`src/ui.rs:on_key_editing`), so no keystroke
can produce a blank name, while `oko --set-name <id> ""` reached exactly the `Some("")` state
§2.10 calls a trap. `parse_command` now trims and maps empty the same way, and the alignment
is part of this phase rather than a later tidy-up — a door that can reach a state the other
cannot is a second interface, not a second door. That is what keeps §1.1's non-goals
literally intact — no prompt is sent, no permission request is answered, nothing is spawned,
killed or resized — and it is the boundary this section draws for later: **a third command is
a new decision, not an extension of this one.** The test is whether the dashboard can already
do it.

**One implementation, because two would drift.** `Watcher::execute` is public for that reason
rather than for convenience: a rename has to write `user.okoName` *and* patch the in-memory row
(`src/iterm/watch.rs:rename`), and a second implementation that forgot the second half would
look like a flaky rename rather than a missing write. An absent name clears, matching
`Cmd::Rename(_, None)` and OQ-5's measured `null`-unsets — `""` would read back as a name and
render blank, with no further rename able to escape it.

**The join is the session id the stream publishes.** `session_id` is already the first field of
every row (`src/follow.rs:row_json`), so the interface a consumer keys its cards on is the
interface it acts through, with nothing to look up in between.

**Presence is not capability, and that is a third fact in §2.13's contract.** "A binary named
`oko` may be on `PATH`" is what a consumer can check; it is not what a consumer needs to know.
A build predating Phase 5 has that name and does not speak the stream — it treats `--follow` as
an unrecognised argument and falls through to the dashboard, where `ratatui::init()` meets a
pipe and panics. What the caller gets is a dead child and an escape sequence, which is
indistinguishable from a bug in itself. So `--version` answers **ahead of every other branch**
(`src/main.rs:run`), before `--follow` and before any connection.

**CORRECTED 2026-09-02 (added with Phase 7, which changes the second half of this).** The
fall-through described above is a fact about builds up to and including Phase 6, and stays
one — §2.14's argument for answering early is untouched, and gate check 2 measured it. What
changes from Phase 7 on is Oko's *own* behaviour: an unrecognised leading flag becomes a
usage line on stderr and a non-zero exit rather than a dashboard (§2.15). So a consumer
probing a **future** Oko meets a clean refusal instead of a panic, which is strictly the
better failure and does not weaken the case for `--version` — a build too old to know
`--version` still falls through, and that is exactly the build the probe exists to catch.
The sentence is left as written because it describes what those builds do.

**How expensive the fall-through is, stated as what was actually measured.** One `--activate`
against a live window costs ~120 ms (Phase 6, check 10); `--version` on the same build returns
in 2–3 ms. The difference — **113–122 ms** — is *everything a command does beyond printing a
version*, which is the `osascript` cookie, the handshake, `list_sessions`,
`resolve_own_session`, `rescan`'s per-session variable fetch and subscriptions, and then the
one request. **That subtraction does not isolate the connection from the rest**, and saying it
does would matter, because OQ-10's first candidate remedy is a path that skips `rescan`.
A stale Oko pays the whole ~110 ms and then panics, which is
why answering early is what makes a consumer's probe bounded — panex-tui bounds it at 300 ms
and caches the result once per process. The consumer-side figure often quoted alongside this,
that an uncached probe took its suite from 6 s to 173 s, is an **aggregate over an unstated
number of spawns** and is evidence that the cost compounds, not evidence about one call; the
number above is the one about a single call.

**What this does not change.** The stream is byte-for-byte what Phase 5 shipped: no new field,
no schema bump, no stdin. §2.13's "degrade to nothing" still holds end to end, and now covers
the commands too — no Oko on `PATH` means no cards *and* no key that does nothing, which is how
panex-tui already spells it. Two Oko instances in one window stay safe for §2.13's reasons,
with one addition this phase leans on: a rename from a one-shot invocation reaches a dashboard
Oko in the same window through `user.okoName`'s variable notification, which is OQ-5's third
measurement. **Phase 5's check 9 already leaned on it** — a rename in the dashboard appearing
in the stream — so what is new is the *direction*, a writer that draws nothing reaching a
reader that draws, and the writer is gone by the time the reader hears about it.

### 2.15 What Oko is called, and what it says it is (decision, recorded — added by Phase 7)

Six phases produced a tool that runs on one machine because that machine built it. `cargo
install --path .` is the only install path the README knows, and every consumer sentence in
§2.13 and §2.14 — "a binary named `oko` may be on `PATH`" — quietly assumes a human who
cloned this repository. Publishing to crates.io is what makes that assumption false, and
three things in the repo are only correct while it holds.

**The name is taken, and the package name is not the binary name.** `oko` on crates.io is an
unrelated project — a home security system, fifteen versions, owned by `piotrpdev`, last
published 2025-04-30. It is a live crate and not a squat, so this is settled rather than
negotiable: **the package is `oko-iterm2`.** The binaries are unaffected, because a package
name and a binary name are different things — an explicit `[[bin]]` per target keeps `oko`,
`oko-hook` and `oko-probe` exactly as they are typed today.

**The library target is a third name, and it is the one place this rename reaches code.**
`Cargo.toml` carries no `[lib]` section, so cargo derives the library's name from the
package's — the rename makes it `oko_iterm2` and every `use oko::…` in the crate stops
compiling: thirteen references across five files (`src/main.rs`, `src/ui.rs`,
`src/follow.rs`, `src/bin/oko-hook.rs` and the probe) — eleven of them real, two being
doc-comment mentions — producing nine `E0433: cannot find module or crate 'oko'` errors and
failing `cargo check --bins` on all three binaries. Measured 2026-09-02 in
a scratch copy, because "the binaries are unaffected" is the kind of claim that is true of
the binaries and false of the build. So the rename is **two** explicit namings, not one:
`[lib] name = "oko"` beside the three `[[bin]]` entries. **This does not settle OQ-13 by the
back door** — naming the target is what keeps the crate compiling under any of that
question's three answers, and whether the lib is *published with a public surface* is what
stays open. The alternative, rewriting thirteen imports to `oko_iterm2::`, is a larger diff
that decides exactly as little. One consequence to state rather than discover: a downstream
depending on both this crate and crates.io's `oko` would have two libs called `oko` and would
rename one at the dependency line — a cost borne by nobody today, and one more reason OQ-13's
third answer looks like the one it lands on.

`oko-iterm2` is preferred over
`okoterm` or `oko-tui` for the reason the name has to do work it never did before: a
stranger finds this by searching for `iterm2`, not for `oko`, which is a word that means
nothing to them. **What a human types stays `oko`**; what `cargo install` takes is the part
that changed, and it is one line in a README.

**`probe` cannot ship as `probe`.** It was named in Phase 1 as a spike on one machine, and
that name was free because nothing else on that machine wanted it. `cargo install` puts it
in a stranger's `~/.cargo/bin`, where a binary called `probe` is a collision waiting to
happen and is unattributable to Oko when it happens. It becomes **`oko-probe`**, which is
the same rule `oko-hook` already follows. This is the one place Phase 7 changes something a
human types, and it is renamed rather than dropped: §4's Phase 6 gate is built out of it,
and a diagnostic you cannot run is how a gate check becomes unfalsifiable.

**The licence field describes the source and the tarball is not the source.** `cargo package
--list` puts `proto/api.proto` inside the published artifact, and that file is GPL-2.0 and
vendored verbatim (`proto/NOTICE.md`). `license = "MIT"` was true of everything Oko wrote and
was never a claim about what shipping would distribute, because until now nothing shipped.
**The declaration becomes `MIT AND GPL-2.0`**, which is the SPDX expression for what the
tarball actually contains rather than a choice between the two: Oko's source under MIT, the
vendored schema under GPL-2.0. The consequence is stated rather than buried — **anyone taking
a library dependency on this crate takes the GPL-2.0 obligation with it**, which is a cost
this section pays deliberately and which OQ-13 is about.

**Two alternatives, and why neither wins.**

1. **Trim `api.proto` to the messages Oko uses and stay MIT.** Oko touches about fifteen of
   the file's 123 messages and enums, so the trim is bounded, but the envelope oneofs
   (`ClientOriginatedMessage`, `ServerOriginatedMessage`) must keep their tags to stay on the
   wire, and every field number that survives came from the GPL-2.0 file. That reduces the
   volume copied without clearly changing what was copied, which is the wrong trade for a
   phase whose whole job is to stop misdescribing the artifact. **It is also a rewrite of the
   one file `rules/iterm-api.md` treats as the fixed point**, and §2.1 pinned it by commit and
   hash precisely so a schema change would be a visible diff — trimming it makes every future
   iTerm2 diff unreadable against a pinned upstream.
2. **Declare the whole thing GPL-2.0.** Simplest to defend and gives away more than intended:
   it would relicense 3,500 lines Oko wrote to describe a 49 KB file it vendored.

**`--licenses` is that decision in the product, and it is the only reason the flag exists.**
`LICENSE` and `proto/NOTICE.md` are both in the tarball and neither is anywhere a person who
typed `cargo install oko-iterm2` will ever look — `cargo` unpacks to a registry cache and puts
a binary on `PATH`, and the two files stay in the cache. So the licence facts, which this
section has just spent a page getting right, would be *less* reachable after publishing than
they are in a clone. `oko --licenses` prints Oko's MIT line and the `api.proto` notice —
project, commit, hash and GPL-2.0 — and is the whole path by which an installed Oko can answer
"what did I just install". It is deliberately **not** a dependency-licence dump: `cargo
install` builds from source and the manifest already names every dependency, so a generated
list of forty transitive crates would bury the one fact that is genuinely surprising.

**`--help` finishes what `--version` started.** §2.14 established that answering ahead of
`Watcher::connect` is what keeps a consumer's probe bounded, and fixed exactly one flag.
`oko --help` today builds a `Watcher`, opens the alternate screen and draws the dashboard —
and so does `oko --hlep`, and `oko --licenses` before this phase adds it. That is tolerable
for a tool whose only users clone it and read `src/main.rs`; it is the **first thing a
stranger types**, and answering it with a full-screen takeover of their terminal is the
worst first contact this tool could arrange. So: **`--help`/`-h` and `--licenses` join
`--version` in the early block, and an unrecognised leading `--flag` becomes a usage line on
stderr with a non-zero exit** rather than a dashboard. The last clause is the one that
changes shipped behaviour, and §2.14 carries a dated note saying so.

**The rule that keeps this from growing a dependency.** §2.14 said parsing is a scan for the
first recognised flag and that the phase adds no argument parser. That still holds and is now
load-bearing rather than incidental: `clap` would bring a derive macro, a builder API and a
help format Oko does not control, to serve six flags whose entire grammar is "a flag, and
sometimes one or two operands". `src/main.rs:parse_command` stays a hand-written scan, and
the help text stays a string literal — which also means the help text and the README can
disagree, so the gate checks them against each other rather than trusting either.

**What publishing does not change.** No schema bump — `--follow`'s header is
`{"oko":"<version>","schema":1}` and Phase 7 touches neither field's meaning (OQ-14 is about
which version string that becomes, not about the schema). No new capability: §1.1's non-goals
are untouched, the dashboard draws exactly what Phase 6 left, and nothing here is visible in
Oko's own table. **Oko stays macOS-only and stays honest about it** — `src/iterm/client.rs`
shells to `/usr/bin/osascript` and reads `~/Library/Application Support`, so the crate builds
on Linux and cannot work there. That is a `README` and metadata problem, not a code one, and
it is the second thing a stranger needs to learn before the first `cargo install`.

### 2.16 The binaries are the product (decision, recorded — added by Phase 8)

§2.13 turned down a library *for consumers* — "a stream, not a library" — on the argument
that a stream degrades to nothing and a linked dependency cannot. Phase 7 then published a
crate that ships one anyway, because `src/lib.rs` exists and `cargo` publishes what the
package contains. **The same argument reaches the distribution, and OQ-13 is where it was
parked.** It is resolved: the published crate exposes no library surface, and the binaries
are the whole product.

**Two costs were never accepted and would land on a stranger.** The licence: a binary user
takes GPL-2.0 code onto their disk and runs it, which distributes nothing, while a crate
*depending* on `oko-iterm2` links the generated schema into its own artifact — so §2.15's
obligation falls on someone who wrote `oko-iterm2 = "0.2"` and read a one-line description.
And semver: `Watcher::execute` went public in Phase 6 for one reason (§2.14, "two would
drift") and `Client` has been reshaped in three phases. Nothing has ever promised that
surface is stable, and publishing it is how such a promise gets made by accident.

**Removing `pub` is not the mechanism, and this is the fact that makes Phase 8 a restructure
rather than an edit.** A binary target consumes its own package's lib as an *external
crate*, so `oko::iterm` and `oko::status` are public **because all three binaries require
them to be** — eleven `use oko::…` sites across five files. Delete the `pub` and nothing
compiles. The surface is not an oversight to be tightened; it is load-bearing for the build
exactly as it stands.

So the lib target goes, and the shared modules are included by each binary instead. **The
price is not "three compilations" and the shared code is not 1,784 lines** — that figure
counted `src/lib.rs`, which this phase deletes and which is therefore compiled zero times.
Measured: `src/iterm/` is 1,106 lines and `src/status.rs` is 668, and **each binary takes
only what it needs** — `oko` and `oko-probe` both, `oko-hook` only `status`. So 4,216 lines
compile where 1,774 did, which is **2,442 extra**, not 3,548.

`src/iterm/watch.rs` reaches `crate::status`, and that path keeps resolving inside a binary
crate that declares both modules at its root, so the coupling survives the move untouched —
**and it is why `oko-probe` declares `status` despite never naming it**: the module it does
want depends on it. That is the one place "declare what you use" is not readable off the
`use` lines.

**This is not §6.1 step 1's "removes or contradicts shipped work", though it removes a line
Phase 7 shipped.** `[lib] name = "oko"` was added for one reason — the package rename would
otherwise have broken eleven imports — and §2.15 said in the same breath that naming the
target *"does not settle OQ-13 by the back door"*, with Phase 7's scope parking the question
as "raised by this phase and not settled in it". A deferred decision arriving is not a
reversal, which is what makes this a phase rather than a `## 0.` closing note.

**The rejected alternative is the one that looks cheaper and is the reason this is written
down.** Marking both modules `#[doc(hidden)]` and documenting no semver promise costs one
attribute and no restructure — and it is OQ-13's second answer, which that question already
called *the weakest of the three, because a doc comment is not what `cargo update` reads*.
The API would still be there, still linkable, still carrying the GPL-2.0 obligation to
anyone who found it. It buys the appearance of the decision and none of it.

**What this does not change.** No behaviour, for anyone: the dashboard, the stream and the
three commands are byte-for-byte what Phase 7 shipped, and §1.1's non-goals are untouched.
Nothing about the *repository* changes either — a contributor still reads one client in one
place. What changes is what `cargo package` contains, which is the whole point and is why
Phase 7 refused to bundle it (its gate would have measured two things at once).

### 2.17 What a Helix tab has open (decision, recorded — added by Phase 9)

A plain row reports a directory and a job name (§2.2), and for an editor the job name is the
least informative word on the row: three tabs running Helix read `hx`, `hx`, `hx`. What tells
them apart is the file each one has open, and that is the one thing a human glancing at the
row wants from it. **This is §2.10's argument one column over** — `where` tells rows apart
only when their directories differ, and several editors in one repository are exactly when
they do not.

**Nothing structured carries that file, and each candidate was measured rather than
assumed** — 2026-09-17, Helix 25.07.1, iTerm2 API protocol 1.18, against a live
`hx …/main.py` pane in a background tab:

1. **A window title.** Helix sets none. Run in a pty for four seconds it wrote zero OSC 0, 1
   or 2 sequences, and its editor configuration has no title key — not in the 25.07.1
   binary's key list, not in the upstream `master` documentation. It is an open upstream
   request (`helix-editor/helix#2436`; `#2887` asks the same thing and was closed as its
   duplicate).
2. **iTerm2's own variables.** `commandLine` read `hx /Users/…/main.py`, and
   `terminalWindowName` read `hx '/Users/…/main.py'` — the shell's pre-exec title, not
   Helix's. **Both are the launch arguments and stay them**: `hx .`, `:open`, the file
   picker, `gf` and a buffer switch all change what is open and change neither. A row built
   on them is right until the first file Helix opens by itself and confidently wrong for the
   rest of the session — §2.7's failure, with no staleness rule to catch it.
3. **An open file descriptor.** `lsof` on the Helix process showed one regular file,
   `~/.cache/helix/helix.log`. Helix reads a file and closes it.
4. **A hook.** Helix 25.07.1 has no event hooks and no plugin system, so there is nothing to
   register an `oko-hook` equivalent with.

What remains is the screen. A `GetBufferRequest` on that pane returned its 44 rows, and row 42
read ` NOR   dev/labs/claude-certified-architect/main.py … 1 sel  10:1`.

**Why this does not reopen §2.7.** §2.7 rejected reading the screen for *status*, on two
grounds, and neither reaches this. There a structured source existed — hooks — and the screen
would have been a worse copy of it; here nothing structured exists at all. And there the
value read was the product's call to action: a wrong `waiting` sends a human to the wrong tab
and is trusted because it is what the dashboard is for. A file name is context. **§2.7's
principle is the one this design is built to keep rather than argue around**: the failure
mode must be a value that stops updating, not one that lies. So a row gets a file only from a
line matching Helix's status-line shape in full. Anything else — a customised status line, an
overlay covering it, a screen mid-redraw — yields no new value, and a row that has never
matched reads plain `hx`, exactly as it does today.

**The line is found by where it starts, not by where the cursor is.** Helix draws one status
line per view, and only the focused view's carries a mode name — for an unfocused view
`render_mode` writes five blanks (helix-term, `ui/statusline.rs`, tag `25.07.1`). That alone
does not identify it, because **a file's own text can look exactly like a status line, and in
this repository one does**: this section quotes ` NOR   dev/…/main.py … 1 sel  10:1`, so
editing this spec in Helix puts a counterfeit on the screen. What separates them is the left
edge — Helix draws buffer text after a gutter, five elements wide by default, and a status
line at its view's own first column. So: **a status line is a row where a space-padded `NOR`,
`INS` or `SEL` begins at column 0, or in the cell after a split separator (`│`), with a
`line:col` position later in that same piece of the row. Exactly one such piece on the screen
is the focused view's status line; zero or several are no answer.** The file name is what
follows the mode name and the spinner's reserved cell, up to the read-only or modification
indicator or the first run of two spaces.

**That rule was measured against a real Helix rather than reasoned about** — 2026-09-17, a
scratch iTerm2 window driven through the API — and answers correctly in **12 states**: a
single view with a counterfeit line above the cursor, then below it, then under it (3);
a vertical split focused either side (2); three views; a path containing a space; a read-only
file; `[scratch]`; `[+]` in insert mode; an open command line with its completion menu; an
open file picker. **Two rules
that look right on paper were measured and failed, and both are recorded so they are not
re-proposed.** Anchoring on the terminal cursor — *the first status line below it* — takes the
counterfeit whenever one sits between the cursor and the real line; its coordinates are a
second trap, since `GetBufferResponse.cursor` is in buffer rows rather than screen rows and
must be offset by `windowed_coord_range`'s start, which is what made the first implementation
of that rule find nothing at all in every state. Anchoring on style — the status line's
background — dies on **this machine's own theme**: under `everblush` every cell of the screen
reports `#141b1e`, status line and buffer alike, while `default` and `base16_default` do
differ. A rule that works under two themes and silently fails under the user's is worse than
one that never had the anchor.

**Indexing the row's text from the left is the same as counting screen columns here, and
only here.** `LineContents.text` drops uninitialized cells and gives a combining mark or a
wide character its own code points, so in general a column is `code_points_per_cell`'s job
rather than a string offset. Helix paints every cell of every row it draws, so a Helix pane
has no uninitialized cell for the text to close up — which is what makes a left-edge test
safe on it — and everything the rule reads is single-width and non-combining (`NOR`, the
`│` separator at U+2502, digits, spaces), sitting to the *left* of any path a wide character
could appear in. A pane this is not true of is not a
Helix pane, and it fails to match rather than matching wrongly.

**What it costs, and why it is not the polling OQ-3 ruled out.** `NOTIFY_ON_SCREEN_UPDATE`
takes a session id; Oko subscribes a session to it **only while that session's `jobName` is
`hx`**, and cancels when the job changes. The notification carries the session id and nothing
else, so it cannot say what changed, and a read is a `GetBufferRequest` round trip on the
watcher thread — the thread that also serves `↵`. One read per notification would be one
round trip per keystroke. So reads are shaped:

- a session is **read once, after its screen has been quiet for 250 ms** (OQ-16);
- **or 2 seconds after its first unread update**, whichever comes first, so a screen that
  never goes quiet — a key held down, a language server starting — is still read;
- **an idle Helix costs nothing**: no updates, so no reads.

Nothing is requested on a timer. The window is measured on the watcher's own wake-ups, which
come at every notification and at most `src/iterm/watch.rs:IDLE_TICK` apart when none
arrives, so a window shorter than 100 ms could not be honoured. **250 ms is derived in
OQ-16** and every number under it was measured: an idle Helix sends nothing at all, one
keystroke is exactly one update, a held key delivers them 15–49 ms apart, and a language
server starting bursts at 11–17 ms. The window sits above every one of those gaps and below
the pause between two keystrokes, so ordinary typing costs one read per pause and a burst
costs one read per 2 seconds. An update also does not imply the text changed — two arrived
550 ms apart over screen text that hashed identically — which is one more reason a read per
notification is the wrong shape. Background panes need no special case: the file changes
only when a human acts in that pane, so the updates that matter arrive while it is in front,
and reading a pane from the background works (measured above).

**Only the dashboard reads.** `src/iterm/watch.rs:Watcher::connect` is shared by the
dashboard, `--follow` and both one-shot commands (`src/main.rs:run`). `--follow` does not
publish the file, so its reads would be pure cost, and a one-shot command would pay a
subscription round trip per Helix pane to send one request and exit. Tracking is switched on
by the dashboard's branch alone.

**What the row shows: the file's base name, in the process cell** — `hx main.py`. The status
line's path is relative to Helix's working directory, which need not be the row's `path`, so
showing it would be a second `where` rooted somewhere else; the base name answers "which file"
and nothing more. `[scratch]` is no file, and the row reads `hx`. The process column keeps its
width, so a long name is cut the way `jobName` already is. A row carrying a Claude status is
untouched — its cell reads `claude`, and its job is never `hx`.

**Three things this deliberately does not do.**

- **Publish the file on `--follow`.** A field is `schema: 2` and a phase of its own, by
  OQ-12's reasoning, and no consumer has asked. `src/follow.rs:row_json` does not change, so a
  file switch builds a snapshot whose serialized line matches the last one sent, and the
  stream suppresses it.
- **Generalise to editors.** It is a job named exactly `hx`. An editor that sets a title —
  Neovim's `title` option — would offer a structured source, which is a different decision,
  and nobody has asked for one.
- **Show `[+]`**, though the same line carries it. The ask was *which file*; an
  unsaved-changes marker is a second signal with its own questions.

**The cost, stated.** This rests on Helix's default status line. A user who moves or removes
its mode or position elements, or renames the modes, gets `hx` and no file — absent, not
wrong. **`[editor.statusline]` is untouched in `~/.config/helix/config.toml` on this
machine**, which is the part that matters; that file does set a theme, soft wrap and
keymaps, and none of those reach this. Turning gutters off costs the same way rather than
worse: buffer text then starts at column 0 too, so a counterfeit line becomes a second
candidate and the rule answers nothing while it is on screen. A Helix release that reshapes
the line lands the same way, and that is §2.7's version-less-UI risk, taken here because its
failure is absence and because the parser's fixtures, captured from a real Helix, are where a
reshaped line shows up first.

**CORRECTED 2026-09-19 (Phase 10, which retires two of this section's claims).** Two things
above are false where they stand, and §2.18 is the argument for both.

- **"Only the dashboard reads"** is now the dashboard *and* `--follow`.
  `src/iterm/watch.rs:Watcher::track_helix` is called from the stream's branch too, because that
  paragraph rested on a premise this phase removes: reads were pure cost for the stream *because
  the stream published nothing*. **The rest of the paragraph is untouched and still the rule** —
  neither one-shot command subscribes a screen, for exactly the reason given there.
- **The first of the "three things this deliberately does not do"** — publish the file on
  `--follow` — is the thing Phase 10 does, on the trigger that bullet itself named: no consumer
  had asked, and one has. It is a new key under `schema: 1` rather than the `schema: 2` the
  bullet predicted, which is §2.18's crux rather than a detail of it, and the sentence about a
  file switch serializing to the line already sent goes with it — such a switch is now a line.

Both are left as written because they record what Phase 9 shipped and why, and a reader meeting
them needs to know which half survived. The other two bullets of that list — no `[+]`, and no
editor but `hx` — are unmoved, and Phase 10 inherits them rather than re-arguing them.

### 2.18 The file on the stream, and what a key costs a consumer (decision, recorded — added by Phase 10)

§2.17 declined to publish the Helix file on `--follow`, in one sentence with one reason: "a
field is `schema: 2` and a phase of its own, by OQ-12's reasoning, and **no consumer has
asked**." One has now. panex-tui draws a card per row (§2.14, `Ivapo/PanEx#3`) and its author
opened Oko's dashboard expecting the file there too — which is the same trigger Phase 6 had,
a consumer meeting the edge of what the stream carries, and the same answer: the stream grows
when someone wants what it withholds, not before.

**So `--follow` publishes the file, and the whole of this phase is what that costs.**

**The schema is the crux, and the two options are not symmetric.** OQ-9's contract is strict:
a consumer meeting a `schema` it does not recognise "renders **nothing** and says so, rather
than draw the fields it recognises". Read against that:

- **`schema: 2`** is the by-the-book answer and it **breaks the consumer this phase is for**.
  panex-tui checks the header and refuses a schema it does not know — `crates/panex-tui/src/oko.rs`
  says so in as many words, "oko speaks stream schema N; this build draws M". So the release
  that adds the file *blanks the existing card view* until panex-tui ships its half, and it
  blanks it for every other consumer too, to add one optional key.
- **A new key under `schema: 1`** is invisible to a consumer that does not know it.
  **Measured rather than assumed**: panex-tui's `Row` is a plain `serde` struct with **no
  `deny_unknown_fields`** — the attribute appears nowhere in that crate — so an unknown key is
  dropped on the floor and the card view goes on drawing. Its own test fixture already proves
  it: the captured snapshot carries a `claude` key the struct does not declare, and its suite
  passes. (Most of its optional fields carry `#[serde(default)]`; `name` does not, which
  changes nothing here — the conclusion rests on the absent attribute, not on the present
  ones.)

**The second, and the argument is about what `schema` is for rather than about convenience.**
`schema` names *what a consumer must understand in order to draw a row*. A key it can ignore
does not change that, and the schema already forces a consumer to tolerate absence: `claude`
and `job` are mutually exclusive, so half the keys of any given row are missing by design and
every consumer is already written for it. **What a bump would communicate here is "stop
drawing", which is the opposite of what is true.** So `schema: 2` is reserved for a change
that makes an old reader *wrong* — a field renamed, a meaning moved, a row shape changed —
and this is not one.

**The cost of that choice, stated rather than hidden: `schema: 1` stops being one thing.** A
consumer written against schema 1 today and one written tomorrow see different lines, and the
only discriminator is the header's version string, which OQ-14 settled as naming the build.
That is a real loss of precision and it is accepted because the alternative spends a working
card view to buy it.

**The key is absent, not null, and it is absent for three different rows.** `file` appears
only on a row whose job is `hx` and whose screen has been read into a file name, exactly as
`job` appears only on a row without a status. A row that is not Helix carries no `file`; a
Helix row whose status line has never matched carries none either, **and a consumer can tell
those two apart without a new field** — the first has no `job: "hx"` and the second does,
which is the same absence the dashboard draws as plain `hx`.

**`--follow` has to start reading, and that retires §2.17's "only the dashboard reads".** That
sentence rested on a premise this phase removes: reads were pure cost for the stream *because
the stream published nothing*. `src/iterm/watch.rs:Watcher::track_helix` is called from the
stream's branch too — **and from neither one-shot command**, which keeps the rest of that
section's argument intact: `oko --activate` would still pay a subscription per Helix pane to
send one request and exit, and it still refuses to.

**Two watchers in one window now read the same panes.** A dashboard and a `--follow` both
subscribe every Helix session and both take their own reads, so the round trips double. That
is cost and not incorrectness, and each one's reads stay bounded by its own 250 ms window and
2 s ceiling — but **§2.13's "two instances are safe" does not reach this case and is not being
leaned on**: that argument is about `user.okoName` and the status sweep, and **nothing has
measured two clients each holding a per-session `NOTIFY_ON_SCREEN_UPDATE` subscription.**
iTerm2 fanning that out to both is an assumption until the gate runs, which is why **check 2**
is that measurement as well as a feature check: a fan-out serving one client only still passes
check 1, whose read is scheduled by the `jobName` notification rather than by a screen update,
and fails check 2, where every read after the first is.

**What the stream loses is its silence about editing.** §2.17 leaned on the file *not* being
published: a file switch built a snapshot whose serialized line matched the last one sent, so
the stream stayed quiet through a whole editing session. Now a file switch is a line, which is
the point, and the bound is the read schedule rather than the typing: at most one line per
250 ms of quiet and, inside a burst, one per 2 s. A human moving between files a dozen times a
minute costs a dozen lines; §2.11's "a handful of times a day" was never a promise about panes
that are being edited.

**Three things this deliberately does not do**, inheriting §2.17's boundaries rather than
re-arguing them: no `[+]`, no path — the base name and nothing else — and no editor but `hx`.

**CORRECTED 2026-09-21 (Phase 11, which narrows the last of these for the stream).** "No
editor but `hx`" still holds for what §2.17 reads off a screen, and nothing here reads another
editor's. **But the stream now carries `file` for a second job**: §2.19 derives an mdview row's
file from its `commandLine`, and `src/follow.rs:row_json` publishes it on a row whose job is
`hx` **or** `mdview`, asking the same predicate the table asks. This section's argument carries
over unchanged — a key an old consumer ignores does not make it wrong, so `schema` stays 1 —
and its condition is still the job, never `file` being set.

### 2.19 What an mdview tab has open (decision, recorded — added by Phase 11)

mdview is a terminal markdown reader — the crate `mdview-tui`, by this project's author, 0.6.0
installed on this machine — and every tab running it reads `mdview`. **That is §2.17's argument
once more**: the word on the row is the same for every such tab, and the file each has open is
what tells them apart. The author asked for it on 2026-09-20, after seeing the Helix file on
the dashboard and on panex-tui's cards.

**What makes this a different decision from §2.17 is one fact about mdview: it holds one file
for its whole life.** Its argument parser takes exactly one operand, refuses a second, and
refuses anything beginning with `-` except its own three flags, each of which prints and exits.
Nothing inside it opens another file — a link renders as text, an image goes to the system's
`open`, and `r` rereads the same path. **So the launch arguments are the open file.** §2.17
measured `commandLine` and rejected it because Helix moves off its launch arguments — `:open`,
the picker, `gf` — which is a fact about Helix and not about `commandLine`. The screen is not
read: no screen subscription, no read of a pane's rows, no parser of a user interface. **§2.7
is not reopened, because the source is structured** — iTerm2's own record of the process's
arguments.

**Measured rather than assumed** — 2026-09-20, iTerm2 3.7.2, a scratch window driven over
AppleScript that polled both variables between keystrokes:

| launched as | `commandLine` read |
|---|---|
| `mdview plain.md` | `mdview plain.md` |
| `mdview ../mdv/plain.md` | `mdview ../mdv/plain.md` |
| `mdview ./-dash.md` | `mdview ./-dash.md` |
| `mdview 'with space.md'` | `mdview "with space.md"` |
| `mdview 'sub dir/nested.md'` | `mdview "sub dir/nested.md"` |
| `mdview 'two  spaces.md'` | `mdview "two  spaces.md"` |
| `mdview 'star*.md'` | `mdview "star*.md"` |
| `mdview "it's.md"` | `mdview "it's.md"` |
| `mdview 'q"uote.md'` | `mdview 'q"uote.md'` |
| `mdview 'back\slash.md'` | `mdview 'back\slash.md'` |
| `mdview 'd$x.md'` | `mdview 'd$x.md'` |
| `~/.cargo/bin/mdview plain.md` | `mdview plain.md` |
| `./mdv-link plain.md`, a symlink to it | `mdv-link plain.md` |
| `(exec -a fakename mdview plain.md)` | `fakename plain.md` |

`jobName` read `mdview` in every row, the last two included. Four facts come out of that, and
the fourth is the one the mechanism is built around:

1. **`commandLine` is argv with quotes added, not argv joined raw.** An argument carrying
   whitespace, `'` or `*` is double-quoted; one carrying `"`, `\` or `$` is single-quoted; one
   carrying none is bare. What iTerm2 writes for an argument needing both kinds of quote is
   unmeasured, and the parser below is built so that it does not need to know.
2. **Its first word is argv[0]'s base name, which `jobName` is not.** A full path reads
   `mdview`; a symlink and `exec -a` read their own names over a `jobName` of `mdview`.
3. **`commandLine` moves no later than `jobName`.** Across eighteen launches it read the new
   command before `jobName` read `mdview` in twelve — 33–50 ms earlier where the poll was
   timed — and in the same sample in the other six, never after; at quit it read `-zsh` while
   `jobName` still read `mdview`. The poll reads the two
   one after the other, so what it shows is "no later", not "strictly first".
4. **`jobName` does not leave `mdview` between two mdviews run back to back.**
   `for f in plain.md 'with space.md' plain.md; do mdview "$f"; done` and
   `mdview plain.md && mdview 'with space.md'` both went from one mdview to the next with a new
   `jobPid` and a new `commandLine` and **no change of `jobName` at all**. So a design that
   reads `commandLine` when `jobName` becomes `mdview` shows the loop's first file for the rest
   of the loop — §2.17's failure, reached by another road. `commandLine` moved on every file.

**So `commandLine` is subscribed rather than read at the transition.** The first time a
session's job is `mdview`, Oko subscribes that session's `commandLine` and **then** reads it
once, in that order so nothing between them is lost; from then on its notifications keep the
value current, which is what serves the loop. The subscription is attempted once per session and
never cancelled, as `rescan`'s are: a pane that ran mdview and went back to a shell sends a
notification per command it runs, which matches no mdview row and costs no round trip. **A
session that never runs mdview is never subscribed.** Whether iTerm2 sends
`NOTIFY_ON_VARIABLE_CHANGE` for `commandLine` at all is OQ-17: everything above was measured by
polling, not by subscription. **A refused subscribe keeps nothing**: the one read is not
stored, so that pane reads plain `mdview` for the watcher's life. Storing it would hold the
pane's first file in a map no notification ever updates, and the next mdview in that pane
would be derived from it — the one way this design could otherwise name a wrong file.

**The value is held off the row**, in a map on the watcher from session to command line. `Row`
is what `emit_if_changed` compares, and a command line on it would make every command in a
subscribed pane an emission; only the `file` derived from it crosses onto the row. **And the
map is kept for every subscribed session, whether or not it has a row.** A session leaves Oko's
rows while it stays subscribed — its tab dragged to another window, Oko's own tab dragged, the
session buried — and `src/iterm/watch.rs:Watcher::apply` answers a variable change for a
session with no row by returning before any variable is looked at. A command line dropped
there would be stale when the session came back: it left on `a.md`, `mdview b.md` ran
elsewhere, and on return the row reads `mdview a.md`. So a `commandLine` notification is stored
**before** the row is looked up, and only then acted on.

**`file` is a function of `jobName` and `commandLine` and of nothing else**, derived again
whenever either changes: a job of `mdview` gets the parser's answer; a job that is neither
`mdview` nor `hx` gets none. **Two answers, not Helix's three.** Helix's "leave it as it was"
exists because a screen can be covered for a moment; a command line cannot be, so one that does
not parse is no file, and a previous value is never kept. Any transient — a `-zsh` sampled
between two files of a loop, a moment in which mdview's `open` child holds the foreground —
therefore shows as a moment of plain `mdview`, never as the wrong name, and converges on the
next notification. **One such moment is routine rather than rare**: `jobName`'s notification
is delivered ahead of `commandLine`'s (OQ-17), so every start after a pane's first shows one
pass of plain `mdview` before the name.

**And `file` never outlives the job that named it.** Today `src/iterm/watch.rs:Watcher`
clears `file` only when a job stops being `hx`, which was complete while one job could set it.
With two, a pane can go from one to the other directly — fact 4 says `jobName` can skip the
shell between two programs — and a Helix row that inherits mdview's file keeps it until a
status line is read, **for good if none ever is**. So a `jobName` change clears `file` before
the new job's mechanism runs. **Measured in this phase's review round, not inferred from fact
4** — 2026-09-20, `oko-probe watch` over a scratch window: `mdview plain.md; hx b.md` went
`mdview` → `hx` with no `zsh` between in **3 of 3** runs, and `hx b.md; mdview plain.md` went
`hx` → `mdview` in **2 of 2**.

**"A change" means the value moved, and nothing else does.** A `jobName` notification whose
value equals the one held, and `rescan`'s call for a row it is merely confirming, are not job
changes and clear nothing. The distinction matters for Helix more than for mdview: an mdview
row cleared by mistake is derived again from the map in the same pass, but a Helix session
already in the screen subscriptions gets no `Due::AtOnce`, so a Helix row cleared on a layout
change stays blank until its screen next updates — which an idle Helix never does. That is
Phase 9's check 7 defect, and this is the restructure that could bring it back.

**The parser answers only from a command line it can read exactly.** A pure function from the
string to a base name or nothing:

- **It begins with the literal `mdview `** — argv[0]'s base name is `mdview`, and one space
  follows. A symlink or an `exec -a` name answers nothing: argv[0] may itself contain a space,
  and only this spelling marks where it ends.
- **What follows is exactly one argument, in one of three shapes**: bare, containing no
  whitespace, no quote and no `\`, `$` or backtick; double-quoted, with no `"`, `\`, `$` or
  backtick inside; or single-quoted, with no `'` inside. **In each shape the text is argv
  verbatim, because no escape is admitted anywhere.** Anything else — a second argument, or
  whatever escape iTerm2 uses for an argument that needs both quotes — answers nothing, rather
  than a name un-escaped by a rule nobody measured.
- **It does not begin with `-`**. mdview exits on every such argument, so a live one never holds
  it, and a `mdview --help` caught mid-exit must not read as a file called `--help`.
- **It contains no control character.** A tab is a legal file-name byte and iTerm2 double-quotes
  one faithfully, but no table cell can draw it and the stream would carry it raw.
- **The answer is what follows the last `/`**, and an empty one is nothing.

**What the row shows: `mdview <file>` in the process cell**, as Helix's is `hx <file>`. The
column keeps its 17 cells, so `mdview ` spends seven and a name over ten is cut —
`mdview introducti`. That is the cost §2.17 accepted for `hx`, larger here, and stated rather
than fixed: widening the column is a decision about the table and would reach every row.

**The stream carries it**: `file` on a row whose job is `mdview`, under `schema: 1`, by §2.18's
argument unchanged — a key an old consumer ignores does not make it wrong. The condition in
`src/follow.rs:row_json` becomes "the job is one Oko reads a file for", `hx` or `mdview`, and
**still never "`file` is set"**. The installed panex-tui fills its file slot only on its `hx`
arm and draws any other job by name, so an mdview card reads `mdview` exactly as it did; showing
the file there is panex-tui's change to make.

**The switch is renamed, and not widened.** `track_helix` turns on the one mechanism that has
somewhere to put a file, and its own documentation gives that as the reason: the dashboard and
`--follow` call it because "two of them have somewhere to put the file". A method named for
Helix that also subscribes mdview's command line would be the name lying, so it becomes
`track_files`, and the field `tracking_files`. **Neither one-shot command calls it**, for §2.17's
reason: `oko --activate` would subscribe the command line of every mdview pane in order to
send one request. The citations of `track_helix` in §2.17, §2.18 and Phases 9–10 are left as
written — they are pointers, which the methodology's §6.1 leaves to `rules/`, and they record
what those phases shipped.

**The coupling this rests on is mdview's behaviour, and it is stated in both repositories.**
The day mdview can open a second file without exiting — following a link to another `.md` is
the natural feature — this section is wrong in exactly the way §2.17 said `commandLine` is wrong
for Helix: right until the first switch and confidently wrong after it, with no rule here able
to notice. **The remedy then is for mdview to say which file it has open** — an iTerm2 user
variable set by an escape sequence, which Oko would read as it reads `user.okoName` — and not to
read its screen. So mdview's own `CLAUDE.md` carries one sentence naming the constraint and
pointing here, because a change there is the only thing that can break this and nothing on this
side can see it happen.

**Four things this deliberately does not do.** No scroll position and no path — the base name
and nothing else. No change to mdview's code: this works with every mdview ever published,
because the source is iTerm2's rather than mdview's. No other pager or viewer: `less` can
`:e` another file and `glow` has a file browser, so "one file for life" is a fact to measure per
program and not a property of readers. And nothing for mdview reached through a symlink or run
over `ssh`: the first answers nothing by the parser's first rule, the second has job `ssh`.

### 2.20 Ready is not idle: work left running in the background (decision, recorded — added by Phase 12)

§2.3 writes `ready` on `Stop`, and its table glosses that as "the turn finished; ready for the
next prompt". **The two halves of that gloss have come apart.** Claude Code can now end a turn
while work the turn started goes on running — a Bash command run with `run_in_background`, a
`Monitor`, a background subagent — and when that work finishes, Claude Code wakes the agent
without a human typing anything. A row in that state reads `○ ready`, the same as a session
nobody has touched in hours, and the author reported on 2026-10-18 that it reads as a lie: an
agent with a build or a monitor still running is not one a human can treat as done. The words
are the author's: "**some sessions show 'ready' but in reality they are still running a shell or
a monitor**".

**The fact that makes this buildable is that `Stop` is told.** Claude Code's hooks reference
(`code.claude.com/docs/en/hooks`, "Stop input", read 2026-10-18 against Claude Code 2.1.303)
documents a `background_tasks` array on `Stop`'s input: one entry per background task, each
with an `id`, a `type` — `shell`, `subagent`, `monitor`, `workflow`, `teammate`, a cloud
session, an MCP task — a `status` and a `description`. **No event this hook registers carries it, and none fires
for a background shell or `Monitor` starting or finishing.** The reference's other near
misses are each narrower or unregistered: `SubagentStart` and `SubagentStop`, the second also
carrying `background_tasks` but firing for subagents alone; `PostToolUse` on `Agent`, whose
`tool_response` says `async_launched`; and `Notification`'s `agent_completed`, which fires
only while agent view is open. So the one place to learn this is the one place
`ready` is already decided, and the hook needs no new registration: `Stop` is registered bare
today (§2.3), so every user's existing `settings.json` already delivers the field.
**OQ-18 measured it before a line was written**, because the reference documents the array's
keys and not the values `status` takes: a running task is `"running"`, a finished one leaves
the list, and a turn with nothing running carries `[]`. **A `Monitor` is listed as `"shell"`**,
not `"monitor"` as the reference has it, which this design is indifferent to because it counts
by `status` and never by `type`.

**So a turn that ends with work still running shows a fifth value, `◔ background`.** It is the
`ready` of a session with something left running, and it says exactly that: the agent will take
a prompt — a human can type into it now — and it will also come back on its own. It is not
`working`, which would claim the agent is doing something, and it is not `waiting`, which would
claim it is blocked on a human: both would recreate the confidently-wrong failure §2.7 rejects
screen-scraping to avoid, in the opposite direction.

**`background` is derived at read time, never written — `stale`'s shape exactly.** The file
keeps saying `ready` and gains one optional key, `background`, the count of tasks still running
when `Stop` fired: **absent when there are none**, as `tool` is absent when there is no tool
(§2.12). `src/status.rs:Entry::shown` derives the shown value: a `ready` whose count is above
zero shows `background`. **The argument is version skew, and it is measured rather than
assumed.** The hook and the dashboard are separate binaries and nothing makes them the same
build: `~/.claude/settings.json` names `~/.cargo/bin/oko-hook`, and a dashboard started before
a `cargo install` keeps running the old `oko`. `src/status.rs:Store::refresh` keeps an entry
only if `Entry::from_json` parses it, and `from_json` refuses a `status` word it does not know —
so a hook that *wrote* `"status":"background"` would make every older dashboard **drop that row
from the status column entirely**, turning a Claude tab into a plain one. An unknown key is
ignored by the same function, so the derived design reads `ready` on an old dashboard — this
phase's absence, not a wrong answer — and an old file, which has no key, reads `ready` on a new
one. Gate check 9 runs the old build against the new hook to see it.

**One rule decides the key, and it is §2.12's rule with the event changed: `Stop` and
`StopFailure` set it, and every other event clears it.** `src/status.rs:write` builds a whole
`Entry`, so there is no "leave this field alone", and enumerating ten answers would leave the
eleventh event to a guess. The field is consulted only on `ready`, and the only other writer of
`ready` is `SessionStart`, which carries no `background_tasks` and writes none. **`StopFailure`
is in the rule though the reference documents the array on `Stop` alone**: an API error that
ends a turn does not stop the shells it started, and an absent array reads as zero — today's
`ready` — so registering the read there costs nothing if the field never arrives. Every other
event writes `working` or `waiting`, on which the field means nothing.

**What clears it is the next `Stop`, and that is why the mechanism is sound rather than
hopeful.** A background task finishing is not an event, but its consequence is: Claude Code
re-invokes the agent with the task's notification, that turn ends in another `Stop`, and that
`Stop` carries the list as it is *then* — shorter by the task that finished. **And the woken turn
opens with a `UserPromptSubmit`** whose prompt is the `<task-notification>`, so the row reads
`working` while the agent handles it, exactly as for a typed prompt. So a row goes
`background` → `working` → `background` with one fewer task, or `ready`. **OQ-19 measured this
for all four kinds** — a shell finishing, a `Monitor` whose command ends, a `Monitor` reaching its
deadline, a background subagent reporting — one woken turn per task, each opened by
`UserPromptSubmit` and closed by a `Stop` whose list no longer holds that task.

**A background subagent writes `working` over `background` while it works.** Its own tool
calls fire the parent session's `PreToolUse` and `PostToolUse`, carrying an `agent_id` (OQ-19),
and §2.3's table writes `working` for them as it has since Phase 3. So that row reads
`◔ background` from the `Stop` until the subagent's first tool call, then `◐ working` until the
woken turn ends. **That is left as it is**, because it is not a lie — something in that tab is
doing work — and because the obvious fix, ignoring events that carry `agent_id`, would also
stop a *foreground* subagent's tool calls refreshing the row, and a long one would go `stale`
mid-turn. The cost is the clock: a background subagent that goes quiet for ten minutes between
tool calls ages its row to `stale`, which the woken turn's `Stop` corrects.

**It never goes stale, and it carries the age.** It is a `ready`, and `ready` is exempt
(OQ-4 (c)) for the reason that still holds: a session idle for hours is a true answer. A dev
server left running all afternoon is a true `◔ background >1h`. §2.11's one clock applies
unchanged — `now - at`, time since the `Stop` — so the age reads as how long the agent has left
that work running unattended.

**The holes, stated.**

- **A task that ends without waking the agent leaves the row saying `background`** until the
  next event. A human stopping a task from `/tasks` is the one case OQ-19 could not measure
  headless, and gate check 10 records what it does; if it wakes nothing, the bound is the human,
  who is at the keyboard by construction and whose next prompt writes `working`.
- **A `Monitor`'s deadline does wake the agent** (OQ-19), with "Monitor expired after 15s" as
  the notification, so it is not this hole. Whatever Claude Code reports to the agent wakes it;
  whatever it does not is the bullet above.
- **The count is a count at `Stop`**, so it is exact at the moment it was written and nothing in
  between; the table does not show it (below), so this is a diagnostic's precision and not a
  claim a human reads.

**CORRECTED 2026-10-18 (Phase 12's close-out, from gate check 10).** The first hole is no
longer conditional: **stopping a task from `/tasks` wakes nothing.** Pressing `x` on a running
`sleep 300` in the interactive dialog removed it from Claude Code's "1 shell still running"
footer, fired no hook, and left the file at `background: 1` and the row at `◔ background` for
the 34 s until the next prompt. So the bound is the one this bullet names — the human who just
stopped it is at the keyboard, and their next prompt writes `working` and its `Stop` writes the
list as it now is, which gate check 10's second half saw end in `○ ready`.

**Three choices, each a decision.**

- **The word is `background`, and the column widens to hold it.** `◔ background >10m` is
  1 + 1 + 10 + 1 + 4 = **17** cells against `STATUS_WIDTH`'s 14, so `src/ui.rs:STATUS_WIDTH`
  becomes 17, measured by the test that measures it today. The shorter words were each wrong:
  `running` and `busy` claim the agent is occupied, which is false — it takes a prompt — and
  `running` is a near-synonym of `working` on a column whose whole value is that its words do
  not overlap; `bg` is jargon on a table read at a glance. The cost is three cells taken from
  `where`, the one `Min` column, and the width below which `where`'s `Min(10)` starts to squeeze
  the process column moves from about 73 to about 76.
- **The table and the stream carry the word, not the count.** The count is in the file because
  the hook has it for free and the gate needs to see it; a human reading "2" learns nothing
  `/tasks` in that tab does not say better, and a stream field no consumer has asked for is
  §2.18's rule broken in the other direction. Either can be added when someone wants it.
- **`session_crons` does not count.** `Stop`'s input carries it beside `background_tasks`, and a
  `/loop` or a scheduled wakeup will also bring the agent back on its own. But a cron is a time,
  not a process: nothing is running, and the row's question is what this agent is doing *now*.
  A session whose only pending thing is a wakeup reads `ready`.

**On the stream it is a fifth value of `status`, under `schema: 1`.** §2.18's test is whether a
change makes an old reader *wrong*. `status` is the **effective** value already (`stale` is
derived and published), so a derived `background` is published by the same line of
`src/follow.rs:row_json` without a change there. **The one consumer is measured, not assumed**:
panex-tui's `status_style`, in `crates/panex-tui/src/ui.rs`, matches the four words it knows and ends
in an arm whose comment reads "a status this build does not know is still worth showing as
text", so its card draws `· background` in grey — the true word, with no glyph of its own until
panex-tui gives it one. Nothing breaks, so nothing is bumped.

**What this does not do.** No list of the tasks and no description of one — `/tasks` in the tab
is one Enter away, which is what the dashboard is for. No process-tree inspection: a background
shell *is* visible as a child of `claude`, recognisable by the `~/.claude/shell-snapshots/`
path its command line sources (observed 2026-10-18), but that path is Claude Code's internal
detail, a monitor or subagent is not a shell, and the hook is told the answer in a documented
field. And no change to `waiting`, `working` or `stale`.

**CORRECTED 2026-12-24 (Phase 15).** "Every other event clears it" has one exception: a
`SessionStart` from `/clear` keeps the count, because the work goes on running (§2.23).

### 2.21 Which pane a session is in (decision, recorded — added by Phase 13)

§2.4 says "the hook script runs *inside the pane*", and takes the pane's identity from
`TERM_SESSION_ID`. **The first half does not follow from the second.** An environment variable
is inherited by every descendant, wherever that descendant runs. Observed 2026-12-05 on oko
0.5.0: `oko --follow` published a tab holding only a `zsh` as `claude: true, status: "ready"`.
The session behind it was the VS Code extension, in a VS Code launched from that tab with
`code .`, carrying the tab's `TERM_SESSION_ID`.

**The rule: a status is written for a pane only if the session is running in a pane iTerm2
opened.** `TERM_SESSION_ID` still says *which* pane; what is new is a check that the variable
can be believed. Let `C` be the Claude Code process, `L` the leader of `C`'s POSIX session
(`getsid(C)`), and `P` the parent of `L`. **The session is in its pane iff `P` is iTerm2**:
its process name is `iTerm2`, or begins `iTermServer`. iTerm2 starts every pane as a new POSIX
session whose leader it parents, and everything run in that pane stays in that session unless
it deliberately leaves — which is what each case below does.

**Measured 2026-12-05** (OQ-20), Claude Code 2.1.337 and, for VS Code, extension 2.1.336;
iTerm2 3.7.9; macOS, arm64:

| how `claude` was started | `C`'s terminal | `L` | `P`'s process name | 0.5.0 writes under |
|---|---|---|---|---|
| by hand in an iTerm2 pane (five live sessions) | the pane's | `login`, root | `iTermServer-3.7` | its own pane |
| VS Code extension, VS Code launched from a tab | none | `launchd` (pid 1) | none (pid 0) | **that tab** — the report |
| VS Code integrated terminal (the shell measured, not `claude`) | VS Code's own | the shell | `Code Helper` | not measured (OQ-21) |
| `claude -p` from another Claude's Bash tool | none | the tool's `zsh` | `2.1.337`, the parent Claude | **the parent's pane** |
| under `script` (a nested pseudo-terminal) | its own | the wrapped shell | `script` | the pane the id names |
| under `screen` | `screen`'s | `login` | `screen` | the pane the server was started from |
| under `tmux` | `tmux`'s | the pane's shell | `tmux` | the pane the server was started from |
| `claude --bg` | the daemon's own | `claude` itself | `2.1.337`, the daemon's pty host | the pane that started it |

The names are what `proc_pidinfo` reports, which is not what `ps` prints: the native Claude
Code build's process name is its version number.

**The third row of damage is worse than a false row.** A status file was seeded for a made-up
pane id, owned by a session `the-parent`, and a `claude -p` was run with that id in its
environment: **afterwards the file did not exist.** The child's `SessionStart` overwrote it
with its own session id, and its `SessionEnd` then deleted what it now owned. A Claude that
runs a headless Claude from its Bash tool erases its own row.

**What is done with the answer.** The check has three outcomes, and only an event that would
*write* asks:

| outcome | when | an event that writes | `SessionEnd` |
|---|---|---|---|
| **in the pane** | `P` is iTerm2 | writes, as today | deletes if owned, as today |
| **elsewhere** | the lookups answer, and `P` is not iTerm2, or is pid 1 or 0 | writes nothing, and **deletes the pane's file if this session owns it** | deletes if owned |
| **unknown** | `CLAUDE_PID` is unset or unreadable, or a lookup fails | writes nothing, deletes nothing | deletes if owned |

**The delete on "elsewhere" is what repairs the files already written wrongly.**
`src/iterm/watch.rs:sweep_status` removes only files whose pane is gone, so a wrong file sits
on an open tab until its session ends. With this, the first event the foreign session fires
under the fixed hook removes it — `src/status.rs:remove_if_owned` can only ever remove the
caller's own, so a real session sharing the pane is untouched. A foreign session that fires
nothing again keeps its file until it ends; `rm ~/.oko/status/<uuid>.json` is the manual
answer, and not worth code. **`SessionEnd` is never gated**, because an owned-only delete is
safe from anywhere. (**CORRECTED 2026-12-24, Phase 15:** in this section's tables `SessionEnd` is
one whose reason is not `clear`; that one does nothing, §2.23.) "Unknown" deletes nothing because it is not evidence about where the
session is.

**`C` is `CLAUDE_PID`**, which Claude Code documents as its own process id, set in hook
subprocesses from v2.1.214 (`code.claude.com/docs/en/env-vars`, read 2026-12-05). The hook's
own process cannot answer: the same documentation says command hooks "run in their own session
without a controlling terminal", and it was measured — no `ttyname` on any standard
descriptor, `/dev/tty` unopenable, a session of the hook's own. **An older Claude Code sets no
`CLAUDE_PID` and gets no status at all.** Falling back to the hook's parent would depend on
how `sh -c` happens to execute a command, and falling back to 0.5.0's behaviour would keep the
bug for exactly the users nobody can test.

**Why not the alternatives.**

- **Skip `CLAUDE_CODE_ENTRYPOINT=claude-vscode`.** Not on the env-vars page as read, and it
  covers one row of the table: `claude --bg` reports `cli`, the same as a hand-started session.
- **Require `C` to have a controlling terminal.** Catches the extension and the Bash tool, and
  passes every multiplexer, nested terminal and background session — each has one.
- **Compare `C`'s tty with the iTerm2 session's `tty`.** Exact, but the hook would have to ask
  iTerm2: a socket, an authorization cookie and an `osascript` on every tool call (§2.1), in a
  binary that deliberately has no `iterm` module. The reader could compare instead, from a tty
  written into the file — but then the wrong file is still written, still overwrites the right
  one, and every dashboard needs the change.
- **Require iTerm2 anywhere in the ancestry.** Passes the VS Code terminal of a VS Code that
  was not reparented, a terminal emulator started from a pane, and any nested terminal a Claude
  builds from its own Bash tool.
- **List the hosts to refuse** (`tmux`, `SCREEN`, `Code Helper`, …). Fails open on every host
  not yet thought of.

**Cost.** Three kernel lookups — `getsid`, and `proc_pidinfo(PROC_PIDT_SHORTBSDINFO)` on `L`
and on `P` — timed at **1.6 µs** together in a C loop of 1,000, against a hook that is already
a process spawn per event. No subprocess, no new dependency (`libc` is already one). The short
form is the one that matters: `L` is `login`, owned by root, where `PROC_PIDTBSDINFO` was
measured to fail with `Operation not permitted` and `PROC_PIDT_SHORTBSDINFO` to answer.

**What is given up, each on purpose.** The failure direction is a missing status, never one on
the wrong row.

- **`claude` under `tmux` or `screen` shows no status**, including in the very pane the server
  was started from, where 0.5.0 happened to be right until the client was detached. §2.3's
  OQ-4 and `rules/claude-status.md` already say a `tmux` pane writes no file; that was never
  true, and now is.
- **So does `claude` under anything else that allocates its own pseudo-terminal inside a
  pane** — `script`, `asciinema`, a shell wrapper that proxies the terminal.
- **A background session shows none**, attached or not: it runs under the daemon.
  **CORRECTED 2026-12-23 (Phase 14).** It showed worse than none. `←` in a tab moves that
  tab's conversation to the background and fires no `SessionEnd`, so the tab kept the last
  status it had, usually `ready`, while the conversation worked on. §2.22 gives such a tab the
  background session's status; every other background session still shows none.
- **The rule leans on iTerm2's process names.** A release that renamed `iTermServer` would take
  every status away at once — loud, and fixed in one literal.

**An older Claude Code nested under a newer one is judged by its parent.** Bash tool commands
are handed `CLAUDE_PID` too, so a pre-2.1.214 `claude` started from one inherits the parent's,
passes, and writes over the parent's file. It takes two versions side by side; not handled.

**What it does not catch** (OQ-22): a Claude started by something that stays in the pane's
session — an MCP stdio server (measured to share its Claude's session and terminal), or a
script of the user's own driving the Agent SDK. The second is arguably in the pane. The first
can still overwrite its parent's status.

**A human's `claude -p` in a pane is still reported**: it is running there.

### 2.22 A tab whose conversation moved to the background (decision, recorded — added by Phase 14)

Observed 2026-12-23 on oko 0.6.0: a tab read `ready >10m` while its conversation ran tools.
Pressing `←` in a Claude Code tab opens agent view and **moves the tab's conversation to the
background**: it continues, under a new session id, in a process of the background daemon. The
tab's own `claude` stays in the pane to display it. §2.21 refuses the new process, rightly by
its rule, and nothing removes what the old one last wrote.

**Measured 2026-12-23** (OQ-23), Claude Code 2.1.357, with a capture hook and throwaway
sessions in a private `tmux`. Claude Code keeps one file per live process,
`<config>/sessions/<pid>.json`. Three of its fields matter: `sessionId`; `jobId`, on a
background process; and `parkedJobId`, on a tab's `claude` whose conversation was moved.

| what the human does | the tab's `claude` | the link | hooks |
|---|---|---|---|
| `←` | stays; a tool in flight was dropped and issued again by the new process | `parkedJobId` = the job | **nothing from the old session**; `SessionStart` (`fork`) from the new |
| works on in it, returns to the list, `Esc` back | stays | unchanged | all from the background process |
| opens a *different* session from the list | stays | **unchanged** | — |
| `/clear` in it | stays | unchanged: `sessionId` changes, `jobId` does not | `SessionEnd` (`clear`), `SessionStart` (`clear`), new id |
| `claude stop <job>` | stays, at the list | unchanged | `SessionEnd` (`other`) from the background process, **whose own file may already be gone**: it was in one of two runs |
| exits the tab's `claude` | gone, and its file with it | gone | `SessionEnd`, **the tab's original session id** |
| `/bg` at the prompt | exits to the shell | none | `SessionEnd`, as any exit |
| `claude attach <job>` from a shell | none; the process is a viewer | none | — |

So `parkedJobId` says **this tab's own conversation is now job X**. It does not say what the
tab is displaying.

**A background session's `TERM_SESSION_ID` is not its tab's.** Every background process
measured, whichever made-up tab it was started from, carried the id of the tab whose `claude`
had started the *daemon*. Relaxing §2.21 for background sessions would put them all on one row.

**The rule: a background session's status is written to the tab whose conversation it is.**
When §2.21 answers *elsewhere* to an event that maps to an action, let `J` be the `jobId` in the
file of `CLAUDE_PID`. **On `SessionEnd` with that file gone**, `J` is instead the last component
of `CLAUDE_JOB_DIR`, unless some other session file has that `jobId`. For each other session file with `parkedJobId` = `J`, whose `pid` §2.21
places **in a pane**, the tab's status file is **the one owned by that file's `sessionId`**: the
tab's `claude` wrote it, from its pane, before the move. The event is written there,
**keeping that owner**.

- **The "unless" is for a nested `claude -p`.** It inherits its parent's `CLAUDE_JOB_DIR`
  (measured), and its own file is gone at its `SessionEnd` too, so it would announce its
  working parent as `ready`. The parent's file still holds the job, and that is the difference.
  At any other event the nested session's file exists and has no `jobId`, so it finds nothing.
- **Finding the pane by ownership** needs no environment variable of another process, and
  inherits §2.21's proof: only a session in its pane could have written that file. Two files with
  one owner, which a killed `claude` resumed in another pane can leave, are settled by the newest
  `at`.
- **Keeping the owner** is what makes the tab's own exit still delete the file.
- **`SessionEnd` writes `ready` instead of deleting.** The tab's `claude` is still there and
  takes an Enter to resume. Deleting would also lose the only record of which pane it is, so a
  resumed session could never report again. On `/clear` both events write `ready`, so their
  undocumented order does not matter. **CORRECTED 2026-12-24 (Phase 15):** the `SessionEnd` of a
  `/clear` now writes nothing, in a moved tab as in any other (§2.23).
- **`SessionStart` (`fork`) still writes nothing** (§2.3). A conversation moved while idle
  keeps its `ready`, which is true; one moved mid-turn writes at its next event.

**It fails to 0.6.0's behaviour.** `sessions/` is undocumented. If the directory, a file or a
field is missing or unreadable, no link is found and nothing more is done, so a Claude Code that
renames `parkedJobId` brings back the stale `ready`. Clearing it instead would need to know that
the tab was moved, which is the same missing fact.

**Why not the alternatives.**

- **Only clear the old status.** It needs the same link, and gives a blank row for a session
  that is working or blocked on the human, which is what the dashboard is for.
- **Let the dashboard follow the link.** Every reader would need Claude Code's private files,
  and `src/iterm/watch.rs` re-reads on the status directory's mtime, which a write there moves.
- **Read the tab process's environment for its `TERM_SESSION_ID`.** Works without a status
  file, at the price of parsing `KERN_PROCARGS2`. Ownership answers from what is there.
- **Report what the tab displays**, a different session opened from the list or a
  `claude attach`. Nothing measured names it (OQ-24).

**Cost.** Only a session *elsewhere* pays: one small read, and for a background session a scan
of `sessions/` and `~/.oko/status`, each one file per live Claude.

### 2.23 Background work outlives a clear (decision, recorded — added by Phase 15)

Observed 2026-12-23: a tab read `ready` for two hours while a background shell its agent had
started was running. The human had typed `/clear`. The conversation was reset; the shell was not.

**Measured 2026-12-24** (OQ-25), Claude Code 2.1.357, four sessions with a capture hook, a
background shell in two and a background subagent and a `Monitor` in one each:

- `/clear` fires `SessionEnd` (`clear`) with the old id and `SessionStart` (`clear`) with the new.
  **Neither carries `background_tasks`.** Today the first deletes the file and the second writes
  a `ready` with no count, so what the last `Stop` knew is lost.
- A prompt after it: that turn's `Stop` lists the old session's shell, still `running`.
- **No prompt after it, and the task finishes: the new session is woken** by a
  `UserPromptSubmit` holding the task's report, and its `Stop` lists nothing. **All three kinds
  survive the clear and do this**, which matters because the count does not say which it holds.
- A subagent's own tool calls go on firing after the clear, under the new session id.

The third is what makes keeping the count sound. It is §2.20's own argument, that the next `Stop`
clears it and a finished task causes one, and it holds across a clear.

**The rule: a `/clear` keeps the count the pane's file holds.** `SessionStart` with source
`clear` writes `ready` with the `background` of the file it replaces, or none if there is no
file. **`SessionEnd` with reason `clear` does nothing**, since it would delete the count before it
is read, and a `SessionStart` follows it. The two then give the same file in either order, which
is what `src/status.rs:remove_if_owned` was protecting (§2.4). A moved tab (§2.22) follows the
same rule on its own file.

- **Only the count is kept.** A `tool` in flight belongs to the turn that `/clear` ended.
- **Only `clear`.** `startup` is a new process with nothing running. `resume` is not measured
  (OQ-26) and writes no count, as now.
- **Only what the file holds.** A clear in the middle of a turn finds a `working`, whose count is
  zero by §2.20's rule, and reads `ready` until the next event: today's behaviour. **A background
  subagent at work is the common way there**: its `PreToolUse` has written `working` over the
  count, so the cleared tab reads `ready` until its next tool call or report, 28 seconds in the
  run measured, and `working` from then on. Keeping the count through a subagent's events would
  close that, at the price of a second exception to §2.20's rule, for a gap that ends by itself.

**What is given up.** A Claude killed between the two events leaves its file, as a `kill -9` at any
other moment does. A session *elsewhere* (§2.21) that owns a wrong file from before 0.6.0 and is
cleared no longer deletes it, and its new id does not own it; `rm` is the answer, as there. **A
task stopped from `/tasks` fires nothing** (§2.20), so the count it leaves too high used to go at a
`/clear` and now lasts until the next prompt's `Stop`.

**Why not count the tab's child processes.** It would need no event at all, but an MCP server and
`caffeinate` are children too, and nothing but a command line tells them from a task.

### 2.24 A prompt that was answered (decision, recorded — added by Phase 16)

Observed 2026-12-29 in panex, which draws `oko --follow`: a tab read `waiting` for almost five
minutes while its agent ran a command. The human had approved the command. §2.3 relies on
`PostToolUse` to clear `waiting`, and that comes when the tool *finishes*.

**Measured 2026-12-29** (OQ-27), Claude Code 2.1.358, twelve throwaway sessions in a private `tmux`
with a capture hook on every tool, permission and turn event, and a sampler reading `<config>/sessions/<pid>.json`
(§2.22) every 150 ms. That file has a `status`, and a `statusUpdatedAt` in milliseconds.

| what the human does | the next hook | the session file's `status` |
|---|---|---|
| approves a command | `PostToolUse`, **when it finishes**: 21, 11 and 6 s later | `waiting` → `busy` |
| approves one that fails | `PostToolUseFailure`, not registered, when it finishes | `waiting` → `busy` |
| approves a subagent's command | that subagent's `PostToolUse`, 11 s later | `waiting` → `busy` |
| approves a background subagent's command, the main turn already over | that subagent's `PostToolUse`, 9 s later | `waiting` → `busy` |
| approves in a conversation moved with `←` | `PostToolUse`, 9 s later | the same, **in the background process's file** |
| approves the first of two prompts open at once | none | stays `waiting` until the second is answered |
| answers an `AskUserQuestion` | `PostToolUse`, at once | `waiting` → `busy` |
| says *No*, or presses Esc on the prompt | `Interrupt`, not registered, and **no `Stop`** | `waiting` → `idle` |
| the same, while a background shell runs | the same | `waiting` → `shell` |

`statusUpdatedAt` was within 150 ms of the key every time, and the prompting process's file said
`waiting` before every `Notification` came. **No hook fires on an approval**, and the reference lists none among its
events. So the hook has nothing to run on, and only a reader can notice.

**The rule: a `waiting` holds only while Claude Code's own session file says `waiting`.**

- **The hook names the file.** When it writes `waiting`, it reads `<config>/sessions/<CLAUDE_PID>.json`.
  If that says `waiting`, the status file gains `session_file`, its absolute path. **If it has a
  `parkedJobId`, the file whose `jobId` that is (§2.22) is asked and named instead.** Where the file
  asked does not say `waiting`, the key is absent, and the row behaves as it does today.
- **The reader watches it**, for entries that carry the key and no others: one `stat` on the tick
  it already wakes on, and a re-read when the mtime moved. `busy` shows `working`, `idle` shows
  `ready` and `shell` shows `background`, all aged from `statusUpdatedAt`. **Anything else shows `waiting`**: another word, a
  missing field, a missing or unreadable file.
- **Nothing is written back.** Like `stale`, the answer is derived at read time. The next hook
  replaces the file, and the key goes with it.
- **That `working` ages on the longer clock** (§2.12): what was approved is a tool in flight.

**Why the parked job is asked too.** In a moved tab two processes write `waiting` to one pane.
About a second after the prompt appears, `agent_needs_input` fires **from the tab's own `claude`**, which has agent view
open and whose file says `busy`; five seconds later the background process fires its own
`permission_prompt`. Named by the first alone, the file would be missed by anyone who answers in
between. Asking the parked job gives both events the same file, in either order. **The tab's own
file is not a fallback there**: it also says `waiting` for a dialog of the tab's own (a live one read
`waitingFor` `dialog open`), and closing that would clear a prompt still open in the job. Agent view
announces *other* sessions' prompts with the same event, and one of those finds the tab's own job
not `waiting`: no key, and today's behaviour.

**Why the hook checks before it names.** Only permission prompts and `AskUserQuestion` were
measured. An MCP elicitation may leave the file `busy`, and a reader told to watch it would
clear a true `waiting`, sending nobody to a blocked agent. The check makes any such case today's behaviour, and
needs no comparison of two clocks. The price is a prompt answered in the moment between Claude
Code firing the `Notification` and the hook reading the file: that row stays `waiting`, as now.

**Why the path, and not the pid.** The hook has Claude Code's environment, so it knows
`CLAUDE_CONFIG_DIR`; the dashboard may not. And in a moved tab the hook has already worked out
whose file it is.

**This is the first time the dashboard reads a file of Claude Code's**, which §2.22 declined to
do. There an event did fire, so the hook could do the reading. Here none does. The reader still
learns nothing about where these files live or how a tab maps to one: it is handed one path.
`sessions/` is undocumented, so a release that renames `status` brings back today's `waiting`.

**Why not the alternatives.**

- **The transcript's `call-started` line.** It appears at the approval, but not in the main transcript for a
  subagent's command, and says nothing of a *no*. One transcript open that day was 85 MB.
- **A process the hook leaves behind to watch.** It could write the status file itself, at the
  price of a stray process per prompt, with its own ways to outlive its session.
- **Registering `PostToolUseFailure` and `Interrupt`.** Both come too late or for the *no* alone,
  and everybody would have to paste the settings block again. `Interrupt` is worth having for
  another hole (OQ-29).
- **Taking every status from the session file.** It would replace a documented source with an
  undocumented one for rows that are right today.

## 3. Open questions

- **OQ-1 — How does a Rust binary reach the iTerm2 API?** **RESOLVED 2026-08-14 by Phase
  1; the mechanics live in `rules/iterm-api.md`.** Candidate 1 works and nothing below it
  was needed. The endpoint is a Unix domain socket at `~/Library/Application
  Support/iTerm2/private/socket`, present only while the API is on. A human enables it
  once at Settings → General → Magic → *Enable Python API*, effective without a restart.
  Authorization is AppleScript: `request cookie and key for app named …` returns a
  single-use pair carried in `x-iterm2-cookie` and `x-iterm2-key`. §2.1's third fact —
  "a per-process authorization step with a cookie and a user-facing confirmation prompt" —
  is half right. The cookie is per process, but the prompt is not: **the only dialog a
  human sees is iTerm2's own *Enable Python API?*, once, when the feature is switched on.**
  No macOS Automation grant is involved, because a client running inside iTerm2 is
  attributed to iTerm2 as responsible process and an app scripting itself needs no grant —
  `tccd` logged zero `kTCCServiceAppleEvents` requests across every connection made on
  2026-08-14. A client started outside iTerm2 would need one. The transport is
  blocking `tungstenite` over `UnixStream` speaking protobuf, with iTerm2's `api.proto`
  vendored and compiled by `protox` — no second runtime, no `protoc`, one binary.
  *(design call — Phase 1 exists
  to answer it)* The seed named "the iTerm2 Python API" and a Rust/ratatui stack in the
  same breath; those do not compose for free. The question has three parts, and the first
  is not optional: **where the API endpoint actually is** (§2.1 establishes only where it
  is *not*), **how a client enables and authorizes against it**, and **which transport
  Oko uses**. Candidates for the third part:
  1. **Speak the API's protocol directly from Rust.** No second runtime, one binary.
     Cost: implementing a client against a protocol whose stability is iTerm2's business.
  2. ~~**A Python sidecar Oko spawns**, using the official library, emitting
     line-delimited JSON on stdout. Cost: a second runtime and a process to supervise,
     and the `iterm2` module is **not installed** in this machine's `python3` today.~~
  3. ~~**Drop the API for AppleScript/`osascript`.** Cheapest to reach; almost certainly
     cannot deliver §2.2's live variables or §2.5's activate-by-session-id cleanly, and
     it is the one candidate that would also invalidate §2.9.~~

  ~~**Try them in that order, and stop at the first that works.**~~ The criterion is
  ordered, not a judgement call: a transport is acceptable only if it can (a) enumerate
  the sessions of another tab, (b) read both variables §2.2 needs, and (c) activate a
  session by id. ~~Among those that qualify, prefer the one needing no second runtime —
  which is the order 1, 2, 3 above. Candidate 3 additionally reopens §2.9, so choosing it
  is a decision to re-argue the stack, not merely a transport call. **If none of the three
  reaches the API, stop and escalate**: the product as designed is not buildable, and that
  is a finding for a human rather than a problem for Phase 2 to inherit.~~ Candidate 1 met
  all three criteria and the ordering never had to be walked; §2.9 stands untouched.

  **Named and rejected as a transport for the table:** `it2getvar`, shipped in
  `/Applications/iTerm.app/Contents/Resources/utilities` and already on `PATH`, reads
  session variables in-band via escape sequences and works with the API switched off. A
  pane can only address *itself* that way, so it cannot enumerate other tabs and is not a
  fourth candidate — but it is the cheapest possible way for Oko to learn its **own**
  session id, and Phase 1 should not rediscover it as a detour.
- **OQ-2 — How does Oko decide a row is a Claude Code tab?** **RESOLVED 2026-08-15, during
  Phase 3's review round: a session is a Claude tab iff the status directory holds a file
  for its iTerm2 session id.** Full stop — **staleness is a property of the status value,
  never of Claude-tab identity** (OQ-4 (c)). A stale row is still a Claude row, still
  labelled `claude`; it is its *status* that stops claiming `working`. Tying identity to
  freshness would have made gate check 6 fail a correct build for most of a run under the
  gate's own `OKO_STALE_AFTER=10s`. What keeps identity honest is deletion, not ageing:
  `SessionEnd` removes the file and OQ-4 (b) sweeps a pane that died without one. The join
  is an
  exact UUID match against `src/iterm/watch.rs:Row.session_id` — no name matching anywhere,
  which is what the argument below demands. Two consequences worth stating because an
  implementer meets both: the `claude` label in the process column is **a literal Oko
  renders for any row carrying a status**, since the status file has no name field and
  §2.2's job name is untrustworthy; and a session that has started but never been prompted
  is a Claude tab from `SessionStart` onward, which is why that event is in §2.3's table
  rather than the three the seed had. *(design call — blocks Phase
  3)* Not by process name. iTerm2 reports the **deepest** foreground job (§2.2), so a
  Claude tab surfaces as `node`, and on this machine a `caffeinate -i claude` child sits
  in the same process group as its `claude` parent. Name-matching cannot be made reliable
  against a subprocess tree the agent is free to change. Proposed resolution, to be
  confirmed in Phase 3's review: **a session is a Claude tab iff a fresh status file
  exists for it**, and the process name is only ever a display value. This inverts the
  seed's design, which checked the name first.

  **CORRECTED 2026-08-14 (Phase 1 measurement).** "Surfaces as `node`" is too specific.
  Of four Claude Code tabs open during the gate, two reported `node` and two reported
  `rust-analyzer-pr` — a rust-analyzer proc-macro server, deeper in the tree than any
  `node`. A fifth non-Claude tab reported `rustup` and then `probe` seconds apart, being
  the same pane at two moments. The corrected claim is the stronger one: **the value is
  whatever happens to be deepest at the instant iTerm2 sampled**, which is unstable within
  a single session, not merely across configurations. Also measured: `jobName` is
  truncated to 16 bytes (`MAXCOMLEN`), so a long name is not even reported in full.
- **OQ-3 — Does the table refresh on a timer, or does the API push changes?** **RESOLVED
  2026-08-14, during Phase 2's review round: Oko subscribes, and does not poll.** Phase 1
  measured every branch of this, so leaving the choice to plan mode would have been
  leaving a settled question open — which is what §4 exists to stop, and what Phase 3's
  scope already says in its own words. The obligations that come with the answer are
  spelled out in Phase 2's scope, and there are **two** subscriptions rather than one:
  per-session, per-variable ones for `path` and `jobName`, and `NOTIFY_ON_LAYOUT_CHANGE`
  for the shape of the window — which is what carries a reorder, and what places a session
  that `NewSessionNotification` can only announce. And a request in flight must not
  discard a notification. The ≤1 s poll floor below is therefore moot, and is kept as the
  record of what the fallback would have cost. *(design
  call — Phase 2)* The API supports variable-change subscriptions, so the push branch
  exists; whether it covers both variables §2.2 needs is what Phase 1's spike observes.
  If Oko polls instead, **the interval must be ≤1 s**, because Phase 2's gate is keyed to
  a 2-second wall-clock bound and a slower interval fails a gate the spec would otherwise
  never have told the implementer how to satisfy.

  **Observed 2026-08-14 by Phase 1** — still Phase 2's call, but it now has measurements
  rather than a branch. Push covers both variables §2.2 needs: `NOTIFY_ON_VARIABLE_CHANGE`
  delivers `path` and `jobName`, and `NOTIFY_ON_NEW_SESSION` and
  `NOTIFY_ON_TERMINATE_SESSION` both fire, so a tab opening and closing is pushed too.
  Two things Phase 2 has to design around. **A subscription is per session and per
  variable**, so a session that appears later is not covered and must be subscribed when
  its new-session notification arrives — which is a fresh way to get a permanently stale
  row, and it is invisible until someone opens a tab. And **`jobName` is poll-driven
  inside iTerm2**: a 5.000 s `sleep` produced its two notifications 5.602 s apart, so the
  push carries roughly 0.6 s of skew. That fits the 2-second bound with room, but it is
  not instantaneous and a gate measured by stopwatch will see it.
- **OQ-4 — What removes a status file when its session is gone?** **RESOLVED 2026-08-15,
  during Phase 3's review round, and it takes three mechanisms because the two candidates
  below answer different questions** — deletion answers "the directory accretes forever",
  staleness answers "a hung session reads `working` indefinitely", and neither covers the
  other:
  1. **`SessionEnd` deletes the file.** It is the one moment that is unambiguous, it exists
     (matchers `clear`, `resume`, `logout`, `prompt_input_exit`,
     `bypass_permissions_disabled`, `other`), and it costs one more line in the same hook.
     Its hooks share a 1.5-second budget, which a file delete is nowhere near.
  2. **Oko sweeps a file whose iTerm2 session id is in no window of `ListSessions`** — the
     *whole* response, not Oko's own window. This is the correction to the original
     candidate 1 and it is not cosmetic: rows are window-scoped
     (`src/iterm/watch.rs:rescan` filters on `p.window_id == self.window_id`), so deleting
     against the row set would destroy the live status of Claude tabs in other windows, and
     two Okos in two windows would delete each other's files continuously. Scoped to the
     full session list, both agree and neither is wrong. This covers a `kill -9`, where no
     hook runs at all. **It runs in `rescan`, not on the status tick**: `rescan` already
     receives the whole `ListSessionsResponse` on every layout change, which is both the
     scope this mechanism needs and within the 2 s check 8 allows, whereas the tick is
     gated on the status directory's mtime and a closing tab writes nothing. **Buried
     sessions are exempt** — `ListSessionsResponse.buried_sessions` sits outside
     `windows[]` and `src/iterm/watch.rs:flatten` drops it deliberately, so "in no window"
     is true of a buried but perfectly alive Claude session.
  3. **`working` goes stale; `waiting` and `ready` never do.** Every status carries a
     timestamp, and a `working` older than `OKO_STALE_AFTER` (default **10 minutes**)
     renders as **`◌ stale`** — a fourth value in the glyph family §1 sketches with three,
     added by this phase and swept into §1 and `CLAUDE.md` at its close-out, and a status Oko shows
     on a row it still labels `claude`. It is needed because a user interrupt (Esc) fires no
     hook at all (§2.3). The threshold is a trade rather than a safe number: `PreToolUse`
     and `PostToolUse` stamp either side of every tool call, so an agent doing things stays
     fresh — but **one quiet 15-minute build or test run goes stale mid-work**, and that is
     accepted because the failure direction is "I don't know" rather than a confident wrong
     answer. **`waiting` is deliberately exempt**: §1's own example is an agent that has
     been waiting twenty minutes, so ageing that out would delete the answer the product
     exists to give. `ready` is exempt because it is legitimately hours old.

  A pane where `TERM_SESSION_ID` is unset — Claude Code in Terminal.app, or under tmux —
  has no iTerm2 identity to join on, so the hook writes **no file at all** rather than one
  nothing can ever match or sweep.

  **CORRECTED 2026-12-05 (Phase 13, §2.21).** Half of that is false. A `tmux` pane inherits the
  `TERM_SESSION_ID` of whichever pane started the server, so 0.5.0 writes a file under that
  one. Phase 13 is what makes "under tmux, no file" true.

  **CORRECTED 2026-08-15 (Phase 4, §2.12).** Mechanism (c)'s accepted cost — "one quiet
  15-minute build goes stale mid-work" — stops being the shipped behaviour when Phase 4
  lands. A `working` whose hook recorded a tool still in flight ages on a second, longer
  clock instead. The trade above is otherwise unchanged, and the interrupt hole it exists
  for is still open. *(design call —
  blocks Phase 3)* A closed tab leaves its last status behind. Left alone, the directory
  accretes files forever and a crashed session reads as `working` indefinitely.
  ~~Candidates: Oko deletes files whose session id is absent from the API's session list on
  each refresh; or every status carries a timestamp and stale entries render as `unknown`
  rather than as their last value. These are not exclusive.~~
- **OQ-5 — Can Oko set, read and *watch* `user.okoName` on a session that is not its own?**
  **RESOLVED 2026-08-15, during Phase 4's review round: yes, all three.** Measured by
  `src/bin/oko-probe.rs:var_spike` against iTerm2 3.6.11, writing to a session the probe does not
  occupy: the set returns `OK`, the read-back returns the written string, and — the part that
  was not required to pass — `NOTIFY_ON_VARIABLE_CHANGE` on `user.okoSpike` **does** deliver,
  carrying the new value and the session identifier. So §2.10's storage decision stands, and
  the next phase's cross-instance rename is on measured ground rather than inference.
  **A fourth thing was measured that nobody asked for and Phase 4 needs**: setting the value
  to JSON `null` unsets the variable, and it reads back **absent** rather than as an empty
  string. That is the encoding for "clear this name" (§2.10), and it settles a trap noted in
  the same round — a `""` would have decoded through `src/iterm/client.rs:decode_json_value`
  as `Some("")` and rendered a blank name instead of falling back to the derived default.
  *(needs measurement — blocks Phase 4)* §2.10 rests entirely on this and it is unverified.
  The proto supports the shape: `VariableRequest` takes a `session_id` scope with a repeated
  `set` of `{name, value}` and rejects names not beginning with `user.`
  (`VariableResponse.INVALID_NAME`), and `VariableMonitorRequest` takes a bare `name` with no
  restriction to built-in variables. **Three separate things have to hold** and only the
  first is load-bearing for Phase 4 alone:
  1. **Set, on another pane's session.** Phase 1 only ever *read* variables, and only from
     sessions in its own window. Writing to a session Oko does not own is a capability
     nothing has exercised. If this fails, §2.10's storage decision fails with it and names
     fall back to a file — which drags in OQ-4's three mechanisms, and is the reason this
     blocks the phase rather than being discovered during it.
  2. **Read it back**, including for a session that set it before this Oko connected.
  3. **Watch it.** `NOTIFY_ON_VARIABLE_CHANGE` on `user.okoName` is what makes a rename in
     one Oko appear in another without polling. **Phase 4 does not need this** — one Oko
     renaming a row can update its own state directly — so a failure here is not a blocker
     now. It is recorded because it is the load-bearing assumption of the *next* phase, and
     because the measurement costs nothing once (1) is being tested anyway.

  The spike is one `probe` subcommand, and it belongs in the review round rather than in
  implementation: §4's own rule is that a phase must be plannable from the spec alone, and a
  phase whose storage medium is unknown is not.
- **OQ-6 — How long may a tool be in flight before the row is stale anyway?**
  **RESOLVED 2026-08-15, during Phase 4's review round: `OKO_TOOL_STALE_AFTER`, default 45
  minutes**, and the number now has a derivation rather than being the guess this question
  was raised about. Four bounds fix it. It must exceed `OKO_STALE_AFTER`'s 10 minutes or the
  mechanism does nothing. It must exceed the tool calls that actually run long — the case
  §2.12 exists for is a build or test suite, which is minutes to tens of minutes, not hours.
  It must stay far below a working day, because an agent killed mid-tool claims `working`
  until it expires. And **it must not sit on a bucket boundary**, which is the bound that
  chose the final value: at any threshold equal to a rung of §2.11's ladder, that rung fires
  at the same instant staleness does and is therefore unreachable. That is why 1 hour was
  rejected — `◐ working >1h` could never render — and 30 minutes fails it for the identical
  reason one rung down. **45 minutes is off the ladder**, so a long build legibly climbs
  `>5m` → `>10m` → `>30m`, holding the top reachable rung for a quarter of an hour, before
  Oko gives up on it.

  *(That correction was itself a round-2 finding: the first resolution picked 30 minutes and
  justified it with a `>10m` → `>30m` climb that its own boundary argument forbids. Recorded
  because the shape of the mistake — rejecting a value for a reason and then choosing another
  value with the same defect — is worth more than the number.)*

  **Rejected in the same round: rendering the tool's name** — `◐ working (Bash) >10m` — which
  this question originally floated as an alternative to picking any threshold. It is a good
  idea and it is not this phase's: the same round found Phase 4 already visibly larger than
  Phases 2 or 3, the status cell is already widening to carry an age, and a tool name is
  unbounded text in a fixed column. Recorded here rather than dropped, because the argument
  for it — that a human reading the tool can judge plausibility better than any threshold —
  survives the rejection and should be re-raised when the column is next opened.

  *(design call — Phase 4)* §2.12 proposes `OKO_TOOL_STALE_AFTER`, default **1 hour**, and
  that number is a guess rather than a measurement. It is bounded on both sides by cases
  that matter: too short and the mechanism does not fix the thing it exists for, since a
  long test suite or a large build is exactly what runs past `OKO_STALE_AFTER`; too long and
  an agent killed mid-tool claims `working` for most of a working day. ~~Worth asking during
  review whether a second threshold is even the right shape, or whether the tool's *name*
  should render instead — `◐ working (Bash) >10m` says more than any threshold does, and a
  human reading it can judge for themselves whether twenty minutes of `Bash` is plausible.~~

- **OQ-7 — What does the stream do about a change no consumer would draw?**
  **RESOLVED 2026-08-16, during Phase 5's review round: the schema carries `job` only on rows
  that have no status, and the writer suppresses a line identical to the one before it.**
  Both halves are needed and they answer different things. A row carrying a status has a
  `jobName` that is (a) never displayed — `src/ui.rs:render_row` substitutes the literal
  `claude` — (b) already ruled inadmissible as identity by OQ-2, and (c) measured *unstable
  within a single session*: `node` on two tabs and `rust-analyzer-pr` on two others, whatever
  was deepest at the instant iTerm2 sampled. Emitting it would export instability rather than
  information, so such a row carries `claude: true` and no `job`.

  **CORRECTED 2026-08-17 (by OQ-12's measurement). The decision stands and (c) is wrong.** A
  Claude row's `jobName` is not unstable — it is **invariant**. Claude Code spawns its tools
  without handing them the tty's foreground process group, so the value stays the agent process
  for the life of the session: 38 minutes over seven panes with four status transitions, plus a
  deliberate 76-second tool call, produced zero `jobName` events against a control that fired.
  **The evidence cited above never supported (c) in the first place**: `node` on two tabs and
  `rust-analyzer-pr` on two others is variation *across* tabs, and OQ-2's within-session
  evidence — `rustup` then `probe` seconds apart — was explicitly a **non-Claude** pane, where
  the deepest job really does churn. OQ-2 is right where it was written; this resolution
  borrowed it onto rows it does not reach.
  **Why the wrong reason mattered more than the right conclusion**: "unstable" invites
  *stabilise it and publish it*, and "invariant" forecloses it. It had already propagated into
  `rules/follow-stream.md`, `src/follow.rs` and a comment in the consumer's repo before anyone
  measured a Claude pane. All three now say invariant. **That is not the table's
  display rule leaking into the interface**, which is what made the third candidate look
  suspect: it is the interface declining to publish a field its own spec says is untrustworthy
  for those rows. A row *without* a status still carries `job` verbatim, truncation and all,
  because there it is the value and the only one. The suppression rule then covers what
  remains — a field moving and moving back, a snapshot rebuilt identically — and makes the
  stream's quietness a property of the writer rather than a hope about the reader.
  *(design call — blocks Phase 5)* Phase 4 measured this and it is not hypothetical: `Snapshot`
  equality compares `Row.process`, which a row carrying a status never draws — `src/ui.rs`
  renders the literal `claude` — so an iTerm2 `jobName` re-sample emits a snapshot that renders
  identically. **Anything run in a watched pane moves that pane's deepest foreground job**, and
  a shell loop calling `sleep` once a second produced a *pair* of emissions every ~1.9 s — some
  sixty a minute, with nothing changing on screen (2026-08-16, `rules/dashboard-ui.md`). A
  stream inherits that directly: panex-tui spawning Oko is itself an event in a watched pane.
  Candidates, not exclusive: emit every snapshot and let consumers dedupe; suppress a line
  whose serialized form matches the last one sent; or omit `process` from the schema for rows
  carrying a status, which removes the churn at its source but bakes OQ-2's display rule into
  the interface. **The third is the one to argue about**, because it decides whether the
  schema describes what Oko knows or what a table draws.
- **OQ-8 — Does a JSON stream actually make the test harness hermetic, or only cheap?**
  **RESOLVED 2026-08-16, during Phase 5's review round: only cheap. The word does not survive,
  and the pty harness is retired rather than inherited again.** Verified against the code:
  `src/main.rs:run` calls `Watcher::connect` unconditionally and `src/iterm/client.rs:Client`
  is a concrete type, so producing a single line still needs an enabled socket, a cookie and a
  joining pane. A seam that removed that — a trait over the client, or a `Watcher` built from a
  fixture `ListSessionsResponse` — is a refactor of the one component every shipped phase rests
  on, undertaken to test a mode with one consumer. **That is disproportionate and this phase
  does not do it.** What it does instead is cheaper and aimed at where the risk actually is:
  **serialization is a pure function from `Snapshot` to a line**, so the schema, the version
  header, the omission rule and the suppression rule are all covered by ordinary unit tests in
  the crate with no iTerm2 at all, and the live half — connect, subscribe, exit — is what the
  exit gate is for. Phase 4 parked the harness here on a justification that was half wrong;
  recording that is worth more than carrying it to a sixth phase.
  *(answerable from code now — answered during Phase 5's review)* Phase 4 cut the pty harness and
  parked it here with the justification that "a JSON stream makes every assertion cheap and
  hermetic". **Half of that looks wrong and should be checked before it is inherited.**
  Asserting on a line of JSON is certainly cheaper than asserting on terminal bytes, but
  producing that line still requires `src/iterm/watch.rs:Watcher::connect`, a live API, an
  enabled socket and a joining pane — which is exactly the hermeticity objection that cut the
  harness in the first place, and `src/main.rs:run` still calls `connect` unconditionally. If
  the harness is to be hermetic it needs a **seam**, and naming that seam is the real work:
  a trait over the client, a recorded transcript replayed from a file, or a `Watcher`
  constructed from a fixture `ListSessionsResponse`. If no seam is worth its cost, say so and
  keep the tests live-only — but do not carry the word "hermetic" forward unexamined.
- **OQ-9 — How does a consumer discover an Oko it cannot speak to?**
  **RESOLVED 2026-08-16, during Phase 5's review round: one header line per stream, and a
  consumer that does not recognise the schema renders nothing and says so.** The first line
  written is `{"oko":"<crate version>","schema":1}`; every line after it is a snapshot. **Per
  stream rather than per line**, which was the sub-question: the schema cannot change inside a
  stream, because a stream is one process and one build, so a per-line marker would pay bytes
  on every line forever to answer a question that is settled at connect. The worry that "a
  long-lived stream outlives the process that decided to trust it" does not apply for the same
  reason — the stream *is* the process; upgrading Oko does not change what a running one
  speaks, and the next launch presents a new header. A consumer meeting an unknown `schema`
  shows nothing rather than a partial row, which is §2.7's principle one layer out: absence is
  visible, a confidently wrong card is not.
  *(design call — blocks Phase 5)* The schema becomes a published interface the moment a second
  program reads it, and the two versions then drift independently — panex-tui is released on
  its own cadence and `cargo install` is not a coordinated upgrade. Something has to carry a
  version, and something has to decide what a consumer does with one it does not recognise.
  The cheap answer is a first line naming the schema number, and a consumer that shows nothing
  rather than mis-rendering — the same "visible absence beats a confident wrong answer" that
  §2.7 turns on. Worth settling **whether the version is per stream or per line**, because a
  long-lived stream outlives the process that decided to trust it.
- **OQ-10 — Is a fresh connection and authorization per command the right cost, now that it
  is the interface?** *(design call; its measurement was taken 2026-08-17 and is below —
  blocks nothing in Phase 6, and blocks any consumer issuing commands faster than a human
  presses a key)* One
  keypress paying one connection is unarguable. What changed is who presses it: `--activate`
  and `--set-name` are now something a program calls, and each call runs `osascript` for a
  cookie (`src/iterm/client.rs:request_cookie_and_key`), handshakes, lists every session,
  resolves its own, rescans and subscribes — `src/iterm/watch.rs:Watcher::connect` builds a
  complete watcher and then throws it away to send one `ActivateRequest`. And a cookie is
  single-use and spent by the connection that uses it (`rules/iterm-api.md`), so this is not a
  handle something could cache — the reuse question is really "should a command path exist
  that does not build a watcher", which is a different shape.

  **The number is in, and it answers half the question.** Gate check 10, measured 2026-08-17
  against a live window, five runs each: one `oko --activate` costs **116–124 ms** (median
  117), and `oko --version` on the same build **2–3 ms**. That is comfortably a keypress, and
  the cost half of this question closes: **a command per action is affordable, recorded, and
  not to be optimised on suspicion.** (An earlier sample put `--version` at 13–15 ms; that was
  a binary straight off a rebuild and not yet in the page cache. The figure a consumer meets
  repeatedly is the warm one, and either way the *difference* is what this question turns on.)
  **What the subtraction does *not* give is a breakdown**: the
  113–122 ms between the two covers the cookie, the handshake, `list_sessions`,
  `resolve_own_session`, `rescan` and its per-session subscriptions, and the request itself,
  all together. Anyone reaching for the first remedy below needs that split and does not have
  it — measuring it is the first step of acting on this question, not a step that was skipped
  in answering it.

  **What stays open is the shape, and the trigger is a rate rather than a duration.** 110 ms
  is nothing once and is 1.1 s across ten, so a consumer that renames on every keystroke, or
  fans commands across a window of rows, pays it linearly — and Phase 6's own consumer draws
  a card per row. Nothing forces the question today; a card view acting on one selection at a
  time never reaches it. **The trigger to name is a consumer issuing commands faster than a
  human presses a key**, and the answers then are a lighter path that skips `rescan` and its
  subscriptions (a command needs neither), batching several commands into one invocation, or
  telling consumers to debounce. **The one answer this section rules out in advance is a
  daemon** — a long-lived process accepting commands is §2.14's rejected direction wearing a
  different hat, and it would take the three-fact contract with it.
- **OQ-11 — Should a command refuse a session outside Oko's own window?** *(design call —
  blocks nothing in Phase 6; decides whether §1.1's cross-window non-goal is about the view
  or about the writes)* Neither command checks. `src/main.rs:parse_command` takes the id as
  given, and `Watcher::execute` hands it to `client.activate` or `rename`, both of which
  address a session by id with no window scope anywhere in the path. So `oko --set-name`
  will name a session in a window this Oko cannot see, and `oko --activate` will raise one.
  **The two are not the same question, which is the part worth separating before deciding.**
  For `--activate`, crossing windows is arguably the feature — "jump to that session" has an
  obvious meaning wherever the session is, iTerm2's `ActivateRequest` already carries
  `order_window_front`, and refusing would mean a consumer holding a valid id it is not
  allowed to use. For `--set-name`, the write lands where the caller cannot see it: no Oko in
  *that* window need be running, and if one is, it learns the new name through
  `user.okoName`'s notification and shows a row renamed by something in another window
  entirely. That is not obviously wrong — it is how one Oko's rename reaches another one
  today (§2.10) — but it is a capability §1.1 never considered, because §1.1 is written about
  what the *table* shows.
  **The honest position is that this was not decided, it was inherited**: the id-addressed
  path came from the dashboard, where every id came from Oko's own window and the question
  could not arise. Three answers are open — scope both to the own window, scope neither and
  say so in §1.1, or scope `--set-name` and not `--activate` on the asymmetry above. **The
  third is the one that needs the most argument and is therefore the one to be suspicious
  of.**

  **Measured 2026-08-17 (gate check 11), so this is not a reading of the code: both cross.**
  Against a scratch second window, `oko --set-name` returned 0 — and
  `src/iterm/client.rs:set_variable` bails on any status that is not `OK`, so iTerm2 accepted
  a write to a session in a window the caller cannot see — and `oko --activate` moved focus
  into that window. Neither command is scoped anywhere in the path, and the capability is
  live today rather than latent. **The observation does not decide it**, which is the point of
  taking it separately: what it removes is the possibility of settling this by arguing about
  what the code probably does.
- **OQ-12 — Should a row carrying a status publish `job` alongside it?** **RESOLVED 2026-08-17
  by measurement — no — and the question's own premise was false.**

  **No, on stronger grounds than OQ-7 gave.** A Claude pane's `jobName` is not unstable, it is
  **invariant**. Claude Code spawns its tools without handing them the tty's foreground process
  group, so the pane's deepest foreground job stays the agent process throughout. Measured with
  `probe watch`: 38 minutes over seven panes, with four Claude status transitions in that
  window including a `working` carrying a `Bash` tool, plus a deliberate 76-second tool call in
  a watched Claude pane spawning `find` and `python3` — **zero `jobName` events**, against a
  control that fired (`probe`'s own startup moved its pane's job at 0.373 s). So `job` on such
  a row would repeat one constant forever. There is no version of the field that names the
  work, which retires the "does it track the tool or thrash" framing: it does neither.

  **The premise was wrong too, and that is the more expensive half.** This question asserted
  the omission "is why a consumer cannot draw a process and a status on one card". A consumer
  always could. What the consumer wanted beside the status was the constant word `claude`,
  which schema 1 has published since Phase 5 as `claude: true`, and which the dashboard's own
  table derives the same way — `src/ui.rs:render_row` draws the literal `claude` because a
  status file exists, never because of a process name (OQ-2). Nothing was blocked, and the
  card needed a rendering change in the consumer rather than a field here (`Ivapo/PanEx#4`).
  **So: no `schema: 2`, and no phase.**

  Where the correction landed: `rules/follow-stream.md` and `src/follow.rs:row_json` now say
  invariant rather than unstable, and OQ-7's resolution carries a dated `CORRECTED` note —
  it had borrowed OQ-2's within-session evidence, which was measured on a *non-Claude* pane,
  onto Claude rows it does not reach. OQ-2 itself is correct as written and untouched.

  **CORRECTED 2026-09-19 (Phase 10, on the live text below rather than on the resolution).**
  The original question's last sentence states a general rule — "adding a field a consumer must
  ignore is not a compatible extension when the consumer's contract is 'a header you do not
  recognise draws nothing'" — and **Phase 10 reverses it** (§2.18). The reversal is measured
  rather than argued: panex-tui's `Row` carries no `deny_unknown_fields`, so an unknown key is
  dropped and the card view goes on drawing, while a `schema: 2` would blank that view until the
  consumer shipped its half — spending a working view to add one optional key. So `schema` names
  what a consumer must understand *in order to draw a row*, and a bump is reserved for a change
  that makes an old reader **wrong**: a field renamed, a meaning moved, a row shape changed.
  **The resolution above is untouched** — still no `job` beside a status, and still no schema 2
  for it. Noted here rather than left to be met cold, following the precedent this question's
  own resolution set when it put a dated note on OQ-7.

  *(design call, and it needs a measurement nobody has taken — blocks a schema 2; ~~it is why a
  consumer cannot draw a process and a status on one card~~)* Today the two are exclusive: `src/follow.rs:row_json`
  writes `claude: true` **or** `job`, never both, and OQ-7 argued that publishing a Claude
  row's `jobName` would export instability rather than information — it is a *descendant* of
  `claude` (`node` on this machine, OQ-2), it is never displayed, and it was measured moving
  within a single session. **That argument is about identity and display, and the consumer's
  question is neither.** panex-tui draws a card, not a row, and a card has room for what a
  table column did not; a human looking at three agent tabs may well want to know that one of
  them is inside a `cargo test` while it says `working`. The exclusivity is what makes that
  undrawable, and it was not chosen for the card case — the card case did not exist.
  **What is genuinely unresolved is whether the field would be information at all**, and that
  is measurable rather than arguable: sample `jobName` on a Claude row over a working session
  and see whether it tracks the tool in flight or thrashes between `node` and whatever the
  agent spawned. If it thrashes, the answer is no on the original grounds and §2.12's
  in-flight tool is the honest place for that signal instead. **A `job` that is sometimes the
  agent's real work and sometimes `node` is the bad outcome**, because a consumer cannot tell
  those apart and would draw the second as confidently as the first — §2.7 again, one layer
  out. Resolving this either way is a schema change and therefore a `schema: 2` and a phase
  of its own; adding a field a consumer must ignore is not a compatible extension when the
  consumer's contract is "a header you do not recognise draws nothing".

- **OQ-13 — Should the library half be published at all?** **RESOLVED 2026-09-02, after
  Phase 7's gate: no — the third answer, and §2.16 is the decision.** The published crate
  exposes no library surface and the binaries are the product, which is §2.13's *a stream,
  not a library* applied to the distribution rather than to the consumer. Phase 8 implements
  it; **the mechanism is what that phase's review round settles**, not this resolution.

  **Two things this question got right, and one it did not.** The costs are as stated — the
  licence lands on a stranger who wrote one dependency line, and the semver promise gets made
  by accident. And the test it named was the correct one: *what settles it is whether anyone
  wants it*, and no consumer has asked in the two weeks since §2.13 turned one down.

  **What it missed is that removing `pub` is not available.** A binary target consumes its
  own package's lib as an external crate, so the surface is public *because the three
  binaries require it* — eleven `use oko::…` sites across five files, and
  `src/iterm/watch.rs` reaching `crate::status`. This question reads as though the third
  answer were a matter of tightening visibility. It is a restructure, and that is why it is a
  phase rather than a line in Phase 7's close-out. *(design call — blocks nothing in
  Phase 7, and decides who inherits §2.15's GPL-2.0 obligation)* The crate has a lib target.
  `src/lib.rs` exports `oko::iterm` and `oko::status`, and it exists because three binaries
  share one client — not because anyone asked for a library. Publishing it makes that internal
  seam a public API on crates.io, and two costs follow that were never accepted. **The first
  is the licence**: a binary user takes GPL-2.0 code onto their disk and runs it, which
  distributes nothing; a crate that *depends* on `oko-iterm2` links the generated schema into
  its own artifact, so §2.15's obligation lands on a stranger who wrote `oko-iterm2 = "0.1"`
  and read a one-line description. **The second is semver**: `Watcher::execute` went public in
  Phase 6 for one reason (§2.14, "two would drift") and `Client` has been reshaped in three
  phases. Nothing in this document has ever promised that surface is stable, and publishing it
  is how such a promise gets made by accident. **Three answers.** Publish it as-is and accept
  both. Publish it with the lib documented as an implementation detail carrying no semver
  promise — honest, and the weakest of the three, because a doc comment is not what `cargo
  update` reads. Or give the lib no public surface at all in the published crate and let the
  binaries be the product, which is §2.13's decision — *a stream, not a library* — applied to
  the distribution rather than to the consumer, and is the answer this question expects to
  land on. **What settles it is whether anyone wants it**: §2.13 turned down a library for
  consumers on the argument that a stream degrades to nothing and a linked dependency does
  not, and no consumer has asked since.
- **OQ-14 — Which version is the first published one?** **RESOLVED 2026-09-02, at Phase 7's
  close-out: `0.2.0`, and the gate is what settled it rather than the argument below.**

  **Check 6 measured the thing this question is about, and the answer was worse than
  predicted.** The old build and the new one, run against the same window, produced captures
  that were **byte-identical — header included**. Not "two artifacts answering to one number"
  as an inference from reading `src/follow.rs:header_line`, but two artifacts that a consumer
  holding both streams cannot separate by any byte either of them writes. `--version` prints
  the same nine bytes from both. That is the collision this question raised, observed rather
  than reasoned about, and it is what tipped a question that had been genuinely balanced.

  **The argument against was real and is what the resolution pays.** `0.2.0` does imply a
  feature release, and Phase 7 adds three flags and a rename that no existing user asked
  for. It is accepted because the asymmetry this question already named is decisive: a
  version can be bumped and cannot be un-published, so the cost of being wrong here is one
  misleading minor number, against a permanent inability to tell a crates.io artifact from a
  local build. **Every `0.2.x` came from crates.io** is a fact worth one overstated bump.

  What it costs, stated exactly: one changed string in a header line
  (`{"oko":"0.2.0","schema":1}`) that `rules/follow-stream.md` documents a consumer as
  ignoring except for `schema`. **No schema bump** — `schema` stays `1`, no row field moves,
  and panex-tui, which has been reading that line since 2026-08-16, is unaffected by
  construction. Check 6 was re-run after the bump and the only difference between the two
  captures is that field, which is what the check permits and now, for the first time, has
  something to permit.

  *(design call — blocks nothing;
  decides one string a consumer may already have parsed)* `0.1.0` is not just the manifest,
  it is the first line of every `--follow` stream (`src/follow.rs:header`, which reads
  `CARGO_PKG_VERSION`), and `rules/follow-stream.md` documents that line as naming the build.
  panex-tui has been reading it since 2026-08-16. **Publishing `0.1.0` reuses a version string
  that already means "a build from Ivapo/oko" for something that now also means "the crates.io
  release"**, so two different artifacts answer to one number and neither `--version` nor the
  stream header can tell them apart. **Publishing `0.2.0` instead** costs one changed string in
  a header a consumer is documented to ignore except for `schema`, and buys a clean boundary:
  every `0.2.x` came from crates.io. The argument against is that `0.2.0` implies a feature
  release and Phase 7 adds three flags and a rename. **This question is cheap to get wrong in
  one direction only** — a version can be bumped and cannot be un-published — so the phase's
  gate records what the header says rather than assuming it.
- **OQ-15 — Does `jobName` stay `hx` for the life of a Helix session?** **RESOLVED
  2026-09-17, during Phase 9's review round: yes — it is set once and never moves.** Measured
  with `NOTIFY_ON_VARIABLE_CHANGE` on `jobName` over a Helix driven through the API in a
  scratch window: **one event, `"hx"`, at 135 ms, and none after it** — not when
  rust-analyzer started and indexed this repo, not on `:lsp-restart`, not on
  `:run-shell-command sleep 3`, which puts a real child in the foreground. Two live panes
  seen independently in the same round agree: both read `jobName` `hx`, one over
  `deepestJob` `node` (pyright), the other over `deepestJob` `rust-analyzer-pr`. **So the
  gate key is sound, and §2.2 is what the measurement contradicts** — that section says
  `jobName` is the *deepest* foreground job, which would have made these panes read `node`
  and `rust-analyzer-pr`; `deepestJob` is the variable that does that, and `jobName` hides
  helper subprocesses, as iTerm2's own documentation says. §2.2's sentence gets a dated note
  at this phase's close-out. **OQ-2 is untouched**: it rules `jobName` out as an *identity*
  test for Claude rows, which nothing here revisits — a Helix row is gated on the job name
  precisely because no file, hook or variable reports Helix's identity at all (§2.17).
  *(needs measurement — blocked Phase 9)* Phase 9 subscribes and reads only while it does, so
  a job that flips to a
  child turns the file off and back on, and a session that never reads `hx` never gets one.
  **§2.2 predicts it flips**: it says `jobName` is the *deepest* foreground job, and Helix
  starts its language servers as children. **One measurement says otherwise**: a Helix pane
  running `pyright-langserver` read `jobName` `hx` and `deepestJob` `node` (2026-09-17), which
  fits iTerm2's own description of `jobName` as hiding helper subprocesses and does not fit
  §2.2's sentence. One language server is not the claim. Measure with `oko-probe watch` over a
  Helix session on this repo — rust-analyzer starting, running and restarting (`:lsp-restart`)
  — plus a `:sh` command, counting `jobName` events. A brief flip during `:sh` is tolerable,
  since the row returns within one read. **If `hx` holds**, §2.2 gets a dated note at Phase 9's
  close-out rather than now, because the note is only true once measured. **If a language
  server displaces it**, gating on `jobName` is the wrong key and Phase 9 is not plannable as
  written.
- **OQ-16 — How long is the quiet window, and does the 2-second ceiling fire in practice?**
  **RESOLVED 2026-09-17, during Phase 9's review round: 250 ms, and the ceiling fires only
  while a key is held or a language server is starting.** Measured against a Helix driven
  through the API, counting `NOTIFY_ON_SCREEN_UPDATE` per session:

  | what | updates | gaps |
  |---|---|---|
  | idle, nobody typing | **0** in 5 s | — |
  | five single keys, 1.5 s apart | 5 | one update per keystroke, exactly |
  | typing, ~140 ms apart | 30 | 109–142 ms |
  | a key held, ~47 ms repeat | 214 in 10 s | 15–49 ms, every one under 100 ms |
  | 3 s after release | **0** | — |
  | rust-analyzer starting, 60 s | 70 | p50 **17 ms**, p90 109 ms, max 36.9 s |

  **One bound is hard and the rest are judgement.** The window must clear the widest gap
  inside a burst — 49 ms with a key held, 109 ms at the language server's ninetieth percentile
  — or a burst is read while it is still running and read again, which is the cost this
  question exists to bound; and it cannot go under `IDLE_TICK`'s 100 ms, which the watcher
  could not honour. 250 ms takes those with margin and spends a quarter second of lag on a
  value a human reads after switching tabs. **It is deliberately above the ~140 ms between two
  keystrokes**, which means sustained typing never goes quiet and is served by the 2 s ceiling
  instead — about eight reads a minute while someone types without pause, against one per
  pause if the window sat under the typing cadence. Human pauses longer than 250 ms still read
  at the pause, which is most of them. **One keystroke is one update**, so nothing is ever read half-drawn by a
  redraw of its own — the hazard this question was raised about does not exist. The ceiling
  keeps its 2 s: the language-server burst is the only measured thing that holds the screen
  busy without a 250 ms pause, it lasts about a second, and it ends in silence rather than
  running on. *(needs measurement, then a design call — blocked Phase 9)* Measured so far: updates arrive
  per session, at gaps from 92 ms to 2.6 s from a pane edited by hand, and one update need not
  change the text (§2.17). **No window length is chosen in this document; the measurement
  chooses it.** Measure with `oko-probe screen-watch <session>…`, a timestamp per update:
  (a) how many updates one keystroke, one `:open` and one picker selection each produce, and
  how far apart — **the window must exceed the gap inside one redraw**, or a file switch is
  read half-drawn; (b) the gaps in ordinary typing, which decide how many reads a paragraph
  costs; (c) whether a held key keeps every gap below the window, which Phase 9's check 10
  relies on; (d) whether rust-analyzer starting on this repo keeps the screen updating with no
  pause as long as the window — the case the ceiling exists for. The floor is `IDLE_TICK`'s
  100 ms. The ceiling stays 2 s unless (d) gives a reason to move it.
- **OQ-17 — Does iTerm2 notify a change of `commandLine`, and in what order against
  `jobName`?** **RESOLVED 2026-09-20, during Phase 11's review round: it does, once per file
  of the loop, and `jobName`'s notification is delivered first.** Measured with
  `oko-probe watch`, now subscribing `commandLine`, over a scratch window whose second tab ran
  §2.19's loop of three files and then one mdview on its own:

  | at | notifications, in delivery order |
  |---|---|
  | the loop starts | `jobName` = `mdview`, then `commandLine` = `mdview plain.md`, same ms |
  | second file | `commandLine` = `mdview "with space.md"` — **no `jobName`** |
  | third file | `commandLine` = `mdview plain.md` — **no `jobName`** |
  | the loop ends | `jobName` = `zsh`, then `commandLine` = `-zsh`, same ms |
  | a single mdview starts | `jobName` = `mdview`, then `commandLine` = `mdview 'q"uote.md'`, same ms |
  | it quits | `jobName` = `zsh`, then `commandLine` = `-zsh`, same ms |

  **So (a) and (b) hold, and the subscription is sound**: the middle file is a notification of
  its own with no `jobName` beside it, which is fact 4 of §2.19 seen from the subscriber's side.
  **(c) is the reverse of what polling suggested**, and what it costs is now known rather than
  bounded: `src/iterm/watch.rs:Watcher::run` applies one notification per pass and emits after
  each, so in a pane whose `commandLine` is **already** subscribed, a start's `jobName` pass
  derives `file` from the previous command line — `-zsh` — and answers nothing; the next pass
  carries the new command line and the file. **One pass of plain `mdview`, and one stream line
  with `"job":"mdview"` and no `file` ahead of the one carrying it.** The first start in a pane
  has no such pass: its subscribe-then-read finds the new value already there, both variables
  having moved in the same millisecond. A quit is clean either way — the `jobName` pass clears
  `file`, and the `-zsh` that follows reaches no mdview row. A `ls` run in the same pane posted
  nothing at all, too short for `jobName`'s poll. *(needs measurement — blocked Phase 11)*
  §2.19 subscribes `commandLine` because
  fact 4 there says `jobName` does not move between two mdviews run back to back, and every
  number in that section was taken by **polling** the variable over AppleScript. Nothing in
  this repository has ever subscribed `commandLine`, and a variable iTerm2 updates without
  posting a change would leave the loop showing its first file — the failure the subscription
  exists to prevent. Settle it in Phase 11's review round, as OQ-15 and OQ-16 were settled in
  Phase 9's: add `commandLine` to what `oko-probe watch` subscribes (`src/bin/oko-probe.rs`,
  beside `path` and `jobName`), run §2.19's loop of three files in a watched pane, and record
  **(a)** whether `commandLine` events arrive at all; **(b)** whether there is one per file of
  the loop, the middle one especially; and **(c)** their order against `jobName`'s at a start
  and at a quit. **The design is indifferent to (c)**, since `file` is derived again on either
  notification; the order decides only whether a start shows a moment of plain `mdview` first.
  **If (a) fails, §2.19 is not plannable as written**, and the candidate replacement is
  `jobPid` — which the same measurement saw change on every file of the loop — subscribed the
  same way, with a `commandLine` read on each change: one round trip per mdview start rather
  than none. That would be a change to §2.19 made in the review round, before any code.
- **OQ-18 — What does `Stop`'s `background_tasks` hold, and which `status` values mean "still
  running"?** **RESOLVED 2026-10-18, during Phase 12's review round: one word, `"running"`; a
  finished task leaves the list; nothing running is `[]`, never an absent key.** Measured
  against Claude Code 2.1.303, headless (`claude -p`, Sonnet), in scratch projects whose
  `.claude/settings.json` registered a capture hook on `Stop`, `StopFailure`,
  `UserPromptSubmit`, `PreToolUse`, `PostToolUse` and `SessionEnd`, with `TERM_SESSION_ID` and
  `ITERM_SESSION_ID` unset so the real `oko-hook` wrote nothing. Each turn's `Stop` saw:

  | case | `background_tasks` at the turn's `Stop` |
  |---|---|
  | (a) nothing | `[]` |
  | (b) a `run_in_background` shell | `[{"id":"bzoff0jnj","type":"shell","status":"running","description":"Run sleep in background","command":"sleep 30"}]` |
  | (c) a `Monitor` | `[{"id":"b18qut1lj","type":"shell","status":"running","description":"sleep 20 then echo done","command":"sleep 20; echo done"}]` |
  | (d) a background subagent | `[{"id":"a7400e40a873f4913","type":"subagent","status":"running","description":"Sleep then report","agent_type":"general-purpose"}]` |
  | (e) after (b)'s shell finished and was reported | `[]` |
  | two shells, at launch / after the first / after both | two `running` entries / the second alone / `[]` |

  **The rest of a `Stop` payload**, from (b): `session_id`, `transcript_path`, `cwd`,
  `prompt_id`, `permission_mode`, `effort` (`{"level":"medium"}`), `hook_event_name`,
  `stop_hook_active`, `background_tasks`, `session_crons` (`[]` in every case) — and
  `last_assistant_message`. **These rows are Phase 12's fixtures**: the hook's tests build each
  `Stop` from the array in its row, and `"status":"running"` is the only word counted. Two
  things the reference had otherwise: **a `Monitor` is `type: "shell"`**, not `"monitor"` —
  which the count is indifferent to, since it never reads `type` — and **no `status` but
  `running` was ever seen**, so a future word for a task not yet started, or one finished and
  lingering, fails *off*: it counts as nothing, and the row reads today's `ready`. **(a) is
  also the version answer**: the field is delivered, so §2.20 is plannable as written.
  *(needs measurement — blocked Phase 12)* §2.20 reads one documented field, and the
  documentation stops at its keys. Settle it in Phase 12's review round, as OQ-17 was settled in
  Phase 11's, before any code: register a throwaway `Stop` hook beside `oko-hook` — a one-line
  command appending its stdin to a file under `/tmp` — in a **scratch session's** project
  `.claude/settings.json`, never the global one, and capture the `Stop` payload of four turns,
  each of which ends with: **(a)** nothing in the background; **(b)** one `run_in_background`
  shell running; **(c)** one `Monitor` running; **(d)** one background subagent running. Then
  **(e)** a turn ending after a background shell has *finished* and been reported, to see whether
  a finished task leaves the list or stays in it with another `status`. Record the Claude Code
  version, every `status` value seen and what it meant, and whether the key is absent or `[]`
  in (a). **The answer is a set of words, and Phase 12's hook counts exactly that set** —
  written into §2.20 and into `src/bin/oko-hook.rs` as a literal, with the payloads kept as the
  hook's test fixtures. **If the array is not delivered at all**, §2.20 is not plannable as
  written and the phase stops there: the candidate replacement is the process tree its last
  paragraph declines, and that is a decision to reopen in the review round, not one to slide
  into at implementation time.
- **OQ-19 — Does the work finishing end in a `Stop`, and what fires before it?** **RESOLVED
  2026-10-18, during Phase 12's review round, for (a) and (b): every completion wakes the agent
  into one turn, opened by `UserPromptSubmit` and closed by `Stop`. (c) is left to gate check
  10**, being interactive-only and deciding nothing but a sentence. Measured in OQ-18's runs:

  | what ended | the woken turn's events, in order |
  |---|---|
  | a shell, `sleep 30` | `UserPromptSubmit` (prompt `<task-notification>…`), `Stop` with `[]` |
  | a `Monitor` whose command exited | the same |
  | a `Monitor` at its `timeout_ms` of 15 s, over `sleep 120` | the same; the notification reads "Monitor expired after 15s with no events delivered" |
  | a background subagent | **before** it: the subagent's own `PreToolUse` / `PostToolUse` (`Bash`), each carrying `agent_id` and `agent_type`; then `UserPromptSubmit`, `Stop` with `[]` |
  | two shells, 15 s and 45 s | one woken turn per shell; the first's `Stop` still lists the second |

  **So the design holds, and one sentence of §2.20 was wrong**: it expected a woken shell turn
  might fire no `UserPromptSubmit` and read `background` throughout; it reads `working`. The
  subagent row is the finding the round did not expect, and §2.20 now states it. **Headless,
  not interactive** — gate checks 2–6 are where the interactive session is seen to agree.
  **(c) RESOLVED 2026-10-18, at Phase 12's close-out, by gate check 10: nothing fires.** A shell
  stopped from `/tasks` leaves the list silently; no hook runs until the human's next prompt,
  and the `Stop` that ends it lists nothing. §2.20's first hole now says so.
  *(needs measurement — blocked Phase 12)* §2.20 clears `background` on the `Stop` that ends the turn a
  finished task wakes, and the reference states neither that a shell's or a monitor's completion
  starts a turn nor which hooks that turn fires. Measured in the same round with the same
  capture hook, extended to `UserPromptSubmit` and `PreToolUse`: **(a)** a background shell
  finishing — whether a turn starts, whether `UserPromptSubmit` fires for it, and whether it ends
  in a `Stop` whose list no longer holds that shell; **(b)** a `Monitor` reaching its `timeout_ms`
  deadline, the same three; **(c)** a human stopping a running shell from `/tasks` — whether
  anything fires at all. **(a) and (b) decide whether the design holds**: a completion that
  wakes the agent and ends in no `Stop` leaves every such row `background` until a human acts,
  which is today's lie inverted. **(c) decides only how the first hole in §2.20 is worded.**

- **OQ-20 — What can a hook see of where its session runs, and what tells the cases apart?**
  **RESOLVED 2026-12-05, before Phase 13 was written: nothing of its own; its Claude's session
  leader's parent.** Measured with a capture hook added by `--settings`, never to the global
  file, each Claude handed a made-up `TERM_SESSION_ID` so that what the real `oko-hook` wrote
  landed on no tab. The hook process: no terminal on 0–2, `/dev/tty` "Device not configured",
  its own session, `CLAUDE_PID` naming its parent. §2.21's table is the result, taken with
  `claude -p` under `script`, `screen` and `tmux`, with `claude --bg` from this repository, and
  with a C reader over the live processes for the five hand-started sessions and the VS Code
  rows. Every capture's `TERM_SESSION_ID` reached the hook intact,
  and a variable set on the `claude --bg` command line reached its hooks, with no daemon
  already running. **Interactive hooks were not
  captured separately**: the documented behaviour and the five live sessions' structure are what
  stand for them, and Phase 13's gate check 1 is where one is seen to pass.
- **OQ-21 — Does a VS Code integrated terminal inherit the launching tab's `TERM_SESSION_ID`?**
  **RESOLVED 2026-12-05, by gate check 5: yes.** `echo $TERM_SESSION_ID` in the integrated
  terminal of a VS Code launched with `code .` printed the launching tab's own value, so 0.5.0
  wrote a `claude` run there onto that tab. A `claude` there had `Code Helper` as its session
  leader's parent, as the shell did. *(needs measurement — blocks nothing; Phase 13's gate check 5 records it)* VS Code's main
  process and its helpers carry it (read 2026-12-05); the integrated terminal's `zsh` would not
  show its environment to `ps`. The rule does not turn on the answer: that shell's session
  leader is parented by `Code Helper`, so a `claude` there is refused either way.
- **OQ-22 — Should a Claude started by something that stays in the pane's session be refused?**
  *(design call — blocks nothing)* An MCP stdio server shares its Claude's POSIX session and
  terminal (measured 2026-12-05), so a Claude it spawned without detaching would pass §2.21's
  rule and write over its parent's file. Not observed, and not one of the reported cases.
  Refusing it means recognising a Claude among `C`'s ancestors, and the native build's process
  name is its version number (`2.1.337`), so there is no stable name to match. Left open until
  something does it.

- **OQ-23 — What links a tab to the background session its conversation became?**
  **RESOLVED 2026-12-23, before Phase 14 was written: `parkedJobId` in the tab's session file,
  equal to `jobId` in the background process's.** §2.22's table is the result; the process's own
  file at `SessionEnd`, and what a nested `claude -p` inherits, were measured in the review round. Undocumented, so
  it is re-measured whenever a moved tab stops updating.
- **OQ-24 — Should a tab displaying some *other* background session show that one's status?**
  *(needs an external fact — blocks nothing)* Opening a different session from agent view, or
  `claude attach` from a shell, leaves no link in the session files. The first tab reports its
  own conversation, the second no status. Left open until Claude Code records it or someone
  wants it.

- **OQ-25 — What do the hooks say about background work across a `/clear`?** **RESOLVED
  2026-12-24, before Phase 15 was written:** nothing at the clear itself; the next `Stop` lists it;
  and a task that finishes wakes the new session, be it a shell, a `Monitor` or a subagent, the
  last two measured in the review round. (`background_tasks` now gives a `Monitor` the type
  `"monitor"`, where OQ-18 found `"shell"`; the count never reads it.)
- **OQ-26 — Does background work survive `/resume` inside a running `claude`?** *(needs
  measurement — blocks nothing)* If it does, the tab reads `ready` until the next `Stop`, as
  `/clear` did. Not reported by anyone.

- **OQ-27 — What says that a human has answered a permission prompt?** **RESOLVED 2026-12-29,
  before Phase 16 was written: no hook; `status` in Claude Code's session file.** §2.24's table is
  the result. Undocumented, so it is re-measured whenever an approved command reads `waiting`.
- **OQ-28 — What does the session file say in the cases not measured?** *(needs measurement —
  blocks nothing)* **(a)** An MCP elicitation, form and URL: it shows `waiting` as today until
  measured. **(b)** ~~A *no* while background work runs.~~ **RESOLVED 2026-12-29, in Phase 16's
  review round: `shell`**, as three live sessions said whose status files held a `background`
  count. **(c)** Whether it says `waiting` while a sibling's
  `PostToolUse` writes `working` over a live prompt, the hole §2.3 left unsettled: with two
  subagents' prompts open it did stay `waiting`, so it could close that too.
- **OQ-29 — Should `Interrupt` be registered?** *(design call — blocks nothing)* §2.3 records that
  a user's Esc fires nothing. The reference now lists `Interrupt`, and 2.1.358 fired it both for a
  refused prompt (`reason` `permission_denied`) and for an Esc in the middle of a tool (`stop`),
  measured 2026-12-29. Registered, it would make the second read `ready` at once instead of
  `working` until it goes stale. It needs a settings block everybody pastes again, so it is not in
  Phase 16.

## 4. Implementation phases

Strictly sequential. Phase 2 cannot be planned until Phase 1 has chosen a transport;
Phase 3 merges into the table Phase 2 builds.

### Phase 1 — transport spike: reach the iTerm2 API from Rust
*Produces the observable: **no**, and this is the argument. Every later phase is keyed to
an answer that does not exist yet — §2.1 establishes only where the endpoint is not, the
API is disabled on this machine, the authorization handshake is uncharted, and §2.4's
identity claim is unverified. A phase that bundled this spike with the table would be a
phase whose later bullets could not be planned until its first bullet had been run, which
is not one plan-mode pass. Its output is a throwaway-grade probe and a decision recorded
in §3, not a user-facing artifact.*

- **Scope:**
  - `cargo init` the crate: `Cargo.toml`, `src/main.rs`, ratatui not yet a dependency.
  - Document, in `rules/iterm-api.md`, the human steps to enable the API and what the
    authorization prompt asks — a second person must be able to reproduce the setup.
  - A minimal non-TUI binary (`src/bin/oko-probe.rs`) that connects to the API by whichever
    transport OQ-1 selects, and does exactly three things, **in this order**:
    1. **Establishes the join key.** Prints its own `TERM_SESSION_ID`, and beside it the
       identifier the API gives for the same pane, so the two can be compared by eye
       rather than by a match/no-match verdict. If the UUID is not it, works down §2.1's
       fallbacks — tty device, then the `wNtMpK` prefix — and prints which one joins.
    2. **Enumerates**, using that key to scope to Oko's own window: one line per session,
       with session id, working directory, and foreground job name.
    3. **Activates**, given a session id as an argument.
  - Record in §3: OQ-1's resolution — endpoint, enablement, authorization, chosen
    transport — the join key from step 1, and what was observed about subscribing to
    variable changes (OQ-3). Correct §2.4 if the join key is not the UUID.
  - No table, no ratatui, no selection, no key handling, no status files.
- **Exit gate:** Setup is **two** iTerm2 windows. The first holds Oko's own tab plus
  three others — an interactive `zsh` in `~/dev/main/oko`, an interactive `zsh` in
  another directory, and `nvim`. The second holds at least one tab, and exists so that
  "scoped to my own window" is distinguishable from "listed everything"; with one window
  the two are the same output. All four checks pass:
  1. **Identity.** The probe names the identifier that joins its own pane to an API
     session, and that identifier resolves to its own pane. Passing does **not** require
     the answer to be the `TERM_SESSION_ID` UUID — any of §2.1's candidates counts, and
     which one it was is the phase's deliverable. The check **fails** only if none of
     them joins, and that is an escalation to a human, not a Phase 2 problem: §2.4's
     status join and §2.5's navigation both rest on there being such a key.
  2. **Scoping.** The probe prints exactly four lines — the three tabs plus its own — and
     **no line from the second window**.
  3. **Values.** Each line's directory equals `pwd` run in that tab. Each line's
     foreground job name equals the **basename** of that tab's deepest foreground process:
     `zsh`, `zsh`, `nvim`. (Basename, because macOS `ps -o comm=` prints a full path:
     `/bin/zsh`, not `zsh`. These tabs deliberately have no child process tree, so "the
     foreground process" has one unambiguous answer; a Claude tab does not, which is
     OQ-2.) For the probe's **own** line, either `zsh` or the probe's binary name is
     accepted — iTerm2 refreshes its process cache on a poll, so a probe that connects
     and enumerates quickly can legitimately still be reported as its parent shell, and
     that is the one literal here that could fail a correct implementation.
  4. **Activation.** Passing the `nvim` line's session id back to the probe makes that
     tab the focused tab, and raises the first window if the second was focused.
- **Close-out:** seeds `rules/iterm-api.md` — endpoint, how a human enables the API,
  **how the per-process authorization works including how to revoke or reset a grant**
  (the permissions list is resettable, and a second person whose prompt does not reappear
  otherwise has an unattributable failure), the chosen transport, the join key from
  check 1, and the variables and operations Oko uses. Resolves OQ-1 in §3, records what
  OQ-3 observed, and corrects §2.4 if the join key is not the UUID. Commit plan and
  reconciliation step are stated in the phase's plan, per `CLAUDE.md`.

### Phase 2 — live tab table with Enter-to-jump
*Produces the observable: **yes** — a live, navigable dashboard for every session in the
window. It is the observable minus its status column, and it is the first phase a human
can use.*

- **Scope:**
  - A client module (`src/iterm/mod.rs` and below) wrapping Phase 1's proven transport:
    connect, resolve Oko's own window, enumerate its sessions, subscribe for changes,
    activate a session by id. **Phase 1 proved the protocol, not the shape.** Its client is
    blocking and one-shot, and Phase 2 is the first code to serve terminal input and socket
    notifications at once, so it needs a reader thread and a channel (or an equivalent).
    Two things Phase 1's `Client::call` does that a Phase 2 client must not: it drops any
    frame whose id does not match the request it is waiting on — which in Phase 2 silently
    eats a notification arriving during an activate or a variable read — and it never
    issues a request after subscribing, so that interleaving has never run.
  - A ratatui table over those rows: tab index (§2.8), process, directory (§1's sketch,
    without the status column). Up/down selection, Enter activates, `q` quits. The process
    column shows `jobName` as iTerm2 reports it, **truncated to 16 bytes** — the column
    displays what the API gives rather than repairing it.
  - Rows track reality: a session opened, closed, split off, **reordered**, or `cd`-ed
    into a new directory is reflected without restarting Oko. **Mechanism: subscribe, per
    OQ-3's resolution** — and it takes two subscriptions, not one, because the per-session
    ones cannot see the table's shape:
    - `NOTIFY_ON_VARIABLE_CHANGE`, per session *and* per variable, for `path` and
      `jobName`. A session that appears later is covered only if Oko subscribes it on
      arrival; getting that wrong yields a row that is permanently stale and looks correct.
    - `NOTIFY_ON_LAYOUT_CHANGE` for the shape of the window, and it is the one that makes
      the `tab` column live. **Dragging a tab creates no session, terminates none, and
      changes no session variable**, so an implementation built only from the bullet above
      shows a stale tab column and nothing tells it to look again. Its payload is a whole
      `ListSessionsResponse`, so the new tab order arrives inside the notification. The
      same path places a session that appears later, because `NewSessionNotification`
      carries a `session_id` and nothing else — no window, no tab — so it says a session
      exists without saying whether it is even in Oko's window.

    **This puts the most weight on the least-measured notification.** Phase 1 saw
    layout-change fire, but its recorded observations of a tab opening and closing are of
    `NOTIFY_ON_NEW_SESSION` and `NOTIFY_ON_TERMINATE_SESSION`; that layout-change also
    covers split and reorder is inference from its payload, not something anyone watched.
    Checks 1, 5 and 7 fail visibly if it turns out narrower, and the remedy is one more
    subscription rather than a redesign — so this is stated to be caught, not to be feared.
  - **What happens when the row set changes under a selection.** Closing the selected row,
    or any row above it, must not leave Enter pointing at a different session than the one
    highlighted: a wrong jump is the failure §2.7 argues is worse than no answer at all.
    Rows are ordered by tab index then position within the tab, and a session missing
    `path` or `jobName` renders as `-` rather than as an empty or omitted row.
  - No status column, no hook machinery, no status files.
- **Exit gate:** **Two** windows, for the reason Phase 1's gate gives — with one window,
  "scoped to my own window" and "listed everything" are the same output, and §1.1's
  no-cross-window non-goal goes untested. The first holds four tabs: an interactive `zsh`
  in `~/dev/main/oko`, an interactive `zsh` elsewhere, `nvim`, and Oko itself. The second
  holds at least two tabs. **Oko is started before any of the checks and restarted for
  none of them** — every check below is a liveness check, which is the whole difference
  between this phase and Phase 1.
  1. Splitting the `nvim` tab into two panes **while Oko is running** produces **five
     rows**, and the two rows from the split tab **share one tab index** (§2.8).
  2. **No row from the second window appears**, at any point during the run.
  3. The `tab` column matches the numbering iTerm2 shows in its **own tab bar** — checked
     after dragging a tab to a new position, which is the case that distinguishes display
     order from creation order and the one property §2.8 leaves unverified. A check that
     the two split rows merely share a number passes for sources §2.8 has ruled out. **If
     it fails, stop and escalate rather than substitute a source**: §2.8 ruled the other
     two out, so a failure here means the API offers no tab numbering that matches what a
     human sees, and what to show in that column becomes a design question rather than an
     implementation one.
  4. Each row's directory equals `pwd` in that pane; each row's process equals `jobName`
     for that pane, by the same rule and the same unambiguous choice of tabs as Phase 1's
     gate. (Not "the basename of the deepest foreground process": that is what `jobName`
     approximates, but it is truncated to 16 bytes, so the two differ for any longer name.
     These tabs are chosen so they do not.)
  5. `cd` in one pane, run a long-running command in another, and close a third tab —
     **not the `nvim` tab and not Oko's own**, which checks 6 and 7 still need: all three
     rows correct **within 2 seconds**, measured by stopwatch from the keystroke.
     Both variables are exercised deliberately — the only latency Phase 1 measured is
     `jobName`'s ~0.6 s of poll skew, and `path` has no recorded number, so this check is
     where it gets one. Record what the stopwatch said.
  6. Enter on the `nvim` row makes that tab the focused tab, and Enter on a row of the
     split tab focuses **that pane**, not merely the tab.
  7. With a row selected, close the tab **above** it: the highlight still names the same
     session it named before, and Enter jumps there rather than to a neighbour.
- **Close-out:** seeds `rules/dashboard-ui.md` (the table, the key bindings, the refresh
  path) and updates `rules/iterm-api.md` for anything the client learned — including
  **re-pointing its `sources` at `src/iterm/`**, and saying whether `src/bin/oko-probe.rs`
  survives the phase. Left alone, that rule regenerates from a throwaway spike and the
  linter cannot see it, because `probe.rs` still exists. It sits close to its cap — which
  has been raised twice already as measurements landed — so the update raises it again or
  cuts, deliberately, and says which. Resolves OQ-3 in §3. **User-facing
  documentation is part of this phase**: Phase 2 is the first phase a human can run, and
  there is no README — a second person needs to know how to start Oko and that the API
  must be enabled once (`rules/iterm-api.md`). Write it or log the gap; §6 allows either,
  and silence is not one of them.

### Phase 3 — Claude Code status from hooks
*Produces the observable: **yes** — it completes it. The status column is the column the
project exists for; Phase 2 is the frame it hangs in.*

- **Scope:**
  - ~~Resolve OQ-2 and OQ-4 during this phase's review round, not during implementation.~~
    Both resolved 2026-08-15, in that round. What they settled is built here.
  - **The hook: a second binary in this crate, `src/bin/oko-hook.rs`.** It reads Claude
    Code's JSON on stdin (`session_id`, `hook_event_name`, and **`notification_type`** —
    without the third, the two `Notification` rows of §2.3's table are indistinguishable at
    the hook and write opposite statuses), reads `TERM_SESSION_ID` — then
    `ITERM_SESSION_ID`, the same two names in the same order as
    `src/iterm/watch.rs:resolve_own_session`, or a pane exporting only the second joins on
    Oko's side while the hook silently writes nothing — and writes one file per iTerm2
    session. A binary rather than a shell
    script because parsing that JSON in shell needs `jq`, which is present here and
    guaranteed nowhere, and because the crate already ships a second binary.
    - Path: **`~/.oko/status/<iterm-uuid>.json`**, absolute — a hook runs with `cwd` set to
      whichever project *that* session is in, so nothing relative and nothing under
      `$CLAUDE_PROJECT_DIR` resolves to this checkout.
    - Contents: iTerm2 session UUID, Claude session id, status, and an RFC-3339 timestamp.
    - Written **temp-file-plus-rename in the same directory**, because Oko reads it
      concurrently. The rename is also what makes the directory's mtime move on every
      write, which is what the reader below watches.
    - Writes nothing to stdout (§2.3), and exits 0 on every path including its own errors.
      A hook that fails must not be visible in someone's Claude session.
  - Registration for **every row of §2.3's table** — that table is the referent, and a
    count restated here is a number that rots — in `~/.claude/settings.json`, which
    has no `hooks` key — with the **absolute** path of the installed binary. Since the
    settings file is outside this repo, `oko-hook --print-settings` emits the exact JSON
    block to paste, and `README.md` documents the step. Oko does not edit that file itself.
  - **Reaching the table** (`src/iterm/watch.rs`, `src/ui.rs`). The shipped program is
    purely event-driven — `src/ui.rs:run` blocks on `events.recv()` and the only producer
    is the watcher — so the status directory needs an event source, and there is none.
    Mechanism: the watcher already wakes every 100 ms to check its command channel
    (`src/iterm/watch.rs:IDLE_TICK`); on that tick it **stats the status directory** and
    re-reads it only when the mtime moved, then emits a snapshot if the merged view
    changed. **This is not the polling OQ-3 ruled out** — that answer is about iTerm2's
    API, which still pushes; this is one `stat` per tick against a local directory, and a
    filesystem-notification crate would be a dependency and a second event source for no
    gain a stopwatch can see.
  - **Where status lives.** The watcher owns a `HashMap<session id, Status>` beside its
    rows, and `Watcher::snapshot` merges it in: `Row` gains a `status` field that is filled
    at snapshot time, so `self.rows` carries `None` there and `rescan`'s `rows != self.rows`
    is left doing exactly the job it does today. **Status changes are therefore caught by
    the tick's own comparison of the merged view, not by `rescan`'s** — one sentence worth
    being precise about, because the two mechanisms look interchangeable and only one of
    them ever sees a status move. `src/ui.rs` gains a fourth column without gaining a
    second source of truth. The columns become `tab · process · status · where`, the status
    cell carrying the glyph and the word as §1's sketch draws them — that sketch's header
    line predates the column and names three, and the phase's layout is what governs. The
    process column renders the literal `claude` for any row carrying a status (OQ-2), which
    is a **deliberate change to `rules/dashboard-ui.md`'s current claim** that the column
    shows `jobName` verbatim.
  - Staleness and deletion, per OQ-4's three mechanisms. `OKO_STALE_AFTER` is read from the
    environment (default 10 minutes) so the gate can exercise the rule in seconds.
- **Exit gate:** **One window, three tabs**: two Claude Code sessions (A and B) and Oko
  itself — Oko's own tab is not optional, and omitting it fails every check for a correct
  build. Oko is **started before the checks and restarted for none of them**, as in Phase
  2, because every check below is a liveness check. Run with `OKO_STALE_AFTER=10s`.
  1. Submitting a prompt in tab A flips A's row to `working` within 2 seconds, and **B's
     row does not change** — the cross-talk check, and the one most likely to fail.
  2. A tool-permission prompt in tab A flips A's row to `waiting`. **Do not answer it
     immediately**: the notification is documented to fire about six seconds after Claude
     stops seeing typing, so a checker who answers in three seconds sees no `waiting` at
     all and fails a correct implementation. This is the one literal here that can do that.
  3. **Approving that permission flips A back to `working` within 2 seconds.** Nothing
     announces a granted permission, so an implementation built from the seed's three
     events reads `waiting` for the rest of the turn — a status that lies, which is what
     §2.7 rejects screen-scraping to avoid.
  4. Turn completion in tab A flips A's row to `ready`.
  5. Driving B through the same transitions moves only B's row.
  6. Both rows read `claude` in the process column, not the descendant job name iTerm2
     reports for them (§2.2, and OQ-2's correction: `node` on two of four tabs measured and
     `rust-analyzer-pr` on the other two — whatever happens to be deepest at that instant).
  7. **Submit a prompt in A and press Esc a second later**, while `working` is still fresh —
     interrupting a turn that has been quiet longer than `OKO_STALE_AFTER` would find the
     row already stale and test nothing. Nothing fires on the Esc, so A's row is left saying
     `working`; within 12 seconds it must stop, and render `◌ stale`.
  8. Closing tab A removes its row, and **within 2 seconds `~/.oko/status/` contains no
     file named for A's iTerm2 session id** — checked with `ls`, because the previous
     wording ("leaves no status behind that could reattach") named no observation and was
     vacuous under the confirmed join key: a reused pane gets a new UUID, so a stale file
     cannot reattach whether or not anything ever deletes it. Every candidate resolution of
     OQ-4, including doing nothing, passed it.
  9. **Leave B untouched for two minutes after its turn ends.** Its row still reads `ready`
     and never flips to `waiting`. This is the only check that sees `idle_prompt` (§2.3);
     checks 1–8 all complete within seconds and none of them looks again at t+60 s.
- **Close-out:** seeds `rules/claude-status.md` (the hook binary and its events, the status
  file path and format, the identity join, deletion and staleness). Updates
  `rules/dashboard-ui.md` for the new column **and for the claim this phase invalidates** —
  it currently says the process column shows `jobName` verbatim, which stops being true for
  a row with a status. Both target rules sit near their caps (`dashboard-ui` 51/55,
  `iterm-api` 93/95) and `max_lines` is a hard linter check, so this close-out **raises or
  cuts deliberately and says which**, as Phase 2's did. `README.md` is user-facing here
  twice over: the hook install step is part of this phase rather than a follow-up, and its
  "What it does not do yet" section is written for exactly this phase and stops being true.
  Updates the `CLAUDE.md` observable line **and §1's own sentence and sketch**, both of
  which name three statuses and neither of which mentions a stale one.

### Phase 4 — what a row says: a name, and how long it has said it
*Produces the observable: **yes** — it is the first phase that makes §1's own sentence true.
That sentence promises "an agent that has been waiting twenty minutes"; the shipped table
shows `● waiting` and no minutes, so the one number the example turns on has never been on
screen. Naming is the same failure in the other column: `where` distinguishes agents only
when their directories happen to differ, and the case §1 exists for is several agents at
once, which is exactly when they often do not.*

- **Scope:**
  - ~~Settle OQ-5 and OQ-6 during this phase's review round, not during implementation.~~
    Both settled 2026-08-15, in that round. OQ-5 was measured by
    `src/bin/oko-probe.rs:var_spike`, which the round added and which stays as a diagnostic;
    `src/iterm/client.rs:set_variable` is the write path it proved and the one this phase
    builds on.
  - **The name** (`src/status.rs` or a new `src/name.rs`, `src/iterm/watch.rs`, `src/ui.rs`).
    `Row` gains a `name` field, filled at snapshot time beside `status` — the same discipline
    §2.10's derived default requires, since a stored default is the bug. Resolution order is
    two lines: the session's `user.okoName` if set, else the last component of `path`, else
    `-`. The `where` column keeps showing the full path; the name does not replace it.
  - **Renaming** (`src/ui.rs`, `src/iterm/watch.rs`, `src/iterm/client.rs`). `r` on the
    selected row opens an inline edit prefilled with the current name; `Enter` commits, `Esc`
    cancels. **This is the first modal state Oko has**, and the whole of the mode is that
    while it is open `q` does not quit, `Enter` does not jump, and `↑↓` do not move the
    selection.
    **The commit path is not `src/ui.rs`'s to walk.** `src/main.rs:run` moves the `Watcher`
    — and with it the only `Client` — into the socket thread, so the UI reaches iTerm2 only
    through `Cmd`. Committing is therefore a new `Cmd::Rename(session_id, name)`, handled in
    `Watcher::run` beside `Cmd::Activate`, which calls
    `src/iterm/client.rs:set_variable` and updates **the watcher's** rows. Updating the UI's
    own snapshot copy instead would show the new name for one frame and lose it at the next
    emission, which looks like a flaky rename rather than the misplaced write it is.
    Committing an **empty** name sets the variable to JSON `null`, which unsets it (OQ-5,
    measured) and returns the row to its derived default — that is the only way back, so it
    is not optional.
  - **The age** (`src/status.rs`, `src/ui.rs`). One function from a `Duration` to a bucket:
    `None` under 5 minutes, then `>5m`, `>10m`, `>30m`, `>1h`. Rendered in the status cell
    after the word, on all four statuses (§2.11). The bucket is part of what
    `src/iterm/watch.rs:emit_if_changed` compares, or a row crossing a boundary never
    reaches the screen — which is the one way to build this that looks right and is dead.
  - **The columns become `tab · name · process · status · where`.** `name` goes left of
    `process` because it is the more specific answer to "which one is this", and the header
    row gains it. The status column widens from `Constraint::Length(10)` to **`Length(14)`**,
    which is the widest cell the ladder can produce: `◐ working >10m` and `● waiting >10m`
    are both 1 + 1 + 7 + 1 + 4 = **14** cells — the glyphs are East-Asian-Ambiguous and score
    1, which the shipped `Length(10)` holding `● waiting` (9) already demonstrates. **Count
    this rather than trusting it**: at 13 ratatui truncates silently, `>10m` renders `>10`,
    and gate check 7 fails against a correct bucket function. `src/ui.rs`'s other widths are
    unchanged.
  - **The tool in flight** (`src/bin/oko-hook.rs`, `src/status.rs`). **`PreToolUse` records
    `tool_name` in the status file; every other event in §2.3's table writes the field empty**
    — §2.12 argues why that total rule is the design and not a shortcut. A status carrying a
    tool ages against `OKO_TOOL_STALE_AFTER` (default 45 minutes, OQ-6) rather than
    `OKO_STALE_AFTER`. Both are read from the environment so the gate can exercise either in
    seconds.
  - **An emission log, for check 9** (`src/iterm/watch.rs`). §2.11's quietness is the one
    property of this phase that a human watching the screen cannot verify — a redundant
    redraw of identical content is invisible. Under `OKO_DEBUG_EMITS`, `emit_if_changed`
    **appends one line to `~/.oko/emits.log`** every time it actually emits.
    **It is a log and not a counter reported on exit**, and that is the whole design
    constraint: check 9 needs two readings sixty seconds apart *from one running process*, so
    an exit-time total would require two runs whose counters both start at zero — comparing
    nothing. Nor is exit a place to report from: `src/main.rs:run` spawns the watcher with
    `thread::spawn` and never joins it, so anything printed as the process tears down races
    teardown and may never appear. A per-emission `eprintln!` is equally unavailable, because
    Oko owns the alternate screen. A file the running process appends to is readable from
    another tab with `wc -l`, at any moment, without stopping anything.
    **The line carries a timestamp and no row content** — `wc -l` is all check 9 reads, and
    logging *what* was emitted is the natural debugging instinct that breaks check 4, which
    greps `~/.oko/` for a row name it expects to find nowhere on disk.
  - No `--follow`, no JSON, no card layout, no panex, **and no pty test harness**. The
    harness was in this phase's first draft and was cut in review: it needs two new
    dev-dependencies, a `tests/` tree that does not exist, and a seam that does not either —
    `src/main.rs:run` calls `Watcher::connect` unconditionally, so a test would need a live
    iTerm2 with the API on and a joining pane, which is a decision about hermeticity this
    phase has no business making. It earned exactly one gate check, which the counter above
    now serves. It belongs with the phase that adds `--follow`, where a JSON stream makes
    every assertion cheap and hermetic.
- **Exit gate:** **One window**: two Claude Code sessions (A and B), a plain `zsh` tab, and
  Oko. Run with `OKO_STALE_AFTER=10s OKO_TOOL_STALE_AFTER=60s OKO_DEBUG_EMITS=1`.
  Oko is started once and restarted for **exactly one check — check 4, which is a restart by
  design and is therefore run last.** Phases 2 and 3 forbade restarts outright because every
  check there was a liveness check; here the central claim of §2.10 is that a name outlives
  the process that set it, and no check that keeps Oko running can distinguish that from a
  `HashMap`. Checks 1–3 and 5–11 are liveness checks and the old rule holds for them.
  **In tab A, pre-approve the tool that check 10 uses** — add it to that session's
  permissions before starting, or run A in a mode that does not prompt. This is not
  incidental: a tool call that raises a permission dialog writes `waiting` (§2.3), `waiting`
  is staleness-exempt (OQ-4 c), and the row would then sit at `● waiting` for the whole tool
  — failing check 10 against a correct build, while testing nothing about the clock it exists
  to test.

  **Every hand-written status file in this gate — checks 7 and 11 — must be written
  temp-file-plus-rename, or `rm`-ed first.** `src/status.rs:Store::refresh` gates on the
  *directory's* mtime, and a POSIX directory mtime moves when an entry is created, renamed or
  unlinked — **not when an existing file's contents are rewritten in place.** So a second
  pass that overwrites a file the first pass created is invisible to the reader, `refresh`
  returns early, and the new value never reaches the table. That is the mechanism §2.3
  documents and `src/status.rs:write` implements deliberately; a checker who edits in place
  records a failure against a correct build.
  1. **Every row shows a name**, and for un-named rows it is the last component of `where`:
     the `zsh` tab in `~/dev/main/oko` reads `oko`.
  2. **The derived default follows a `cd`.** `cd ~/dev/main` in that tab: within 2 seconds
     the name reads `main`. This is the check that fails an implementation which stores the
     default at first sight, and it is the commonest way to get §2.10 wrong.
  3. **A rename sticks, and stops following.** `r` on A, type `api work`, `Enter`. Then `cd`
     in A: the name stays `api work`. **Leave A named — check 4 depends on it.**
     Then, **on B**, `r`, type anything, `Enter`, and `r` again committing an *empty* name:
     B returns to its derived default. Clearing is tested on B rather than on A precisely so
     that A is still named when check 4 runs; doing both on A leaves check 4 asserting a name
     that this check deleted, and nothing between them restores it.
  4. **The rename is on the session, not in Oko.** *Run this last — it is the one check that
     restarts Oko.* Quit Oko and start it again: A still reads `api work`. And the name is
     nowhere on disk: `grep -r 'api work' ~/.oko/` finds nothing. (**Not** "`~/.oko/` is
     empty" — by now it holds A's and B's status files, which is correct and would fail that
     wording. Phase 3's check 8 was rewritten once for the same defect.) This is the only
     check that separates §2.10's storage decision from a `HashMap` in Oko's memory, which is
     why it is worth breaking the no-restart rule for.
  5. **The modal state is really modal.** With the editor open, `q` types a `q` rather than
     quitting, and `Enter` commits rather than jumping to A's tab.
  6. **No age under five minutes.** A row that has just changed status shows the word alone.
  7. **The ladder renders**, checked without waiting an hour. Hand-write status files for
     **the `zsh` tab and Oko's own session** — not A or B, whose live hooks would overwrite
     them mid-check — backdated 6 and 40 minutes, confirm `>5m` and `>30m`; then write the
     same two again backdated 12 and 90 minutes and confirm `>10m` and `>1h`. **The second
     pass must rename or `rm` first**, per the preamble: rewriting those two files in place
     leaves the directory mtime untouched and the new ages never reach the reader. Write them
     **`status: "waiting"`**, which is staleness-exempt, or `OKO_STALE_AFTER=10s` turns every
     backdated `working` into `◌ stale` and the check reads as a failure of the ladder rather
     than of the reader. Age is a pure function of the timestamp, so a hand-written one tests
     the ladder honestly — and check 8 is what proves real timestamps reach it.
  8. **A real agent ages.** Leave B untouched after its turn ends; within ~5 minutes its
     `○ ready` grows a `>5m`.
  9. **Oko stays quiet.** From another tab, `wc -l ~/.oko/emits.log`; leave every session
     alone for 60 seconds with no bucket boundary due; `wc -l` again. **The line count has
     not moved.** Both readings come from the one Oko that has been running since the
     preamble — no restart, which is what the log rather than an exit-time total buys.
     §2.11's quietness is a requirement rather than a preference, so it is a gate check
     rather than a hope, and it is counted rather than watched because a redundant redraw of
     identical content is invisible to a human — which is exactly the failure it exists to
     catch.
  10. **A tool in flight does not go stale.** In A, run the pre-approved tool from the
      preamble for 30 seconds. With `OKO_STALE_AFTER=10s`, A's row stays `◐ working`
      throughout rather than turning `◌ stale` at ten seconds. **Then interrupt the turn with
      Esc *while the tool is still running***, rather than after it finishes: once
      `PostToolUse` lands the field is cleared, and if the turn then ends normally `Stop`
      writes `ready` and nothing ever goes stale. Interrupted mid-tool, the row holds
      `◐ working` past ten seconds — which is §2.12's stated residual, observed.
  11. **The longer clock is a clock.** Hand-write a status for the `zsh` tab carrying a
      recorded tool and a timestamp backdated 90 seconds — **renaming or `rm`-ing first**,
      since check 7 already left a file there and an in-place rewrite is invisible to the
      reader (preamble). With `OKO_TOOL_STALE_AFTER=60s` it
      renders `◌ stale` rather than claiming `working` indefinitely. **An unbounded
      exemption passes check 10 and fails only here**, which is the one thing this check is
      for. (Doing *nothing* — no tool tracking at all — fails check 10 instead.)
- **Close-out:** updates `rules/dashboard-ui.md` (the name column, the age buckets, the modal
  edit, and the emission property check 9 pins down — **stating that an emission is not the
  same event as a visible change**, since `Snapshot` equality compares `Row.process` and
  `Row.path`, either of which can move without altering a rendered cell) and
  `rules/claude-status.md` (the tool
  field, and the second threshold). `rules/iterm-api.md` gains what OQ-5 measured about
  writing and watching `user.` variables — a capability nothing in the API rule currently
  describes, since Phase 1 only ever read. All three sit near their caps, so this close-out
  **raises or cuts deliberately and says which**, as Phases 2 and 3 did. `README.md` gains
  the name and the age, and its status table gains the age column. Resolves OQ-5 and OQ-6 in
  §3. §1's sketch acquires a name column and an age, and the `CLAUDE.md` observable line is
  re-read to see whether it still describes what ships — this phase adds no status value, so
  it may not need touching, and "checked, no change needed" is the answer to record if so.

### Phase 5 — a stream another program can draw
*Produces the observable: **no**, and this is the argument — the second phase of five that
does not, and it is the same argument Phase 1 made. The visible payoff is a card view inside
panex-tui, which is a different repository and a different document; this phase's own output
is an interface and the tests that hold its schema still. That is exactly the shape §3 warns
about — a well-reviewed thing nobody consumes — so the risk is named rather than waved
through: **if panex-tui's card view is never built, Oko carries a JSON mode with no reader.**
Gate check 7 requires the stream to be consumed end to end by something that is not Oko, but
**that check closes the gate, not the risk**: a reader written for the gate proves the
interface is usable, not that anyone wants it. The risk closes when panex-tui reads it, and
that is a fact about another repository which this document cannot assert.*

- **Scope:**
  - **`oko --follow`** (`src/main.rs:run`, and a serializer beside `src/ui.rs`). Newline-
    delimited JSON on stdout. **The branch is taken before `ratatui::init()`**, and nothing in
    this mode touches the terminal: no alternate screen, no key handling, no footer.
  - **The emission point is the one that exists.** `src/iterm/watch.rs:Watcher::run` already
    takes `emit: impl FnMut(Event) -> bool`, and `src/iterm/watch.rs:emit_if_changed` is
    already the single place a change is published. `--follow` supplies a different closure and
    adds no second view-building path. Two things an implementer must get right, both of which
    a plausible reading gets wrong:
    - **`Watcher::run` also takes `cmds: &Receiver<Cmd>` and returns immediately on
      `Err(TryRecvError::Disconnected)`.** There is no UI here to hold the sender, so
      `--follow` must keep one alive for the life of the process or it exits before writing
      anything.
    - **The opening snapshot has no path through `emit_if_changed`.**
      `src/iterm/watch.rs:connect` ends with `self.emitted = self.snapshot()`, so the state at
      connect can never be published as a difference — the dashboard gets it separately, via
      `src/main.rs:run`'s `let initial = watcher.snapshot()`. **`--follow` writes that same
      snapshot as its first data line**, or a panex-tui that spawns Oko behind a shortcut draws
      an empty card view until something happens to move.
  - **Detection that the reader is gone, and what actually bounds it.** `emit` returning
    `false` already stops `Watcher::run`, and a failed write to a closed pipe returns exactly
    that — Rust ignores `SIGPIPE`, so this rests on the write error, which is observed rather
    than signalled. **But `emit` is only called when something changed**, and §2.11 designs
    emissions to happen a handful of times a day, so a reader that closes the pipe and stays
    alive would otherwise leave an orphan holding a socket indefinitely.
    So `--follow` spawns **one thread that writes a bare newline to stdout every five seconds**
    and, when that write fails, calls `std::process::exit` — a closed pipe is detected within
    one interval. Two properties make so blunt an exit correct *here specifically*: this mode
    owns no alternate screen, so there is no terminal state a teardown would have to restore
    (`ratatui::restore` is on the dashboard path only), and `src/main.rs:run` already spawns
    the watcher with `thread::spawn` and never joins it, so an abrupt end is what this program
    already does.
    **The keepalive is deliberately *not* delivered through `Event`, and that is the whole
    point.** A tick routed through `src/iterm/watch.rs:Event` would reach `src/ui.rs:run`,
    whose `terminal.draw` sits **outside** the action match and is therefore unconditional —
    `Action::Redraw` is a no-op arm precisely because the draw is not optional — so the
    dashboard would redraw ten times a second, forever. That is §2.11's stated defect at ten
    times the rate the section rejects, and **nothing in the corpus would catch it**: Phase 4's
    check 9 counts `~/.oko/emits.log`, and `src/iterm/watch.rs:log_emit` sits *after*
    `emit_if_changed`'s early return, so ticks would never be logged and the count would look
    right while the table redrew continuously.
    Keeping the keepalive local to `--follow` means **this phase modifies neither `src/ui.rs`
    nor the dashboard's path through `src/main.rs:run`** — it adds a branch beside it. That is
    why Phase 4's check 9 cannot regress here, and why no gate check below needs to re-run it.
    **This is not the timer §2.11 refuses**, on a stronger footing than a shared tick would
    have had: the thread renders nothing, carries no row content, and exists only in a mode
    that has a pipe. The table §2.11 is about is untouched. It exists because **the stream has
    a failure mode the dashboard does not — a consumer can vanish silently**, where a human
    closing the dashboard closes the process with it. The cost is stated rather than hidden:
    a consumer is woken twelve times a minute, forever, by a program built to sit in a tab all
    day. That is the price of bounding the orphan, and it is paid in one byte.
  - **The schema**, per OQ-7 and OQ-9. A header line `{"oko":"…","schema":1}`, then one object
    per snapshot carrying `window_number` and `rows` built from `src/iterm/watch.rs:Row`:
    `session_id`, `tab`, `name`, `path`, `status`, `age`, and either `claude: true` (a row
    carrying a status) or `job` (a row without one — verbatim, 16-byte truncation and all).
    - **`age` is the bucket, never seconds.** Seconds would make every line differ every second
      and destroy §2.11's quietness at the interface.
    - **`status` is the effective one**, `stale` included, because `src/status.rs:Status::Stale`
      is derived at read time and a consumer given the written value would have to re-implement
      two clocks to get it right.
    - A line identical to the one before it is not written (OQ-7).
    - **`serde_json::json!` builds it**, exactly as `src/status.rs:Entry::to_json` does.
      `Cargo.toml` has `serde_json` and **no `serde`**, and `Row`/`Snapshot` live in the library
      while `--follow` is binary-local, so reaching for `derive` would add a dependency and put
      derives in `oko::iterm` for one consumer's benefit.
    - **Two threads write one stdout, so the handle is never held across writes.** `writeln!`
      on `std::io::Stdout` takes the internal lock per call, which is what keeps a JSON line
      and a keepalive from interleaving; hoisting `stdout().lock()` out of the writing loop is
      an ordinary-looking optimisation that starves the keepalive thread forever and silently
      restores the orphan it exists to prevent.
  - **Errors.** `src/main.rs:main` covers what `run()` returns, which is the pre-connect
    failure gate check 6 tests. A socket that dies **mid-stream** arrives as `Event::Error` in
    the closure instead: `--follow` writes it to **stderr**, never to stdout, and exits
    non-zero. Stdout carries the header, snapshots and keepalives, and nothing else, ever.
  - **Tests**, per OQ-8: unit tests over the serializer, which is a pure function from
    `Snapshot` to a line — schema shape, the version header, the `job`/`claude` omission and
    the suppression rule. **No `tests/` tree, no seam over the client, and the pty harness is
    retired** rather than parked a third time.
  - **The consumer's half is not in this phase.** The shortcut, the card layout, the
    absent-binary behaviour and the child's lifetime belong to panex, a separate repository
    which **is not spec-driven today** — a `CLAUDE.md`, no `specs/`, no `rules/`. Whether it
    adopts the methodology is that repo's decision, recorded here so the boundary is not
    assumed away.
  - No card layout, no rendering, no `--once`, and nothing that lets a consumer act on a
    session. The stream reports.
- **Exit gate:** **One window**: a plain `zsh` tab, a Claude Code tab, an `oko` dashboard tab
  run with `OKO_DEBUG_EMITS=1`, and the tab the stream is read from. **`--follow` must run
  *without* `OKO_DEBUG_EMITS`** — `src/iterm/watch.rs:emits_log` is one fixed path with no pid
  in it, so a variable exported in the shell would have both processes appending to one file
  and check 1 conflating them. Throughout, "a line" means a **JSON** line. Keepalives are empty lines, so
  **`grep -c .` is the count** — it counts lines with at least one character, which is
  exactly the JSON ones. **`wc -l` is the trap**: it counts every newline, keepalives
  included, and a checker carrying Phase 4 check 9's `wc -l` habit records a failure
  against a correct build.
  1. **The stream is quiet.** Start `oko --follow > /tmp/f`, wait for the header and the
     opening snapshot, then **wait a further 10 seconds before starting the clock** — launching
     it moved that pane's `jobName` from `zsh` to `oko`, which iTerm2 re-samples about 0.6 s
     later (OQ-3) and which is a legitimate emission. From there, with every session idle:
     **no further JSON line for 60 seconds**, and **the `--follow` process is still running at
     the end** (`ps`, not inference — a dead process is silent too). "Every session idle" is
     checked, not assumed: `cat ~/.oko/status/*.json` and confirm no `at` is within 60 s of the
     5, 10, 30 or 60-minute marks, and that no row renders `working`. And **do nothing in any
     tab of that window** — anything run in a watched pane moves its `jobName`, which is the
     trap that cost Phase 4's check 9 three runs (OQ-7).
  2. **The stream opens with the state.** The first data line, before anything is touched,
     carries every session in the window with its current name, status and path — not an empty
     `rows`, and not nothing at all.
  3. **The stream is live.** `cd` in the plain tab: one line appears within 2 seconds carrying
     the new `path` and derived `name`. **Record what the stopwatch said** — `path`'s latency
     has been asserted at 2 s since Phase 2 and never written down, and Phase 2's own check 5
     asked for the number and did not get it.
  4. **It agrees with the table.** For every row, `tab`, `name`, `status` and `age` in the JSON
     match what the dashboard draws at the same moment, and `path` matches after applying
     `src/ui.rs:abbreviate_home` — the table renders `$HOME` as `~` and truncates `name` to 16
     cells, so a literal string comparison fails a correct build. (An agreement check, not a
     discriminating one: two Okos reading one `ListSessions` and one status directory agree
     whether or not the second reuses `emit_if_changed`.)
  5. **Ages are buckets.** A row older than five minutes carries `>5m`, not a second count, and
     the line does not change while that row sits inside one bucket.
  6. **Closing the reader stops the writer.** Close the read end while leaving the reading
     *process* alive — this is the case §2.13's "degrade to nothing" produces, and the one a
     kill would not test. **No shell pipeline does this on its own**: use the scripted reader
     check 8 already requires, closing its end of the pipe and staying up. Within **15 seconds** (three keepalive intervals) the `oko --follow`
     process is gone, checked with `ps`, and the dashboard Oko in the same window is still
     running.
  7. **Stdout carries nothing but the protocol.** Every non-blank line of `/tmp/f` parses as
     JSON, and the first is the header. Turn the API off and start again: the failure goes to
     **stderr**, stdout stays empty, exit status is non-zero.
  8. **A real consumer reads it.** Something that is not Oko — panex-tui if it is ready,
     otherwise a scripted reader — consumes the stream and renders or asserts on `name` and
     `status` for every row. See the observable argument: this closes the gate, not the risk.
  9. **A rename crosses the process boundary.** Press `r` in the dashboard tab and commit a
     name: the stream emits a line carrying it. Two processes, one `user.okoName`, no protocol
     between them — §2.10's claim, observed across a boundary Phase 4 never tested.
  10. **An unknown schema is refused.** Hand the consumer of check 8 a header with a `schema`
      it does not know: it reports that and renders no rows, rather than drawing what it can.
- **Close-out:** seeds `rules/follow-stream.md` — a new rule, not a section of
  `rules/dashboard-ui.md`, whose `covers` is the dashboard Oko *draws*. It records the schema,
  the header contract, the omission and suppression rules, the keepalive, the exit behaviour
  and what the stream deliberately omits, and **declares its own `max_lines`** (§8.1).
  `rules/dashboard-ui.md` needs a smaller change than it looks, and getting the reason right
  matters: **its emission paragraph is untouched** — this phase *uses*
  `emit_if_changed` and changes nothing about it, its early return included, so that paragraph
  stays accurate; and `rules/follow-stream.md` owns everything about the stream. What does
  change is that the rule declares `src/main.rs` among its `sources`, and `src/main.rs:run`
  acquires a **second entry point** before `ratatui::init()`. That is the fact to fold in. It
  is at 109/112, so that close-out still **raises or cuts deliberately and says which**, as
  Phases 2, 3 and 4 each did. `README.md` gains the mode and what a consumer is
  promised. Resolves OQ-7, OQ-8 and OQ-9 in §3 — all three answered in this phase's review
  round, so none is carried into implementation. **The `CLAUDE.md` observable line is
  re-read**: this phase adds a second surface for the same observable rather than a new one, so
  "checked, no change needed" is a likely and legitimate answer. Commit plan and reconciliation
  step are stated in the phase's plan.

### Phase 6 — acting on a row from outside the dashboard

*Produces the observable: **no**, and for the third time in six phases — but the argument is
not Phase 1's or Phase 5's, and pretending it is would be the mistake. Those two produced
mechanism and hoped for a consumer. This one was **asked for by a consumer that already
exists**: panex-tui's card view (`Ivapo/PanEx#3`) draws `--follow` today and had no way to act
on what it drew. So Phase 5's stated risk — "if panex-tui's card view is never built, Oko
carries a JSON mode with no reader" — closed on 2026-08-16, and this phase is the first thing
the reader asked for after it closed. The observable is unchanged: a human still gets the
dashboard, and nothing here is visible in Oko's own table. What is new is that the same two
behaviours are reachable by a program, and the visible payoff is again in another repository.*

***Written after the fact, and this is the disclosure rather than a footnote.*** *The work was
built, verified and pushed before this phase existed: `d4605eb` (`--version`) and `7af81ab`
(`--activate`, `--set-name`), open as `Ivapo/oko#2`. That inverts §3's order — a phase is meant
to be planned from the spec and cleared by its own review round before code — and the cost is
specific, not ceremonial: **a review round held over existing code is a weaker gate than one
held over a plan**, because the reviewer is reading an implementation that already works and
the cheapest verdict is to agree with it. Two things bound that, and both are facts rather than
intentions. **Nothing is merged** — the PR is draft, `main` has none of it, so a blocking
finding costs a force-push and not a revert; the phase is genuinely still refusable. And the
decision this round exists to judge is §2.14's, which is an argument about interface direction
that stands or falls on its own and can be read without the diff. The exit gate below is
written to suit the inversion: it is a **check on the build** rather than a guard for an
implementer, and no check in it may be marked from what the commits claim. It had not been run
when this phase was drafted; what running it found is in the review record, and it found a
defect in the gate before it found anything about the code.*

- **Scope** — all of it exists; this states what the review round is being asked to accept.
  - **`--version` / `-V`** (`src/main.rs:run`). Prints `oko <CARGO_PKG_VERSION>` and returns,
    **ahead of the `--follow` branch and ahead of `Watcher::connect`** — the ordering is the
    feature, per §2.14. It touches iTerm2 not at all.
  - **`--activate <session>`** and **`--set-name <session> [name]`**
    (`src/main.rs:parse_command`, then `src/iterm/watch.rs:Watcher::execute`). Connect, run one
    `Cmd`, exit. An **absent** name clears, matching `Cmd::Rename(_, None)`, and so does an
    empty or all-whitespace one — `parse_command` trims and maps empty to `None` exactly as
    `src/ui.rs:on_key_editing` does, which is the one behavioural change this phase makes to
    what the commits already contained, for the reason §2.14 gives. Parsing is a scan for the
    first recognised flag and its operands; there is no argument-parser dependency and the
    phase does not add one.
  - **`Watcher::execute` is new and public**, and is the *whole* structural change: the
    dashboard's command loop in `Watcher::run` now matches `Ok(cmd)` once and delegates,
    instead of one arm per variant. `Cmd::what` supplies the `jump` / `rename` prefix that the
    inlined arms used to write literally, so `Event::Error`'s text is unchanged. **This is the
    one place a dashboard regression could hide** — it is the only edit to a path a human uses
    — and gate check 8 is aimed squarely at it.
  - **`rules/session-commands.md`** is new, per §8's one-job-each split: `follow-stream.md`
    covers the stream, and acting is not the stream. `follow-stream.md` gains the `--version`
    clause and a pointer to it. `README.md` gains the two commands and the version line.
  - **Not in scope, and each is a decision rather than an omission:** no third command (§2.14's
    test is whether the dashboard already does it); no batching; no stdin, no request channel,
    no daemon; no window scoping (OQ-11 records the behaviour and does not decide it); no
    schema change (OQ-12 would be `schema: 2` and a phase of its own).
- **Exit gate.** **One window**: a plain `zsh` tab, a Claude Code tab, an `oko` dashboard tab,
  and the tab commands are issued from. Every check below is run against the built binary; none
  is inferred from the diff, and **the binary is rebuilt first** — a `target/debug/oko` left
  over from before these commits answers check 1 by drawing a dashboard, which is a failure
  against a build that passes. Checks 1 and 9 need no iTerm2 window and no API. **Check 2 needs
  both**, which is the opposite of the obvious reading and is the trap in it.
  1. **`--version` answers on a pipe.** `oko --version | cat` prints one line, exits 0, and
     leaves the terminal usable; `-V` likewise. Repeat with the iTerm2 API **switched off**:
     identical result — it is ahead of the connection, so nothing about iTerm2 can change this
     answer. **Switch the API back on before check 2**, which is not a courtesy to the next
     check but a precondition of it.
  2. **The build it is meant to distinguish actually fails the other way.** Two builds, one
     flag each, because the claim has a historical form and a present one:
     - **`412cfca`** — the last commit before `f80cc1e` added `--follow` — built and run as
       `oko --follow | cat`. This is §2.14's literal claim: an unrecognised flag falls through
       to the dashboard.
     - **`main`** built and run as `oko --version | cat`. `main` **has** `--follow` (Phase 5
       shipped there), so it cannot exhibit the fall-through for that flag; `--version` is the
       flag it does not know, and it is also the exact probe a consumer runs today.

     Both must panic inside `ratatui::init()`. **The API must be on and the pane must be a
     real iTerm2 pane for either run**, and getting this backwards is how a correct build gets
     failed: `412cfca:src/main.rs:run` calls `Watcher::connect` on its **first line**, before
     `ratatui::init()`, so with the API off — or from anywhere without `TERM_SESSION_ID` — it
     exits 1 with a clean message and never reaches the panic. **If both panic, §2.14 stands.
     If either fails cleanly instead, check the API is on before recording anything**; a
     genuine clean exit with the API on means §2.14 is wrong and the finding is blocking, the
     correction being that `--version` is worth having for a smaller reason.

     **Build both in a `git worktree`, not by moving this one.** Checks 3 onward need the
     phase's binary back; a checker who reaches them with `412cfca` still checked out is
     testing the build that has none of this.
  3. **`--activate` jumps from outside.** From the plain tab, `oko --activate <id>` for the
     Claude tab's session id: iTerm2's focus moves there, exit status 0, stdout empty.
  4. **`--set-name` sets, and the dashboard sees it.** With the dashboard tab running,
     `oko --set-name <id> "api work"` from another tab. The dashboard's row shows the new name
     **without a keystroke in it**. Two processes, one `user.okoName`, no protocol between them
     — OQ-5's third measurement, in the direction Phase 5's check 9 did not test: the writer
     here draws nothing and has exited before the reader hears about it.
  5. **An absent name clears, and so does an empty one.** `oko --set-name <id>` on that same
     row: it falls back to the derived default, the last component of `path`. Then
     `oko --set-name <id> ""` and `oko --set-name <id> "   "`: **both must also clear**, not
     render a blank name. Seeing the derived value come back is itself the proof the variable
     was *unset* rather than set to something empty — `Some("")` renders as a blank, so the
     derived value cannot be what a blank produces.
  6. **A failure is a failure.** `oko --activate NOSUCHSESSION`: **non-zero** exit, one line on
     **stderr**, **nothing** on stdout. Same for `--set-name` with a bad id, and for
     `--activate` with no operand at all. **Record the exact strings** — `rules/session-commands.md`
     quotes one, and a gate that pins only "one line on stderr" is how it came to quote a line
     the code does not produce.
  7. **The stream and the commands join up.** Run `oko --follow > /tmp/f`, take a `session_id`
     from a data line, `oko --set-name <that id> "from a card"`, and confirm `/tmp/f` gains a
     line carrying the new `name`. This is the end-to-end claim of §2.14 — the id a consumer
     draws is the id it acts through — and it is the only check that tests both halves at once.
  8. **The dashboard is not collateral damage.** In the dashboard tab: `r`, rename, commit —
     the name changes. `↵` on another row — focus moves. Then force an error the refactor could
     have mangled, and force it **deterministically**: press `r` on a row, close that row's tab
     while the editor is open, then commit. `src/ui.rs:Edit` holds the `session_id` it captured
     and a layout change does not close the editor, so the rename is sent against a session
     that is gone and the footer must read `rename failed: setting user.okoName on … failed:
     SessionNotFound` (`proto/api.proto:VariableResponse.Status.SESSION_NOT_FOUND`, which
     `src/iterm/client.rs:set_variable` turns into the `bail!`). **Give the close a few seconds
     first**: iTerm2's undo-close grace may keep a just-closed session addressable, and a
     `VariableResponse` of `OK` means no error reaches the footer at all — which is a failure
     recorded against a correct build, the same shape as this gate's own check-2 defect. If the
     footer stays quiet, wait past the undo window and retry rather than recording anything.
     (The obvious version of this — `↵` on a closed row — is a race and not a check: a closing
     tab emits a layout change at once and `src/ui.rs:App::apply` remaps the selection within
     about a second, so the window to press it in is sub-second. Use it only as a bonus, and it
     is the only way to see the `jump` prefix — this check forces `rename` alone. Both come
     from `Cmd::what`'s one match, which is the line the refactor introduced, so seeing either
     exercises it.)
  9. **`cargo test` passes and `cargo clippy` is clean**, including **unit tests over
     `parse_command`** — the phase's only code change, and a pure function, so the trim, the
     three clearing spellings, the missing-operand error and the recognise-nothing case are
     cheaper to hold here than in check 5. Phase 5's serializer tests remain the regression
     surface for the stream half of check 7.
  10. **Record the cost of a command (OQ-10).** Time one `oko --activate` end to end against a
      live window — `time`, three runs, record the numbers here and in the review record. **This
      check cannot fail**; it produces the number OQ-10 needs and nothing else.
  11. **Record the cross-window behaviour (OQ-11).** Open a second iTerm2 window, take a session
      id from it, and run both `oko --set-name <id> "other window"` and `oko --activate <id>`
      from the first. Record what each does. **This check cannot fail either** — it is an
      observation, and OQ-11 is the decision. What it must *not* do is get quietly fixed here.
- **Close-out:** the reconciliation is unusual because most of it already landed with the code,
  so the step is **re-reading what exists against what this round changed**, not writing it
  fresh. `rules/session-commands.md` exists at 44/55 lines — it is checked against the
  round's outcome and against checks 3–8, and it is the file that must absorb anything OQ-11
  turns into. It is at **48/55** lines after the review round corrected it: it had quoted a
  one-shot failure as `oko: jump failed: …`, where `Cmd::what`'s prefix is applied in
  `Watcher::run` and never on this path, so the real string names the operation. That is the
  case for re-reading a rule that landed with its code rather than assuming it —
  **a rule written alongside an implementation is not thereby checked against it** — and check
  6 now records the strings so the next drift is caught by the gate.
  `rules/follow-stream.md` is at 85/85, exactly at its cap, so
  **any further clause there raises the cap or cuts a line, deliberately, and says which** —
  the same rule Phases 2, 3, 4 and 5 each met. `rules/dashboard-ui.md` is the one nobody wrote:
  it declares `src/main.rs` among its `sources` and its "How rows stay true" paragraph says
  `run` has **a** second entry point, naming `--follow`. `run` now takes **three** branches
  before the dashboard — `--version`, `--follow`, and `parse_command`'s pair — and that
  sentence is *incomplete* in precisely the way round 4 of Phase 5 corrected it into being
  complete. **One clause and a pointer to `session-commands.md`**, taken as a net one line: it
  fit the headroom, so neither a raise nor a cut was needed, and the file now sits at
  **112/112**. The next change there is the one that raises or cuts, and it inherits that
  choice from this phase rather than meeting it fresh. `README.md` is re-read, not
  rewritten. **The `CLAUDE.md` observable line is re-read and the expected answer is "no
  change"** — the observable ends "jumping focus to the row you press Enter on", and this phase
  adds a caller for that jump rather than a new thing a human sees; if the round disagrees, the
  line changes and the reason is recorded. Raises OQ-10, OQ-11 and OQ-12 and resolves none —
  though not for the same reason each: checks 10 and 11 were run in the review round and their
  numbers are folded into the first two, closing OQ-10's cost half and putting OQ-11's
  cross-window behaviour beyond argument, while both keep a decision open. OQ-12 needs a
  measurement this phase does not take.
  Commit plan: **one push to `feat/cli-entry-points`** — the spec and review-record commit on
  top of the two that exist, plus whatever the round's findings and the reconciliation require
  — and the PR leaves draft when the round converges, which is the gate the push is the unit
  for.

### Phase 7 — publishing it: a crate a stranger can install, and what it says it is

*Produces the observable: **no**, and the argument is a fourth distinct one — the first three
were Phase 1 (mechanism, hoping for a consumer), Phase 5 (a stream, hoping for a reader) and
Phase 6 (a reader asked). This phase produces **no new behaviour for anyone who already has
Oko**: the dashboard draws exactly what Phase 6 left, the stream is byte-identical, and a
`git pull` here changes five flags across three binaries, one binary's name, and what an
unrecognised flag does. What it produces is a **second
population** — people who never clone this repository — and the observable is unchanged for
them by construction: the whole point is that `cargo install oko-iterm2 && oko` reaches the
same live table §1 describes. **The risk that makes this worth stating rather than assuming**
is that the phase is entirely metadata, documentation and argument handling, which is exactly
the shape of work that can be done thoroughly and still leave the install broken; so the gate
below is built almost entirely out of running the published artifact rather than reading it,
and check 1 deliberately installs from a packaged tarball rather than from this directory.*

- **Scope.**
  - **`Cargo.toml`** — `name = "oko-iterm2"`; `license = "MIT AND GPL-2.0"`; three explicit
    `[[bin]]` targets (`oko` → `src/main.rs`, `oko-hook` → `src/bin/oko-hook.rs`, `oko-probe`
    → `src/bin/oko-probe.rs`) so the binary names survive the package rename, and
    **`[lib] name = "oko"`** so the crate still compiles (§2.15); `rust-version` set to
    **the maximum of the edition floor and every dependency's declared `rust-version` in the
    locked graph**, which is the quantity `cargo install` has to honour and is **1.88.0**,
    not edition-2024's 1.85.0 — `ratatui 0.30.2`, `time 0.3.55` and `darling 0.24.0` each
    declare 1.88.0 (measured 2026-09-02 by `cargo metadata` over `Cargo.lock`). **The
    edition floor is the wrong quantity and understating it is the failure that matters**: a
    declared 1.85.0 promises a toolchain on which this does not build, and nothing on this
    machine notices, because it has exactly one toolchain (stable 1.97.1) and every check
    below would run on it. Check 9 is what makes "verified against a toolchain" executable
    rather than a wish. `homepage`/`documentation` pointing at the repository. The comment above `[dependencies]`
    that says to read `proto/NOTICE.md` before publishing anywhere is **rewritten, not
    deleted** — it becomes the record that the notice was read and what it decided (§2.15).
  - **`src/bin/probe.rs` → `src/bin/oko-probe.rs`** (§2.15). A rename and nothing else: no
    change to what it does — but it is **five strings, not three**. The `//!` usage block's
    three lines, and then `main`'s `eprintln!("probe: {e:#}")` and `run`'s
    `usage: probe activate <session-id>`. Those last two are the ones the phase is actually
    about: §2.15 renames the binary because a stray `probe` is unattributable to Oko when it
    collides, and a binary that still says `probe:` when it fails keeps precisely that
    defect. Its `ADVISORY_NAME` is already `oko-probe` and does not move.
    **Every citation of the old path moves with it.** Three places cite it with a
    `:var_spike` suffix — `rules/iterm-api.md`, §3's OQ-5 and Phase 4's scope — and those are
    corrections of where a file lives, not rewrites of what those passages decided. Check 8
    is what catches the one that gets missed.
  - **`src/main.rs:run`** — the early block gains `--help`/`-h` and `--licenses` beside
    `--version`, and gains a final arm: a leading argument starting with `-` that nothing
    recognised is a usage line on **stderr** and exit **2**, never a dashboard. The help text
    and the licence text are string literals; `parse_command` stays a hand scan and **no
    argument-parser dependency is added** (§2.15).
    **Exit 2 does not come back through `run`'s `Result`.** `src/main.rs:main` maps every
    `Err` to `eprintln!("oko: {e:#}")` and `exit(1)`, so a refusal returned as an error would
    be exit 1 wearing an `oko: ` prefix that a usage line should not have. The arm calls
    `std::process::exit(2)` itself; 2 is the usual usage-error convention and is stated here
    rather than derived from anything.
    **Two consequences of keeping the scan shape, stated rather than left to be discovered.**
    `run` tests `--version` and `--follow` with `std::env::args().skip(1).any(…)` and
    `parse_command` scans for the first recognised flag *anywhere*, so the new arm fires only
    when **nothing** was recognised and the first argument begins with `-`. `oko --hlep
    --version` therefore still prints a version, and a non-flag operand — `oko notaflag` —
    still draws the dashboard. Both are the shape Phase 6 shipped; this phase narrows
    neither, and says so because an implementer reading "an unrecognised leading flag" would
    be right to wonder.
  - **`oko-hook --help` and `oko-probe --help`** (`src/bin/oko-hook.rs:run`, and the probe).
    §2.15's argument is about what a stranger types first and it is not confined to `oko`.
    `oko-hook` matches only `--print-settings` and then blocks in `read_to_string` on stdin,
    so `oko-hook --help` **hangs** — a worse first contact than the dashboard takeover this
    phase exists to fix, because nothing on screen says what happened. **The probe does not
    fall through** — `run`'s `Some(other)` arm already `bail!`s — but it answers with
    `probe: unknown command "--help"; …` and **exit 1**: no usage text, the wrong exit code,
    and the un-renamed prefix this phase is otherwise removing. Each gains `--help`/`-h`
    printing its own usage to
    stdout and exiting 0: for `oko-hook`, the two things it does; for the probe, its `//!`
    block's three lines. **Decided here rather than left to check 2**, which named a
    fall-through as a finding and would therefore have produced one by construction.
  - **`src/lib.rs`** — its module doc names `probe`; that is one word.
  - **`README.md`** — `cargo install oko-iterm2` as the primary install path, with
    `--path .` kept for contributors; the three binary names; a macOS-only line where a
    stranger meets it rather than at the bottom; the licence paragraph reconciled with
    `MIT AND GPL-2.0`; and **the flag list reconciled with the help text in both
    directions**. It documents `--follow`, `--version`, `--activate` and `--set-name` today
    and **not `-V`**, so check 4 fails against a correct help text until it gains one.
  - **Not in scope, each a decision rather than an omission:** no CI release workflow, no
    Homebrew tap, no `cargo-dist`, no man page — those are how you publish *repeatedly*, and
    this phase is about publishing *correctly* once. No dependency-licence dump in
    `--licenses` (§2.15). No lib-surface change: **OQ-13 is raised by this phase and not
    settled in it**, because the answer changes what `cargo package` contains and would make
    the gate below measure two things at once. No `cargo publish` in the gate — the gate ends
    at a verified artifact, and pressing publish is irreversible and belongs to a human.
- **Exit gate.** Checks 1–4, 8 and 9 need no iTerm2 and no API; only 5–7 need a real
  window — check 8 is `cargo` and the linter, which run headless. **Nothing in
  this gate may be marked from reading a diff**, which matters more here than in any previous
  phase because every artefact under test is a file whose correctness is a claim about a
  machine that is not this one.
  1. **The tarball installs and runs somewhere this repo is not.** **Two things first, and
     each is how this check otherwise misreports.** `~/.cargo/.crates.toml` has package `oko`
     owning `oko`, `oko-hook` and **`probe`** today, all three live in `~/.cargo/bin` — so
     installing `oko-iterm2` either refuses (`binary `oko` already exists`) or, forced,
     leaves `probe` behind owned by the old package, and "**`probe` does not appear**" then
     records a failure against a rename that worked. **`cargo uninstall oko` first.** And
     **`~/.cargo/bin/oko` is the only pre-Phase-7 build on this machine** and check 6 needs
     one to diff against, so copy it aside before installing — or build that side in a
     `git worktree` at `ac0bdc7`, which is what a second person on another machine has to do
     regardless and is the reproducible form of this check.
     Then `cargo package`, then
     `cargo install --path target/package/oko-iterm2-<v>` — *not* `--path .`. All three
     binaries land in `~/.cargo/bin` as `oko`, `oko-hook`, `oko-probe`; **`probe` does not
     appear**; `oko --version` from a directory outside this repository prints one line and
     exits 0. Uninstall afterwards, and record whether `cargo uninstall oko-iterm2` removes
     all three.
  2. **`--help`, `--licenses` and a typo each answer without a terminal takeover.** Each of
     `oko --help | cat`, `oko -h | cat`, `oko --licenses | cat` prints to **stdout**, exits
     **0**, and leaves the terminal usable — run every one on a pipe, because a pipe is the
     failure `ratatui::init()` produces and a bare terminal would hide it. Then `oko --hlep`:
     **stderr**, **nothing on stdout**, exit **2**, and a usage line naming the real flags.
     Repeat all four with the **iTerm2 API switched off** — identical results, since all of
     them are ahead of the connection. The `--hlep` line carries **no `oko: ` prefix**: that
     prefix belongs to `src/main.rs:main`'s error path, which exit 2 deliberately does not
     take, so seeing it means the refusal came back as an `Err` and is exit 1 in disguise.
     Then `oko-hook --help` and `oko-probe --help`: each prints its own usage to **stdout**
     and exits **0**. Run `oko-hook --help` **without redirecting stdin** — before this phase
     it blocks in `read_to_string`, so its failure mode is a hang rather than wrong output,
     and a checker who feeds it `</dev/null` sees an EOF error instead and never meets it.
  3. **`--licenses` says the thing `LICENSE` and `NOTICE.md` say.** Its output names MIT for
     Oko's source, and for `api.proto` names iTerm2, the commit `f4ca0004`, the sha256 and
     GPL-2.0. **Diff those five facts against `proto/NOTICE.md` by eye and record it** — the
     literal is a copy and copies drift, which is the same failure `rules/session-commands.md`
     shipped in Phase 6 and which check 6 there now guards.
  4. **`--help` and the README do not disagree.** Every flag in the help text appears in
     `README.md`, and every flag the README documents appears in the help text. There are
     six, in eight spellings (`--version`/`-V`, `--help`/`-h`, `--licenses`, `--follow`,
     `--activate`, `--set-name`), and the check is a list compared by hand, because §2.15 chose
     a string literal over a parser and this is the cost of that choice, paid on purpose.
     **The comparison is over `oko`'s own flags**, not every flag string in the file:
     `oko-hook --print-settings` is documented in the README and will never be in
     `oko --help`. The direction that actually bites is the other one — no `-V` in the README
     today (scope, above).
  5. **The dashboard is not collateral damage.** With the installed binary, in a real window:
     `↑↓`, `↵` moves focus, `r` renames and commits, `q` quits and restores the terminal.
     The early-block edit is the only change to a path a human uses, and this is the check
     aimed at it.
  6. **`--follow` is byte-identical to Phase 5's, except the version string.** Run the old
     build and the new one against the same window, capture both, and diff. **The only
     permitted difference is the `oko` field of the header line**; `schema` stays `1` and no
     row field changes. Record the version string the header carries — that is OQ-14's
     evidence and the reason it cannot be settled by argument.
  7. **`oko-probe` still works, under its new name.** `oko-probe` prints identity and the
     window's sessions; `oko-probe watch` prints notifications. Phase 6's gate is built out of
     this binary, so a rename that broke it would take a previous phase's falsifiability with
     it.
  8. **`cargo test`, `cargo clippy` and `cargo package` are all clean**, and **`spec-lint
     --strict` passes** — the flag *is* the check rather than decoration. An unresolvable
     citation is a **warning**, `.spec-lint.yaml` sets no `unresolved_path_severity`, and
     plain `spec-lint` prints the warning and still **exits 0**: run without `--strict` this
     check passes over exactly the breakage it exists to catch. Three places cite the probe's
     old path with a `:var_spike` suffix — `rules/iterm-api.md`, §3's OQ-5 and Phase 4's
     scope — and the linter is what finds whichever one the rename missed. Also assert the
     target names from `cargo metadata`: **one lib named `oko`**, three bins named `oko`,
     `oko-hook`, `oko-probe`. That is the cheap form of the failure §2.15 measured, and it is
     one command rather than a build.
  9. **The declared floor is a floor.** Re-derive it — the maximum `rust-version` over the
     locked graph — **comparing versions as numbers, not strings**: most of the graph
     declares two components (`instability 0.3.13` is `"1.88"`, and it ties the maximum), so
     a lexicographic max answers a different question. Confirm the manifest agrees; then
     **`rustup toolchain install 1.88.0`
     and `cargo +1.88.0 check --bins`**, which must succeed. This is the check that makes
     "verified against a toolchain, not guessed" mean something on a machine with one
     toolchain, and it is the only way an understated floor is visible here: every other
     check runs on stable 1.97.1, where 1.85.0 and 1.88.0 are indistinguishable. If the
     build fails, the floor rises to whatever it needs and the number is recorded, not
     argued.
- **Close-out.** **Reconciliation, and two of these are forced rather than discretionary.**
  `rules/session-commands.md` (48/55) gains `--help`, `--licenses` and the unknown-flag
  refusal — it is the file that owns what the CLI spells, and it has the headroom. **Its
  `covers` line widens in the same pass, and that is not bookkeeping**: it says today that
  the file covers *the two things Oko does to a session*, which a help text, a licence notice
  and a refusal are not, and `covers` is the regeneration target (§8.1) — text outside it is
  text the next `/sync-rules` drops as unmanaged.
  `rules/dashboard-ui.md` is at **112/112**, exactly at its cap, and its "Three branches sit
  ahead of all of it" sentence becomes wrong the moment `--help` lands. Phase 6's close-out
  named this: *"The next change there is the one that raises or cuts, and it inherits that
  choice from this phase rather than meeting it fresh."* **This is that phase, and it must
  raise or cut deliberately and say which** — the expected answer is a raise, because the
  sentence needs a clause and nothing in that file is redundant, but the choice is made in the
  round and not here. **`rules/claude-status.md` (121/124) is the one this round added**: it declares
  `src/bin/oko-hook.rs` among its `sources`, its `covers` reaches "the hook binary", and it
  already documents `oko-hook --print-settings` — so the hook's new `--help` lands inside its
  regeneration target and belongs there rather than in `session-commands.md`. Three lines of
  headroom, so no raise-or-cut. `rules/iterm-api.md` (113/115) changes one citation path and
  nothing else — and it is not the only file that does: §3's OQ-5 and Phase 4's scope carry the same
  `src/bin/oko-probe.rs:var_spike` citation, and all three move together. **Those two are
  corrections of where a file lives, not edits to what a shipped phase decided**, which is
  the distinction that keeps an append-only document honest while its citations stay
  resolvable (§5). Check 8 is the backstop. `rules/follow-stream.md` (85/85) **does need one, and check 6 is not what finds it**: the
  file names `oko --version` as coming *ahead of every other branch* (`src/main.rs:run`),
  which stops being a description of that block the moment `--help` and `--licenses` join it.
  Check 6 diffs stream bytes and is silent about that sentence — it was reached by reading,
  which is why it is written down here rather than left for the gate to miss. At its cap, so
  it meets the same raise-or-cut rule and says which. **`README.md` is substantially rewritten in its install and licence sections**, which
  is the largest documentation change since Phase 5 and the one a stranger actually reads.
  `proto/NOTICE.md` gains one line recording that Oko is published and under what expression;
  its provenance table is untouched. **The `CLAUDE.md` observable line is re-read and the
  expected answer is "no change"** — nothing here alters what a human sees. ~~Raises **OQ-13**
  and **OQ-14** and resolves neither;~~ check 6 produces OQ-14's evidence and check 1 produces
  the fact OQ-13 turns on, which is that the binaries are the whole product a stranger
  installs. **CORRECTED 2026-09-02 (this phase's own close-out): OQ-14 is resolved here, not
  merely raised.** The sentence above was written expecting check 6's evidence to inform a
  later decision; the evidence turned out to be decisive on arrival — byte-identical
  captures, header included — so the phase bumped to `0.2.0` and closed the question. **OQ-13
  is raised and not settled**, as written: nothing in this gate bears on whether the lib is
  published with a public surface. Commit plan: **one push to `feat/publish-crate`** — the spec and review-record
  commit first, then the manifest and rename, then the flags, then the documentation, and the
  PR leaves draft when the round converges. **`cargo publish` is not in this plan**: the
  branch ends at a verified tarball and a human presses the button, because the one thing
  crates.io does not offer is a second first release.

### Phase 8 — the binaries are the product: no library surface in the published crate

*Produces the observable: **no**, and the argument is Phase 7's with one word changed. That
phase produced a second population; this one changes what that population **receives**, and
for the person who types `cargo install oko-iterm2 && oko` the observable is identical by
construction — same dashboard, same stream, same three commands, byte for byte. Who it is
for is the person who would have written `oko-iterm2 = "0.2"` in a `[dependencies]` block:
they now cannot, which is the product of the phase. **The risk that makes this worth stating
is the inverse of Phase 7's**: that phase was metadata and could be done thoroughly with the
install left broken; this one is a build restructure that can leave every check green while
still shipping the surface it exists to remove. So the gate is built out of `cargo doc` and
the packaged manifest rather than out of `cargo build`.*

- **Scope.**
  - **`src/lib.rs` is deleted, and `[lib]` leaves `Cargo.toml`.** Phase 7 added
    `[lib] name = "oko"` for one reason — the package rename would otherwise have made it
    `oko_iterm2` and broken eleven imports (§2.15) — and that reason dies with the target.
    **The `[[bin]]` entries stay exactly as they are**: they name the binaries, which is a
    different job and the one Phase 7 was actually right about.
  - **Each binary declares at its own root only the modules it needs**, replacing
    `use oko::…`. **Which ones, stated rather than left to the plural:**

    | Binary | Declares | Why |
    |---|---|---|
    | `oko` (`src/main.rs`) | `iterm`, `status` | `src/ui.rs` and `src/follow.rs` use both |
    | `oko-hook` | `status` **only** | it has no `iterm` reference at all |
    | `oko-probe` | `iterm`, **and `status`** | it never names `status`, but `src/iterm/watch.rs` reaches `crate::status` |

    **`oko-probe`'s second module cannot be read off that file's `use` lines**, which is
    why the table states it — but the compiler names it immediately and precisely if it is
    missed (`could not find 'status' in the crate root`, pointing at `watch.rs`), so it costs
    a build rather than a wrong artifact. **The error worth a gate is the other one**: an
    `oko-hook` given an `iterm` it never uses compiles perfectly and is invisible except in
    the test count, which is what check 3 is keyed to.
    The two module trees (`src/iterm/`, `src/status.rs`) **do not move** — they are reached
    by `#[path]`, which is what keeps this a build change rather than a code change.
  - **Eleven `use oko::…` sites across five files** become plain `use crate::…` or `use
    iterm::…`: `src/main.rs`, `src/ui.rs`, `src/follow.rs`, `src/bin/oko-hook.rs`,
    `src/bin/oko-probe.rs`. Two further mentions are doc comments (the same eleven-real,
    thirteen-total split §2.15 measured for the rename). **One of the eleven is not a `use`
    at all** — `src/bin/oko-hook.rs:log_debug` calls `oko::status::oko_dir()` as an inline path —
    so "rewrite the `use` lines" does not describe the whole set.
  - **The shared modules take a file-level `#![allow(dead_code)]`, and this is a cost rather
    than a tidy-up.** A binary crate seeds dead-code analysis from `main`, not from `pub`, so
    every shared item a given binary does not reach becomes a warning: **measured at 10, 14
    and 36 for `oko`, `oko-hook` and `oko-probe`** (round 1, in a scratch implementation).
    `pub mod` does not help and `#[allow(…)]` on the `mod` *declaration* was measured not to
    reach `src/status.rs`'s. The attribute is `#![allow(dead_code)]` at the head of `src/status.rs`
    and **`#![allow(dead_code, unused_imports)]`** at the head of `src/iterm/mod.rs`. **The
    second lint is required rather than conditional, and only there**: `mod.rs`'s
    `pub use client::{…}` and `pub use watch::{…}` stop being public API the moment the
    module lives inside a bin crate, and with `dead_code` alone `oko` and `oko-probe` each
    fail `-D warnings` with two errors from exactly those lines (`oko-hook` is clean, since
    no re-export reaches it). Measured in round 2, against a build. **This is the
    phase's real regression**: three binaries lose dead-code cover over 1,774 lines, and
    nothing here buys it back. Recorded so it is a decision rather than a side effect.
  - **The 17 lib tests do not stay put, and the arithmetic is 48, not a round multiple.**
    `src/status.rs` carries 14 and `src/iterm/watch.rs` carries 3, and each is compiled into
    every binary that declares it — so the shared tests run **17 + 14 + 17 = 48** times, the
    middle term being `oko-hook`, which takes `status` and not `iterm`. **The duplication is
    accepted in writing rather than suppressed.** Gating the modules so one binary owns them
    has no mechanism: cargo offers no per-binary `cfg` for a `#[path]`-shared module, so it
    would take a feature flag or moving the test blocks, and moving code is what this scope
    excludes. **This is named here because a plan that meets 48 at `cargo test` will reach
    for the wrong fix**, which is deleting tests.
  - **`README.md`'s "How this repo is organised"** — nothing there promises a library today,
    which is worth confirming rather than assuming, and the licence paragraph's *"taking a
    library dependency on this crate takes the GPL-2.0 obligation with it"* becomes a
    sentence about something no longer possible.
  - **Not in scope, each a decision rather than an omission:** no move of `src/iterm/` or
    `src/status.rs` on disk — a reorganisation would bury this diff in renames and is the
    thing that makes a restructure unreviewable. No change to what any binary does. No
    `cargo publish`, for Phase 7's reason. **No version bump argued here**: the crate is
    unpublished, so `0.2.0` has never meant anything to anyone and this changes no string a
    consumer has parsed — which is the opposite of OQ-14's situation and is why that
    question does not reopen.
- **Exit gate.** Every check is headless; none needs iTerm2 or the API except 5, which is the
  one that proves nothing regressed. **Checks 1 and 2 are the phase**, and both are about the
  packaged artifact rather than the working tree.
  1. **The package has no lib target.** `cargo metadata` reports **zero** targets of kind
     `lib` and exactly three of kind `bin` (`oko`, `oko-hook`, `oko-probe`). Then the
     packaged manifest: a **verifying** `cargo package` — not `--no-verify` — and read
     `target/package/oko-iterm2-<v>/Cargo.toml`: **no `[lib]` section**, and `src/lib.rs`
     absent from the file list. **The verifying form is the check rather than a preference**:
     with `--no-verify` that directory is left over from the previous run, and round 1
     measured it still showing `[lib] name = "oko"` while the freshly built `.crate` had
     none. Phase 7's check 8 asserted one lib named `oko`; this is that inverted.
  2. **Nothing can depend on it.** In a scratch directory outside this repo, a crate whose
     `Cargo.toml` says `oko-iterm2 = { path = "…/target/package/oko-iterm2-<v>" }` and whose
     `src/main.rs` says **`use oko::status::Status;`** must fail to build, with
     `error[E0433]` naming the missing crate rather than a missing item. **The spelling is
     `oko`, not `oko_iterm2`, and getting that backwards makes the check unfalsifiable**:
     Phase 7 split package name from lib name, so a dependent is handed `--extern oko=…` and
     `oko_iterm2` never resolves — before the change either. Round 1 measured both legs
     against the pre-change tarball: `use oko_iterm2::…` already failed, `use oko::…` built
     clean. **Run it before the change as well and record that it succeeded** — a check that
     only ever fails proves nothing, and Phase 7's check 2 is the precedent.
  3. **`cargo test` accounts for all 48, per binary and not just in total.** `oko` reports
     **40** (23 of its own plus 17), `oko-hook` **17** (3 own plus 14), `oko-probe` **17**
     (0 own plus 17). **The per-binary split is the check, because a total hides the error it
     exists to catch**: an `oko-hook` wrongly given `iterm` reports 20, and the shared total
     becomes 51 — measured, and the reason this check is not written as one number. (**48 and
     51 count shared-test executions, not the 74 the three binaries report in total**, which
     is what the reader has to hold.) **The opposite error needs no gate**: an `oko-probe`
     without `status` does not compile at all — `E0432` at `src/iterm/watch.rs`'s import and
     `E0433` at its `crate::status::oko_dir` call — so it never reaches a test count. A total
     that is neither 48 nor a split matching the table above is a module declared in the
     wrong place or a test that stopped running.
  4. **`cargo build --release`, `cargo clippy --all-targets -- -D warnings` and `cargo
     package` are clean**, and `spec-lint --strict` passes. **Clippy passes only because of
     the scope's `#![allow(dead_code)]`, and check 4 no longer carries the signal it was
     drafted to carry** — an earlier version of this check claimed dead-code warnings would
     catch a module included but unreferenced, which is exactly what the allow suppresses.
     **What replaces it is check 3's per-binary split**, and saying so here is what stops a
     later reader trusting a guarantee this check does not provide. If clippy is *not* clean,
     the allow is in the wrong place or too narrow — that is the failure this check does
     still detect.
  5. **Nothing regressed, and the stream proves it cheapest.** `oko --follow` against a real
     window is byte-identical to Phase 7's, header included — same version, same `schema`, no
     row field moved. **Where the baseline comes from is part of the check**: a `git worktree`
     at **`bdf777b`** — the 0.2.0 bump, and the last commit on `feat/publish-crate` that
     changes code — built and run against the same window, for the reason Phase 7's own
     check 1 spelled out: a second person has no artifact from this machine. **An explicit
     SHA rather than "the merge commit"**, which names nothing: this repo has zero merge
     commits, and anything earlier than `bdf777b` fails the check on the version string for
     the wrong reason. Then `oko --help`, `--licenses`, `--version` and a typo behave as
     Phase 7's gate left them: **`wc -c` over a redirect** gives **1054 / 895 / 10** bytes
     on stdout, and the typo exits 2 with 0 bytes on stdout and 1054 on stderr. **The method
     is named because it is what the numbers depend on** — a `$(…)` capture strips the
     trailing newline and reports each one short, which is how an earlier draft of this check
     came to say 1053 / 894 / 9 and to attribute them to Phase 7's check 2, which records no
     byte counts at all. Also: `oko-probe` still enumerates. **The dashboard is not re-gated by keystroke**: no code in
     `src/ui.rs` changes except its `use` lines, and this check exercises the same `Watcher`.
  6. **`cargo +1.88.0 check --bins` still succeeds.** The floor was derived from the locked
     graph and nothing here touches dependencies, so this is a regression check rather than a
     derivation — but three binaries now compile code one used to, and `#[path]` is not what
     an MSRV is usually tested against.
- **Close-out.** **Reconciliation.** `rules/iterm-api.md` and `rules/claude-status.md` both
  declare `sources` under `src/iterm/` and `src/status.rs`, which do not move — **but their
  citations are `file:symbol` and stay resolvable by construction**, so the expected answer is
  "no change" and check 4's linter is the backstop that makes that expectation falsifiable.
  `rules/session-commands.md` and `rules/follow-stream.md` both name `src/main.rs` symbols;
  same reasoning. **`rules/dashboard-ui.md` is the one to read rather than assume** — it
  describes three threads and the branches ahead of them, which is where a binary's root
  module declarations now sit. `README.md`'s licence paragraph loses the sentence about a
  library dependency, which is the only user-facing change in the phase. `proto/NOTICE.md`
  says the same thing and changes with it. **§2.13 needs a dated note and is easy to miss**:
  it says `src/lib.rs` "already exposes `iterm` and `status`, so panex-tui *could* depend on
  the `oko` crate", which stops being true. **The decision it records is untouched** — that
  paragraph rejected the library route and this phase agrees with it — so what goes stale is
  a premise, not a conclusion, and a `CORRECTED` note in place is the §6.1 step 1 form for
  exactly that. **The `CLAUDE.md` observable line is re-read and the expected answer is
  "no change"**. **OQ-13 needs no work at close-out** — it and §2.16 were both written when
  this phase was appended, which is why the resolution is dated 2026-09-02 rather than
  carrying the phase's shipped date; the close-out step is to confirm they still describe
  what shipped. Raises no new question. Commit plan: **one push to `feat/no-lib-surface`** — the spec and
  review-record commit first, then the restructure, then the documentation; the PR leaves
  draft when the round converges. `cargo publish` is not in this plan either, and is now
  unblocked by it.

### Phase 9 — what a Helix tab has open

*Produces the observable: **yes**, and it changes the observable's own sentence. A plain tab
has shown "working directory and foreground process" since Phase 2; for a tab running Helix
the foreground process is the word `hx` on every such row, and the file open in each — the
thing that tells them apart — has never been on screen. After this phase it is, in the
process cell (§2.17). **The risk this phase carries is the one §2.7 was written about**: a
value read off a user interface can be confidently wrong. So the gate spends more checks on
absence than on presence — a status line it cannot match, an overlay covering one, a split
whose bottom line belongs to the wrong view — because a build that shows the right file in
the easy case and a wrong one in those is worse than the `hx` it replaces.*

- **Scope.**
  - ~~Settle OQ-15 and OQ-16 during this phase's review round, not during implementation.~~
    Both settled 2026-09-17, in that round, against a Helix driven through the API in a
    scratch window: `jobName` is set once to `hx` and never moves (OQ-15), and the window is
    **250 ms** with the ceiling at 2 s (OQ-16). The round adds two `src/bin/oko-probe.rs`
    subcommands, as OQ-5's round added `var_spike`, and both stay as diagnostics: **`hx`**,
    which prints every Helix session's `jobName`, `deepestJob`, `commandLine` and
    `terminalWindowName`, the rows of its screen, and what the parser makes of them; and
    **`screen-watch <session>…`**, which subscribes those sessions to
    `NOTIFY_ON_SCREEN_UPDATE` and prints one timestamp per update. Both appear in the probe's
    usage text **and** its unknown-command message — unlike `var`, which
    `src/bin/oko-probe.rs:USAGE` deliberately omits as a one-off spike. These two are not
    one-offs: they are how a later reader re-measures OQ-15 and OQ-16 against a Helix that
    has moved on.
  - **The client** (`src/iterm/client.rs`). `subscribe` sends `session: None` for every
    notification type today, and screen updates need a session: it gains a session argument,
    and a counterpart that cancels (`subscribe: Some(false)`). And a read, `screen`, sending
    `GetBufferRequest` with `screen_contents_only` and returning **the rows' text and nothing
    else**. **`SESSION_NOT_FOUND` is an ordinary answer, not an error** — a pane closed
    between its last update and the read — and returns no rows. **The cursor is deliberately
    not returned**: §2.17's first rule used it and was measured wrong twice over, once on the
    rule and once on the coordinates — `GetBufferResponse.cursor` counts buffer rows, not
    screen rows, and needs `windowed_coord_range`'s start subtracted. Handing the parser a
    field it must not use is how that comes back.
  - **The parser** (`src/iterm/helix.rs`, new). A pure function from the rows to one of three
    answers: **a file** (the base name), **no file** (`[scratch]`), or **no status line
    found**. The third is not the second, and conflating them is the bug this split exists to
    prevent: an overlay would clear a correct name. The rule is §2.17's — split each row on
    the separator `│`, take a piece that *starts* with a space-padded `NOR`, `INS` or `SEL`
    and carries a `line:col` later in it, and require **exactly one** such piece on the whole
    screen; the path is what follows the mode and the spinner cell, up to the read-only or
    modification indicator or the first run of two spaces. **The uniqueness requirement is
    the counterfeit defence** (§2.17), and it is why the answer for two candidates is nothing
    rather than the first. **It is a submodule of `iterm` rather than a root module, and that is Phase
    8's table talking**: declared at a binary's root it would have to be added to `oko` and
    `oko-probe` both, and inside `iterm` it rides the declaration they already have and the
    `#![allow(dead_code, unused_imports)]` at the head of `src/iterm/mod.rs`. Its unit tests
    are fixtures captured with `oko-probe hx` from a real Helix 25.07.1, not hand-typed rows —
    a hand-typed fixture tests the parser against its author's memory of the screen. **The 12
    states §2.17 measured are the fixture list**, and the counterfeit ones are the point of it.
  - **The watcher** (`src/iterm/watch.rs`). `Row` gains `file`, held on the watcher's rows
    like `path` and patched by reads, so `emit_if_changed`'s one comparison sees it and a
    changed file is an emission. **Tracking is off until the dashboard turns it on**: a
    method `src/main.rs:run` calls after `Watcher::connect` in the dashboard branch only
    (§2.17, "only the dashboard reads"). While on:
    - a row whose `jobName` becomes `hx` — in `apply`, or seen first in `rescan` — is
      subscribed to screen updates and **marked due for a read at once**, because Helix drew
      its status line before any subscription existed and no update may ever follow;
    - a screen update marks its session with the instant of its first unread update and of
      its latest one;
    - **on every pass of `run`, not only on the passes that carried a notification**, it
      reads each session whose latest update is 250 ms old or whose first unread update is
      2 seconds old, then clears that session's marks. **The distinction is the whole
      mechanism**: the read that matters is the one after the updates *stop*, and a pass
      gated on a notification arriving is a pass that never happens once they do. A **file**
      answer sets `file`, a **no file** answer clears it, and **no status line found** leaves
      it alone;
    - a row whose `jobName` stops being `hx` is unsubscribed and its `file` cleared in the same
      pass, so a quit Helix never leaves its last file on a shell row;
    - **`rescan` carries `file` forward** for a session it already knows, exactly as it
      carries `process`, `path` and `stored_name` today. A layout change rebuilds every row,
      and a `file` dropped there would blank every Helix row each time any tab in the window
      opened, closed or moved — and would be repaired within 250 ms only if that pane
      happened to redraw, so the visible defect is a name that comes and goes. Check 7 opens
      a pane for this reason.
    **A failed read is not fatal**, unlike a failed `apply`, which ends the watcher: it
    leaves `file` as it was, and a broken connection surfaces at the next
    `next_notification` anyway. A session that leaves the window keeps its screen
    subscription, for the reason it keeps its variable ones (`rescan`'s `subscribed`): its
    updates arrive, match no row and cost no read.
  - **The table** (`src/ui.rs:render_row`). The process cell reads `hx <file>` when the row
    has no status, its process is `hx` and `file` is set; otherwise exactly what it reads
    today. Column widths do not change.
  - **A read log, for checks 8–10** (`src/iterm/watch.rs`). The cost property — an idle Helix
    reads nothing, a busy one reads a bounded number of times — is invisible on screen, which
    is Phase 4's check 9 problem again and gets Phase 4's answer: under `OKO_DEBUG_READS`,
    each read appends one timestamp to `~/.oko/reads.log`. **No session id and no file name**:
    `wc -l` is all the gate reads, and a log of file names is a second record of what someone
    was editing that nothing needs.
  - **Not in scope, each a decision rather than an omission:** no stream field and no schema
    change (§2.17); no `[+]`; no editor but `hx`; no support for a customised status line
    beyond reading `hx` for it; no column-width change; nothing for Helix run over `ssh`, whose
    job is `ssh`.
- **Exit gate.** **One window**: Oko started with `OKO_DEBUG_READS=1`; tab A, a `zsh` in
  `~/dev/main/oko`; and a second pane in Oko's own tab running `oko --follow > /tmp/oko-9.jsonl`.
  Prepare `seq 1 5000 > /tmp/oko-9.txt` — **a `.txt` file, so no language server starts**,
  which is what lets checks 8 and 10 count reads that come from the gate and not from an
  indexer — plus check 4's and check 5's three files: `/tmp/oko-9-decoy.txt`, whose first line
  is `printf ' NOR   fake.rs   1 sel  12:3\n'`; `/tmp/oko-9-nogutter.toml`, holding
  `[editor]` and `gutters = []`; and `/tmp/oko-9.toml`, holding `[editor.statusline]`,
  `left = ["file-name"]` and `right = []`. Oko is not restarted.
  1. **A Helix row names its file.** In A, `hx src/main.rs`: within 2 seconds A's process
     cell reads `hx main.rs`.
  2. **It follows Helix, not the launch.** In A, `:open src/ui.rs` → `hx ui.rs`; `space f`
     and pick `README.md` → `hx README.md`; `:buffer-previous` → `hx ui.rs`. Each within 2
     seconds. **This is the check an implementation on `commandLine` fails** — it reads
     `main.rs` throughout. The picker leg passes whether or not the picker covers the status
     line: measured, it did not, so the name may change while the picker is still open.
  3. **The focused view, not the bottom line.** `:vsplit src/follow.rs` → `hx follow.rs`;
     `ctrl-w w` → `hx ui.rs`; `ctrl-w w` → `hx follow.rs`. Then `ctrl-w o` and
     `:hsplit src/main.rs` → `hx main.rs`, focus being in the new view; `ctrl-w w` →
     `hx follow.rs`. **One of those two views is the top one, and whichever it is, one leg
     has focus in it** — the leg an implementation reading the last status line on screen
     fails, after passing checks 1 and 2. Then `ctrl-w o`. (**`ctrl-w o`, not `:only`**: the
     round drove `:only` at a real Helix 25.07.1 and the layout did not change.)
  4. **A counterfeit status line in the file does not become the answer.** In A,
     `hx specs/tab_dashboard_spec.md`, then `/NOR   dev` and `Enter` to put §2.17's quoted
     line — ` NOR   dev/…/main.py … 1 sel  10:1`, a real status line reproduced inside this
     document — on screen. Repeat with it above the cursor, below it, and on the cursor's own
     line. The cell **never reads `hx main.py`**; it reads this file, which the 17-cell column
     cuts to **`hx tab_dashboard_`** — named because a second person otherwise looks for a
     string no correct build can draw. **This is the check that fails both rules §2.17
     rejected**, and it is built out of this repository rather than a contrived file because
     the hazard was found in it. **It does not reach the uniqueness branch**, and that is
     stated rather than implied: this document's counterfeits sit mid-sentence, so with the
     gutter in front of them they never begin a row piece. The next check is the one that
     reaches it.
     Then `:qa!`, and `hx -c /tmp/oko-9-nogutter.toml /tmp/oko-9-decoy.txt` — the gutterless
     config and the crafted file from the preamble. With no gutter in front of it that file's
     first line *does* begin a row piece, so the screen carries two candidates and **the cell
     reads `hx`**: the uniqueness rule answering nothing rather than `hx fake.rs`. `:qa!`.
  5. **Absence, not a guess.** In A, `hx /tmp/oko-9.txt`, then `:new` → the cell reads `hx`
     for a scratch buffer. `:qa!`, then `hx -c /tmp/oko-9.toml /tmp/oko-9.txt` — the status
     line config from the preamble, which leaves Helix **no mode and no position**: the cell
     reads `hx`, never `oko-9.txt` or any other word. This is §2.7's condition as a check: a
     status line Oko cannot match must produce nothing.
  6. **An overlay keeps the last value.** `:qa!`, then `hx /tmp/oko-9.txt` → `hx oko-9.txt`.
     Type `:` and hold the completion menu open for 5 seconds: the cell still reads
     `hx oko-9.txt`, not `hx`. **Whether the menu covers the status line depends on the
     window's height** — it did in one measured terminal and did not in another — so this
     check passes either way and exists for the case where it does. `Esc`.
  7. **The name survives a layout change.** With `hx /tmp/oko-9.txt` still open in A, **open a
     new tab in the window and close it again**, touching nothing in A. A's cell reads
     `hx oko-9.txt` throughout — no blank frame — while `rescan` rebuilds every row twice.
     This is the one check that fails an implementation which drops `file` on a layout change.
     **Splitting A's own tab is not the check and would hide the defect**: a split resizes the
     Helix pane, Helix redraws the whole screen, and the read that follows repopulates `file`
     within 250 ms — repairing exactly the build this check exists to catch. A new tab resizes
     nothing.
  8. **An idle Helix reads nothing.** Wait 3 seconds, so check 7's last read has landed;
     `wc -l ~/.oko/reads.log`; touch nothing for 60 seconds;
     `wc -l` again: **unchanged.**
  9. **Leaving Helix clears the file and stops the reads.** `:q`: within 2 seconds A reads
     `zsh` with no file. `wc -l ~/.oko/reads.log`; type `ls` and `Enter` ten times in A;
     `wc -l`: **unchanged**. A shell's screen updates must cost no read. (Whether the
     *subscription* was cancelled is not separately gated: one left behind costs
     notifications that match no Helix row, not reads, and nothing on screen or in the log
     can see it. Stated so nobody believes this check covers it.)
  10. **Reads are bounded, and the ceiling fires.** `hx /tmp/oko-9.txt`, wait for the name,
      `wc -l`; **hold `j` for 10 seconds** and release; wait 3 seconds; `wc -l`. The log grew
      by **at least 4 and at most 7** — five ceiling reads in ten seconds, one either way for
      phase, one after release. **Both bounds are the check**: a pure quiet-window reader
      gives 1 and fails the lower, a read per notification gives hundreds and fails the upper.
      **First confirm the key repeat is faster than the window**: `defaults read -g KeyRepeat`
      unset, or ≤ 12 — the unit is 15 ms, so 12 is 180 ms against the 250 ms window (OQ-16
      measured 15–49 ms gaps at a 47 ms repeat). A slower repeat lets the screen go quiet
      between repeats, and the count becomes one read per repeat against a correct build.
  11. **The stream does not move.** `wc -l /tmp/oko-9.jsonl` before check 2 and after it:
      **unchanged** across its three file switches — `row_json` publishes no file, so each
      switch is a suppressed line (§2.17). Scoped to check 2 because starting and quitting
      Helix changes `job`, which the stream does publish. Opening a `.rs` file in check 2 does
      **not**, which is OQ-15's measurement and the reason this check can live beside one.
  12. **The parser is pinned, and it landed where Phase 8's table says.** `cargo test` runs
      the fixtures, captured with `oko-probe hx` — **the 12 states §2.17 lists**, in its
      wording. Plus two the round did not measure and the rule claims: check 4's second leg,
      the gutterless screen carrying a counterfeit that begins a row piece (two candidates →
      no status line found), and an empty screen. **The gutterless fixture needs the crafted
      file to be captured, not this document** — a counterfeit that does not begin a row piece
      answers "one candidate", and a fixture that passes for that reason pins nothing. **Per binary**: `oko` and
      `oko-probe` each rise by the parser's test count and
      **`oko-hook` stays at 17** — a higher `oko-hook` means `helix` was declared somewhere
      that binary reaches. `cargo clippy --all-targets -- -D warnings` is clean and
      `spec-lint --strict` passes.
- **Close-out.** **Reconciliation.** **A new `rules/helix-file.md`** — sources
  `src/iterm/helix.rs`, `src/iterm/watch.rs`, `src/iterm/client.rs`; covers the gate on
  `jobName`, the screen subscription, the window and the ceiling, the left-edge anchor and its
  uniqueness rule, the three
  answers and what each does to a row, that only the dashboard reads, and what the stream does
  not carry. **A new rule rather than raised caps**: `rules/dashboard-ui.md` sits at 114/118 and
  `rules/iterm-api.md` at 113/115, and this is a subsystem with its own sources rather than a
  paragraph of either. Each of those two gains one line pointing at it — the process cell for
  `hx`, and `NOTIFY_ON_SCREEN_UPDATE` with `GetBufferRequest` among the subscriptions and
  operations — **and cuts deliberately and says which if that line does not fit.**
  `rules/INDEX.md` is regenerated. `rules/follow-stream.md` is read and the expected answer is
  "no change", which check 9 is what makes falsifiable. `README.md` gains the Helix row and the
  default-status-line condition, in those words, because a user with a customised line will
  otherwise file a bug. **The `CLAUDE.md` observable line changes**: "working directory and
  foreground process for a plain tab" gains "and the file open in a Helix tab". The spec's
  `note` gains the same, which regenerates `specs/INDEX.md`. §1's sketch is re-read: its plain
  row is `nvim`, which this phase does not touch, so the expected answer is no change. **§2.2
  gets its dated note only if OQ-15 measured `hx` holding** (see there). OQ-15 and OQ-16 are
  resolved in the review round, so the close-out step is to confirm they still describe what
  shipped. Commit plan: **on `main`, no branch and no PR** — the spec and review-record commit
  first, then the probe subcommands, then client, parser and watcher, then the table, then
  rules, README and `CLAUDE.md`. That is a departure from Phases 7 and 8, which each took a
  branch and a PR, and it is the author's call rather than an oversight: this phase's review
  converged before any code exists, so the PR would have no reviewer left to serve. **One
  push, as §3 requires** — the unit is the push, not the branch.

**CORRECTED 2026-09-17 (at the close-out, from running this gate).** Two of these checks
measure with a counter that counts more than the check is about, and a re-runner needs to know
which. **The gate passed on both; neither note excuses a failure.**

- **Check 11's `wc -l` cannot be unchanged.** `src/follow.rs:KEEPALIVE` puts a bare newline on
  the stream every five seconds, so the raw line count rises about twelve a minute against any
  build — 24 to 93 over this run. The property is about *snapshot* lines: measured over checks
  2 **and** 3 — five file switches and three view changes — the non-blank count held at 3, and
  the last line carried `job: hx` with no `file` key at all.
- **Check 10's "at least 4 and at most 7" is a count keyed to a 10.0-second hold and a
  baseline taken immediately before it.** Two things push the total past 7 with nothing wrong:
  a longer hold, which the log's own cadence exposed on the first attempt at ~14 s and for
  which **8 is the arithmetically correct answer**; and a stray update after the three-second
  window — Helix turns mouse reporting on, so a mouse crossing the pane is an update like any
  other. **The invariant is a rate rather than a count**: one read per 2.08–2.19 s of
  continuously-updating screen — the 2 s ceiling plus one `IDLE_TICK` plus the round trip —
  and exactly one read once the updates stop. A stopwatched ten seconds gave five ceiling
  reads and one release read, which is 6.

**What the cost checks measured, since they are the ones no screen can show.** An idle Helix:
**0 reads in 60 seconds**, and 0 again over a 95-second re-measurement whose screen text
hashed identically at both ends. A shell after `:q`: **0 reads** across ten `ls` commands. A
file switch: **exactly one read each** for `:open`, a picker selection and `:buffer-previous`,
each landing within two seconds.

### Phase 10 — the Helix file on the stream

*Produces the observable: **no**, and it is Phase 5's argument with the risk removed rather
than named. Phase 5 shipped an interface and said in writing that the risk was "a JSON mode
with no reader"; that risk closed when panex-tui read it. This phase adds one key to that
interface for a consumer that exists, is installed, and has asked — so the visible payoff is
again in another repository and another document, and again this phase's own output is an
interface plus the tests that hold it still. **What is new is the failure it can cause.** Every
phase before this could only fail by doing nothing; a stream change can blank a working card
view, which is why the schema decision (§2.18) is the phase rather than a detail of it, and why
the gate spends two checks on the consumer that is already running.*

- **Scope.**
  - **The stream** (`src/follow.rs`). `row_json` gains `file`, **present only** on a row whose
    job is `hx` and whose file is known, absent otherwise — the shape `job` and `claude`
    already have. `SCHEMA` **stays at 1** (§2.18). No other field moves, and the header is
    untouched.
  - **The switch** (`src/main.rs:run`, `src/follow.rs:run`). `Watcher::track_helix` is called
    from the stream's branch as well as the dashboard's, and **from neither one-shot command**
    — §2.18 keeps that half of §2.17's rule, so `--activate` and `--set-name` still connect,
    act and exit **without subscribing any screen**. (They do subscribe `ROW_VARS`, layout and
    new-session, because `Watcher::connect` calls `rescan`; the claim is about screens only.)
    `src/follow.rs:run` binds `let watcher = Watcher::connect(…)` and needs `let mut watcher`,
    which is the one edit in that file beyond `row_json` and the call.
  - **The prose inside the watcher changes, and the mechanism does not.** `Row::file` is
    already held and already patched by the read schedule, and `emit_if_changed` already sees
    it, so **if this phase needs a line of *mechanism* in `src/iterm/watch.rs` or
    `src/iterm/helix.rs`, something in Phase 9 was wrong** and that is worth knowing before
    the gate. **But five pieces of in-code prose assert the rule this phase retires and must
    be corrected in the same pass**, which the tripwire above deliberately does not cover:
    `src/iterm/watch.rs:Watcher::track_helix`'s "the dashboard calls this and nothing else
    does", the `tracking_helix` field's "`--follow` publishes no file, so its reads would be
    pure cost", `Watcher::connect`'s "turned on by the dashboard alone", `Row::file`'s
    "`row_json` does not publish it", and `src/main.rs:run`'s "here and nowhere else".
    `src/bin/oko-probe.rs:hx`'s "the only oracle there is for what the dashboard actually
    drew, since the stream publishes no file" is a sixth, in a file this phase otherwise does
    not touch. **Nothing mechanical catches a stale comment** — not the suite, not clippy, not
    the gate — and **five of the six sit in a file some rule declares as a `source`**, so a
    comment left standing is a claim `/sync-rules` carries back into a rule: `watch.rs` feeds
    `rules/helix-file.md`, `rules/dashboard-ui.md` and `rules/iterm-api.md`, and `src/main.rs`
    feeds `rules/follow-stream.md` — **the very rule this phase edits**, whose `covers` is the
    stream's shape and what it deliberately omits — as well as `dashboard-ui` and
    `session-commands`. Only `src/bin/oko-probe.rs` is a source of nothing, and its comment is
    simply wrong where it sits.
  - **Not in scope, each a decision rather than an omission:** no `schema: 2`; no `[+]`; no
    path, only the base name; no editor but `hx`; no new field for "Helix with no file",
    which `job: "hx"` plus an absent `file` already distinguishes; and nothing in panex-tui,
    which is a different repository and whose purple identity mark needs no field from here.
- **Exit gate.** **This gate creates its own artifacts and inherits none** — Phase 9's
  `/tmp/oko-9*` files were deleted at its close-out, and a check that silently depends on them
  fails for a reason its text does not mention. Prepare `seq 1 5000 > /tmp/oko-10.txt` and
  `for n in a b c; do seq 1 200 > /tmp/$n.txt; done` — **all `.txt`, so no language server
  starts**, which is what lets the read counts come from the gate and not from an indexer.
  **`/tmp/a.txt` and its siblings are check 8's switch targets, and the names are short on
  purpose**: `:open /tmp/a.txt` is 16 characters, within a keystroke of the
  `:open src/ui.rs` Phase 9 measured at exactly one read, while a name like
  `/tmp/oko-10-a.txt` takes ~3.2 s to type at that same rate and fires the 2 s ceiling *while
  the command is being typed* — two reads per switch instead of one,
  which is a defect in the gate and not in the build. Also `/tmp/oko-10-nostatus.toml` holding
  `[editor.statusline]`, `left = ["file-name"]` and `right = []`.
  **One window, three panes**: a dashboard started with `OKO_DEBUG_READS=1`; a pane running
  `./target/debug/oko --follow > /tmp/oko-10.jsonl` **without** that variable for now; and A, a
  `zsh` in `~/dev/main/oko`. **Every literal below is compact JSON** — `serde_json` writes
  `"file":"main.rs"` with no space after the colon, so that is what a `grep` must carry.
  **panex-tui's card view spawns a third `oko --follow` of its own**, so it stays closed except
  during check 5, and no read is counted while it is open.
  1. **A Helix row carries the file.** In A, `hx src/main.rs`: within 2 seconds a line of
     `/tmp/oko-10.jsonl` matches `"file":"main.rs"` on A's row, beside `"job":"hx"`.
  2. **It follows Helix.** `:open src/ui.rs` → a line matching `"file":"ui.rs"`;
     `:buffer-previous` → `"file":"main.rs"` again. Each within 2 seconds. **This is the check
     that fails a build which publishes the field but never turns tracking on for the
     stream** — with `tracking_helix` false the stream's `sync_helix`, `read_due_screens` and
     screen-update branch all return early, so such a build emits no `file` key ever. (It
     cannot instead publish the *dashboard's* value: the two are separate processes with
     separate `Watcher`s and no shared state.) **This check, and not check 1, is §2.18's
     fan-out measurement**: check 1's read is scheduled by the `jobName` notification, which
     reaches both clients independently of `NOTIFY_ON_SCREEN_UPDATE`, so an iTerm2 that served
     screen updates to one client only would still pass check 1 and fail here.
  3. **The key is absent, not null.** `grep -c '"file":null' /tmp/oko-10.jsonl` is **0** at the
     end of the gate — the whole capture, which is why leg 2 of check 8 appends rather than
     truncates. Then three kinds of row, each read off the last non-blank line at the moment
     the gate reaches it rather than by counting the whole file: **a shell row** and **Oko's
     own row**, neither of which carries a `file` key on the line read for them, and **a Helix row
     whose status line cannot be matched** — `:qa!`, then
     `hx -c /tmp/oko-10-nostatus.toml /tmp/oko-10.txt`, which reads plain `hx` in the table
     (Phase 9, check 5) and must carry `"job":"hx"` with no `file` key here.
  4. **`:new` clears a file that was there.** `:qa!`, then `hx /tmp/oko-10.txt` → a line
     carrying `"file":"oko-10.txt"`. **Then** `:new` → a line carrying `"job":"hx"` and no
     `file`. **The order is the check**: run from check 3's unmatchable Helix instead, `:new`
     answers "no status line found", `file` was never set, and the check passes without ever
     exercising `Open::NoFile`.
  5. **The installed panex-tui still draws its cards.** `cargo install --path .`, then run
     `panex` and press `O` for the card view — the key is bound only when `oko --version`
     answers on `PATH`, which is why the install comes first. Every row renders as it did
     before, ignoring the key it does not know. **This is the check §2.18's whole argument
     rests on**, and it is run against the **installed** build rather than a rebuilt consumer:
     a panex recompiled against the new schema proves nothing about the one a user has. Quit
     the card view before check 8.
  6. **The header still says 1.** `head -1 /tmp/oko-10.jsonl` reads
     `{"oko":"<version>","schema":1}`. Named as a check because a schema bump is the natural
     reflex and check 5 is the only other thing that would catch it.
  7. **A one-shot command subscribes no screen — and this is checked by reading the code, not
     the log.** `grep -n 'track_helix' src/main.rs src/follow.rs` shows **exactly two calls**,
     in the dashboard branch and the stream branch, neither inside `parse_command`'s path.
     **Lines and calls are not the same count here**: if the corrected comment in
     `src/main.rs:run` names the method, the grep prints three lines of which two are calls,
     and the criterion is the calls either way. **Stated as a code check because no runtime check exists**: a
     one-shot never enters `Watcher::run`, which is the only caller of `read_due_screens`, so
     `~/.oko/reads.log` is unchanged by `oko --activate` in *every* build including a wrong
     one — and Phase 9's check 9 already recorded that a stray subscription is invisible to the
     log and the screen alike. A runtime form of this check would be worse than none: it could
     only ever fail falsely, since `--activate` fronts A's tab and that redraw is a real screen
     update for the two watchers that *are* subscribed.
  8. **The reads double, measured as a comparison and not against a literal.** `:qa!` in A,
     then `hx /tmp/oko-10.txt` — check 4 left A on a scratch buffer — and with the card view
     closed, **two legs, same method**:
     - **Leg 1, stream uninstrumented.** Wait 3 s after opening A's file, so its own
       `Due::AtOnce` read lands before the baseline rather than just after it — the same race
       leg 2 waits out. `wc -l ~/.oko/reads.log`; in A, `:open /tmp/a.txt`,
       `:open /tmp/b.txt`, `:open /tmp/c.txt`, pausing a second between them; wait 3 s;
       `wc -l`. Call the growth **N** — 3 at a typing rate that keeps each command inside the
       2 s ceiling, 4–5 with a stray (Phase 9's dated note, on why a stray is expected rather
       than a defect), and 6 from a runner slow enough that each command earns a ceiling read
       of its own.
     - **Leg 2, both instrumented.** Restart **the stream pane only** with
       `OKO_DEBUG_READS=1 ./target/debug/oko --follow >> /tmp/oko-10.jsonl` — the dashboard is
       not restarted — wait 3 s so the restart's own `Due::AtOnce` read lands *before* the
       baseline rather than inside the measurement, then `wc -l ~/.oko/reads.log` and repeat
       exactly. Both watchers write the same fixed read log, so it grows by twice what leg 1
       grew by — **the literal is deliberately not stated here**, because a runner who stops at
       one would fail a correct slow run that reaches 12. **`>>` and not `>`**: check 3's grep is evaluated at the end of the gate, and a
       truncating restart would sweep only post-restart lines — the three row kinds check 3
       names would be gone and the grep would return 0 over a file that never held them. The
       capture then carries two streams and so two header lines, which is why check 6 reads
       `head -1`.
     Call leg 2's growth **M**. **The criterion is `M ≈ 2N`, within ±2 — a ratio and not a
     literal**, which is what "measured as a comparison" has to mean if it is to survive the
     runner. One read per switch per instrumented watcher gives N=3 and M=6; a slower runner
     earns a ceiling read per command in **both** legs and gets 6 and 12, and the ratio holds
     where a fixed range would have failed a correct build. **The build being told apart is the
     one whose stream never reads, and it gives `M = N`** — which no literal range can
     distinguish from a correct build measured at an unknown typing rate. Phase 9's dated note
     is the same lesson one level up: the invariant is a rate, not a count. **One stray costs
     two reads in leg 2 and one in leg 1**, so an unlucky pair can push the difference past ±2;
     that is a re-run, which any counting gate needs and which the disjointness of `M = N` from
     `M ≈ 2N` makes safe to repeat. **This deliberately reverses Phase 5's gate**, which required `--follow` to run
     *without* `OKO_DEBUG_EMITS` so that one log meant one watcher; here two watchers sharing
     one log is the quantity being measured, and leg 1 is what keeps it interpretable.
  9. **An idle Helix still costs nothing, twice over.** Phase 5 check 1's preconditions apply:
     nothing running in a watched pane, no Claude row within a minute of an age bucket, and 3 s
     to let the last read land. Then 60 seconds untouched: `~/.oko/reads.log` **unchanged**, and
     `/tmp/oko-10.jsonl` gains **no non-blank line** — non-blank only, since the keepalive
     counts against any build (Phase 9's dated note).
  10. **`cargo test` is green**, `cargo clippy --all-targets -- -D warnings` is clean, and
      `spec-lint --strict` passes. **Per-binary counts measured at HEAD first, because the
      baseline moved after Phase 9's close-out**: `oko` 48, `oko-probe` 25, `oko-hook` 17
      today, and none of them moves. The stream's own test gains the presence half **in the
      test that has a job-bearing row** — `a_row_without_one_carries_the_job_verbatim`, via
      `plain_row(Some("hx"))` with a file set — while Phase 9's absence assertion **stays where
      it is and stays as it is**: it sits in `a_row_with_a_status_carries_claude_and_no_job`,
      whose fixture is a status-bearing row that must keep carrying no `file` under this
      phase's own rule. **That fixture's deliberately impossible `file` is what forces the
      condition to be "the job is `hx`" rather than "`file` is set"**, and only the unit test
      can tell those two implementations apart.
- **Close-out.** **Reconciliation.** `rules/follow-stream.md` gains `file` in its schema table
  and a line on its conditional presence, and it sits at **87/88** — so **the cut is named
  here rather than deferred**: the `--version` paragraph's last sentence, which repeats what
  `rules/session-commands.md` already says about a stale build falling through to the
  dashboard. `rules/helix-file.md` loses "only the dashboard reads" and gains what replaces it,
  within its 110 cap — **and its frontmatter `covers` ends on that same retired clause**, which
  is the regeneration target `/sync-rules` aims at, so the frontmatter moves with the body.
  `rules/INDEX.md` is regenerated, because it reprints both `covers` and the line counts.
  `README.md`'s "Reading the rows from another program" section gains the field. **§2.17 gets a
  dated note**, on both the "three things this deliberately does not do" list this phase's
  field opens and the "only the dashboard reads" paragraph §2.18 narrows — **and so does
  OQ-12**, whose live text states the general rule this phase reverses ("adding a field a
  consumer must ignore is not a compatible extension…"), following the precedent OQ-12's own
  resolution set when it put a dated note on OQ-7. §2.13's contract sentence is re-read and the
  expected answer is "no change" — the shape of the coupling does not move, only its payload.
  The spec's `note` and `CLAUDE.md`'s observable line are re-read with the expected answer **no
  change**: the dashboard already shows the file, and this phase adds no observable.
  **`specs/INDEX.md` is regenerated regardless of the `note`** — writing this phase's `shipped`
  date makes every phase shipped, which flips the derived rollup from `partial` back to `done`
  by §1.1, and `spec-lint` excludes both indexes from its own checks so nothing else would
  catch the staleness. Commit plan: **on `main`, no branch and no PR**, as Phase 9 took — the
  stream change and the switch first, then the test and the corrected comments, then rules,
  README and the dated notes. **One push.**

### Phase 11 — what an mdview tab has open

*Produces the observable: **yes**, and it changes the observable's own sentence a second time:
"the file open in a Helix tab" becomes "the file open in a Helix or mdview tab". After this
phase a row running mdview reads `mdview <file>` in its process cell, and the stream carries the
same `file` for panex-tui to draw when it chooses to. **The risk is not §2.7's**, since nothing
here reads a screen; it is §2.17's rejected one, a launch argument that stops being the open
file. §2.19 answers it with the fact that mdview cannot change files, and this gate spends its
sharpest checks on the cases in which a value can still outlive its truth — a loop that moves
the file while `jobName` stands still, a pane that goes from one program to the other with no
shell between, and a layout change that must clear nothing.*

- **Scope.**
  - ~~Settle OQ-17 in this phase's review round, not during implementation.~~ Settled
    2026-09-20, in that round: `commandLine` notifies once per file, `jobName` first (OQ-17).
    The round added `commandLine` to the variables `src/bin/oko-probe.rs:watch` subscribes, and
    it stays there as a diagnostic: it is how a later reader sees whether iTerm2 posted a
    change at all, which is the probe's stated job.
  - **The probe** (`src/bin/oko-probe.rs`). A subcommand **`mdview`**, beside `hx`: every
    mdview session of this window, its `jobName`, its `commandLine` verbatim, and what the
    parser makes of it. It is the oracle for why a row says what it says and the tool the
    parser's fixtures are captured with. It appears in the probe's usage text **and** its
    unknown-command message, as `hx` does.
  - **The parser** (`src/iterm/mdview.rs`, new). `JOB_NAME`, which is `mdview`, and a pure
    `open_file` from a command line to `Option<String>`, by §2.19's five rules exactly.
    **Declared in `src/iterm/mod.rs` as `pub mod mdview;` beside `pub mod helix;`**, for the
    reason `helix.rs` is a submodule of `iterm`: it rides the declaration `oko` and `oko-probe`
    already have, and `oko-hook`, which declares `status` alone, never reaches it. Its unit
    tests are **every command line in §2.19's table, verbatim** — captured, not hand-typed —
    each with its expected answer: a base name for the **eleven distinct lines beginning
    `mdview `** (the table's first row and its full-path row share `mdview plain.md`), which
    include `nested.md` for the path with a directory and `-dash.md` for `./-dash.md`, and
    **nothing** for the symlink and `exec -a` rows. Then the rejections the table does not
    reach: a second argument (`mdview a.md b.md`), a leading `-` (`mdview --help`), a control
    character (`mdview "tab<TAB>x.md"`, a real tab), a double-quoted argument containing `\`,
    a single-quoted one containing `'`, and an empty base name (`mdview dir/`).
  - **The watcher** (`src/iterm/watch.rs`).
    - **Three renames.** `track_helix` → `track_files`, `tracking_helix` → `tracking_files`,
      and `sync_helix` → `sync_files` — the last for the reason §2.19 gives for the first:
      it now reconciles two jobs, and a name that says Helix would be the name lying. The
      two callers of `track_files`, in `src/main.rs:run` and `src/follow.rs:run`, follow; nothing
      else calls it.
    - **The clear lives in `apply`'s `jobName` arm, and only there.** When the notified value
      **differs from the one the row holds**, `file` is cleared and then `sync_files` runs; a
      notification carrying the value already held clears nothing. `sync_files` itself never
      clears the file of an `hx` row and never clears an `mdview` row's except by deriving it.
      **This is §2.19's "a change means the value moved"**, and putting the clear anywhere
      `rescan` also reaches is the defect check 6 exists for.
    - **`sync_files` has three arms**, and is called from the same three places `sync_helix`
      is — `apply` on a `jobName` change, `rescan` for every row, and `track_files` for the
      rows that already exist — so an mdview running before Oko started is found as one
      started later is (check 9):
      - **`hx`**: exactly as today — subscribe the screen and mark it `Due::AtOnce` if the
        session is not yet in `screen_subscribed`, otherwise nothing.
      - **`mdview`**: first what every non-`hx` job does today — cancel a screen subscription
        and drop a due read, so a later `hx` in this pane is subscribed afresh and read at
        once. Then, if `(session, "commandLine")` has never been attempted: insert it into the
        existing `subscribed` set, subscribe, and **only if the subscribe succeeded** read
        `commandLine` once and store it (§2.19, "a refused subscribe keeps nothing"). Then
        derive: `file` is the parser's answer on the stored value, or `None` when there is none.
      - **any other job**: cancel a screen subscription, drop a due read, clear `file` — as
        today's non-`hx` branch does.
      **Neither the subscribe nor the read is fatal**, for the reason a screen subscription is
      not: it serves one optional cell.
    - **`commandLine` is held off the row**, in a map on the `Watcher` from session to value,
      and **`apply` stores a `commandLine` notification before it looks for a row** — ahead of
      the early return for a session with no row, so the map stays current for a session
      outside the window (§2.19). Only then, when the session has a row whose job is
      `mdview`, is `file` derived again. Every other row ignores it.
    - **`OKO_DEBUG_READS` logs the `commandLine` read too**, one timestamp, so the cost claim —
      one round trip per session that ever runs mdview, none per file after it — is
      countable. No session id and no command line, for the reason Phase 9 gave for no file
      name.
  - **The table and the stream** (`src/ui.rs:render_row`, `src/follow.rs:row_json`). **One
    predicate answers whether a job is one Oko reads a file for** — `hx` or `mdview` — a free
    function in `src/iterm/watch.rs` added to `src/iterm/mod.rs`'s `pub use watch::{…}`, since
    `watch` is a private module and `ui.rs` and `follow.rs` reach its items only through that
    re-export. Both callers use it, so the table and the stream cannot disagree about which
    rows carry a file. The cell reads `mdview <file>` where it read `hx <file>`; the column
    keeps its width. `row_json` publishes `file` on an `mdview` row; `SCHEMA` stays 1. **The
    tests are assertions inside existing tests, as Phases 9 and 10 placed theirs**: an mdview
    row beside the Helix one in `the_age_is_not_truncated_in_the_drawn_table`, reading
    `mdview plain.md`; the presence half beside the `hx` one in
    `a_row_without_one_carries_the_job_verbatim`; and Phase 10's absence assertion in
    `a_row_with_a_status_carries_claude_and_no_job` **stays as it is** — its deliberately
    impossible `file` on a status row is what forces the predicate to be about the job.
  - **The prose this makes false is corrected in the same pass**, because nothing mechanical
    catches a stale comment and `src/iterm/watch.rs` is a declared source of six rules today
    and seven after this phase, which `/sync-rules` would carry it back into: `src/iterm/watch.rs`'s module
    documentation, whose subscription list names `path` and `jobName` alone; `Row::file`'s
    ("the file open in a Helix pane", and its "`None` is two different things"); the
    documentation of the three renamed items; `src/follow.rs:row_json`'s ("present only on a
    row whose job is `hx`"); the comment in `src/ui.rs:render_row`; the comments at the
    `track_files` call in `src/main.rs:run` and `src/follow.rs:run`; and
    `src/bin/oko-probe.rs:hx`'s ("the stream carries a file only for a row whose job is `hx`").
  - **Outside this repository, one sentence**: mdview's `CLAUDE.md` gains the constraint §2.19
    ends on — Oko reads mdview's open file from its argv, so opening a second file without
    exiting makes Oko wrong, and the fix then is for mdview to announce its file rather than for
    Oko to read its screen — with a pointer to `oko-001` §2.19. It is committed in that
    repository, not here.
  - **Not in scope, each a decision rather than an omission:** no change to mdview's code; no
    screen read of an mdview pane; no column-width change; no scroll position, no path; no
    other pager or reader; nothing for a symlinked or `exec -a` mdview; and nothing in
    panex-tui, whose card draws `mdview` today and needs its own mark to draw the file.
- **Exit gate.** **This gate creates its own artifacts, and runs in a fresh window** — any other
  mdview or Helix pane in the window would add reads and rows the checks do not account for.
  `cargo build`, and let `OKO=~/dev/main/oko/target/debug/oko`: **every `oko` below is that
  build** — the installed one predates this phase until check 10 replaces it.
  - **Files.** `/tmp/oko-11/` holding `plain.md`, `b.md`, `with space.md`,
    `sub dir/nested.md`, `q"uote.md`, `it's.md` and `both'"q.md`, each `printf '# x\n'`;
    `long.md`, `seq 1 5000`, so a held key scrolls it; a symlink `/tmp/oko-11/mdv-link` to
    `$(command -v mdview)`; and `nostatus.toml` holding `[editor.statusline]`,
    `left = ["file-name"]` and `right = []`.
  - **Two tabs.** Tab 1 is split: the dashboard, `OKO_DEBUG_READS=1 $OKO`, and **A**, a `zsh`
    in `/tmp/oko-11/`, so the runner types into A with the table in view. **The dashboard's
    pane is at least 80 columns wide** — stack the two panes if the window cannot give it that
    side by side: under about 73, ratatui's `Min(10)` on `where` outranks the process column's
    `Length(17)` and squeezes it first, and check 2's cut string comes out shorter against a
    correct build. Tab 2 is split:
    `$OKO --follow > /tmp/oko-11.jsonl` in a shell **where `OKO_DEBUG_READS` is not set** —
    exported there, every read in check 7 counts twice — and **O**, the observer.
  - **One helper, in O.** Set `A` to A's session id — `echo ${TERM_SESSION_ID#*:}` in A — and
    define `mark() { echo $(( $(wc -l < /tmp/oko-11.jsonl) + 1 )); }` and
    `row() { tail -n +"$2" /tmp/oko-11.jsonl | jq -c --arg id "$1" 'select(.rows?) | .rows[] | select(.session_id == $id) | [.job, .file]'; }`.
    `n=$(mark)` before a step and `row $A $n` after it print **A's `[job, file]` on every
    snapshot written since**, one per line, `null` where `file` is absent. **Every stream
    criterion below is read this way**, because a snapshot line carries every row and a
    `grep` for a literal cannot say whose it is. Keepalives are blank and `jq` skips them.
  - **"Within 2 seconds"** is `jobName`'s poll with margin (`rules/iterm-api.md`: it is
    poll-driven); OQ-17 saw `commandLine` notify in the same millisecond as `jobName`.
  1. **An mdview row names its file.** `n=$(mark)`; in A, `mdview plain.md`: within 2 seconds
     A's cell reads `mdview plain.md`, and `row $A $n` ends with `["mdview","plain.md"]`. `q`.
  2. **Quotes are read, not stripped, and only the base name is kept.** For each command,
     `n=$(mark)`, run it in A, wait for mdview to draw, and `row $A $n` shows the pair; `q`
     after each. `mdview 'with space.md'` → `["mdview","with space.md"]`, the cell cut to
     `mdview with space`; `mdview 'sub dir/nested.md'` → `["mdview","nested.md"]`;
     `mdview 'q"uote.md'` → `["mdview","q\"uote.md"]`; `mdview "it's.md"` →
     `["mdview","it's.md"]`. The last two are the two quote styles, one each.
  3. **It follows the process, not the job name.** `n=$(mark)`; in A,
     `for f in plain.md 'with space.md' plain.md; do mdview "$f"; done`, pressing `q` three
     seconds after each file draws, and watching A's cell name each file while it is open.
     Then `row $A $n | grep -v null | uniq` reads **exactly** `["mdview","plain.md"]`,
     `["mdview","with space.md"]`, `["mdview","plain.md"]`, in that order — `grep -v null`
     drops the transient OQ-17 predicts at the loop's start and the `zsh` at its end, `uniq`
     the repeats other rows' changes write. **This is the check an implementation reading
     `commandLine` only when `jobName` changes fails**: its capture is `plain.md` alone.
  4. **Absence, not a guess.** `n=$(mark)`; `mdview "both'\"q.md"`; wait 3 seconds: the cell
     reads `mdview`, and `row $A $n | grep '"mdview","'` prints **nothing** — no line pairs
     `mdview` with a file, which also covers the transient line OQ-17 predicts ahead of any
     answer. Whatever iTerm2 writes for an argument needing both quotes, the parser admits no
     escape; a build that strips the outer quotes and keeps what is between names that escape.
     `q`. Then the same for `./mdv-link plain.md`, by the parser's first rule. `q`.
  5. **Leaving mdview clears the cell.** `mdview plain.md`, wait for the name, `n=$(mark)`,
     `q`: within 2 seconds A's cell reads `zsh`, and the first line of `row $A $n` whose job is
     `zsh` carries `null`. **This is the visible half only**: both outputs gate on the job, so
     a stale `file` on a `zsh` row cannot be seen here, and check 8 is where it can.
  6. **A layout change clears nothing — Helix's name as well as mdview's.** Open a new tab C;
     in it, `echo ${TERM_SESSION_ID#*:}` and set `C` in O to that id, **then**
     `hx /tmp/oko-11/b.md`. Back in A,
     `mdview plain.md`, and wait until the table reads `hx b.md` for C and `mdview plain.md` for
     A. `n=$(mark)`; **open a new tab D and close it**, touching nothing in A or C; wait 3
     seconds. `row $A $n` prints only `["mdview","plain.md"]` and `row $C $n` only
     `["hx","b.md"]`, over **at least two lines each** — D's arrival and departure each write
     one. **The stream is the witness, not the cell**: opening D fronts it and hides the table.
     **The Helix half is the one that can fail**: a build that clears on `rescan`'s call derives
     A's file again in the same pass and passes the mdview half, but C is already subscribed,
     gets no `Due::AtOnce`, and reads `["hx",null]` — Phase 9's check 7 defect, in the function
     this phase restructures. A new tab and not a split, for Phase 9's reason: a split resizes
     the Helix pane and its redraw repairs the defect. `:q` in C, close C, `q` in A.
  7. **One round trip per pane, ever, and none per file.** No Helix pane is open now. Open a
     new tab B and `cd /tmp/oko-11`. **Each count is the growth of `wc -l ~/.oko/reads.log`
     between a baseline taken just before the step and a reading 3 seconds after it.**
     (a) `mdview plain.md` → **1**, the subscribe-then-read; `q`. (b) `mdview b.md` → **0**,
     the subscription carried it; `q`. (c) check 3's loop → **0**. (d) `mdview long.md`, wait
     for it to draw, **then** take the baseline; hold `j` for five seconds; → **0**, an mdview
     pane's screen is never read; `q`. **A correct build gives 1, 0, 0, 0.** One that reads
     `commandLine` on every start gives 1, 1, 1, 0 — the loop's first file is a start, and (d)'s
     baseline follows its start. One that treated mdview like Helix grows at every step. Close
     B.
  8. **A file never outlives the job that named it.** `n=$(mark)`; in A,
     `mdview plain.md; hx -c nostatus.toml b.md`, pressing `q` once mdview draws; wait 3
     seconds. **Validity first**: `row $A $n | uniq` shows `mdview` lines and then `hx` lines
     with **no `zsh` line between** them — the direct transition the review round measured in
     3 runs of 3 (§2.19). A `zsh` between voids the step, since the other-job arm clears `file`
     for any build; re-run it. **Then the check**: A's cell reads `hx`, **never `hx plain.md`**,
     and `row $A $n | grep '"hx","'` prints nothing. This Helix has a status line Oko cannot
     match, so no read will ever replace an inherited name, which is what makes this the check
     that sees the clear. `:q!`. Then `hx b.md` → `hx b.md` within 2 seconds, and `:q` →
     `zsh`: Helix otherwise untouched.
  9. **An mdview running before Oko started is found.** With `mdview plain.md` open in A, in
     O: `$OKO --follow | head -2 | tail -1 | jq -c --arg id "$A" '.rows[] | select(.session_id == $id) | [.job, .file]'`
     prints `["mdview","plain.md"]`. The second line is the opening snapshot, which
     `src/follow.rs:run` writes after `track_files` has swept the rows that already exist, so
     the sweep's subscribe-then-read is what this reads. `q` in A.
  10. **The installed panex-tui still draws its cards.** `cargo install --path .`, run `panex`
      in O and press `O`; with `mdview plain.md` open in A, A's card reads `mdview` as it did
      before this phase, and every other card is unchanged. Against the installed panex-tui, as
      Phase 10's check 5 was. **Quit panex**, not only its card view — check 11 runs in O — and
      `q` in A.
  11. **The renames are complete, and a one-shot subscribes nothing.** `grep -rn
      'track_helix\|tracking_helix\|sync_helix' src/` prints **nothing**, and
      `grep -n 'track_files' src/main.rs src/follow.rs` shows **exactly two calls**, in the
      dashboard branch and the stream branch. **And at runtime**, since unlike a screen read the
      `commandLine` subscribe-and-read would sit in the reconciliation `Watcher::connect`'s
      `rescan` already reaches: with `mdview plain.md` open in A, take `wc -l ~/.oko/reads.log`,
      run `OKO_DEBUG_READS=1 $OKO --activate $A` in O, wait 3 seconds: **unchanged**. A one-shot
      that ignored the switch would read A's command line once. `q` in A.
  12. **`cargo test` is green**, `cargo clippy --all-targets -- -D warnings` is clean and
      `spec-lint --strict` passes. **Per binary, from counts measured at HEAD on 2026-09-20**
      — `oko` 48, `oko-probe` 25, `oko-hook` 17 — and with **P** the parser's `#[test]`
      functions: `oko` is **48 + P**, `oko-probe` **25 + P**, and **`oko-hook` stays at 17**.
      The table and stream assertions add nothing to the count, being inside existing tests.
- **Close-out.** **Reconciliation.** **A new `rules/mdview-file.md`**, `max_lines: 70` —
  sources `src/iterm/mdview.rs` and `src/iterm/watch.rs`; covers the gate on `jobName`, why the
  launch argument is the open file and the one mdview change that would end that, the
  subscription and the single read, the loop that makes it a subscription, the map kept for
  sessions outside the window, the parser's five rules and its two answers, the clear on a job
  change, and what the stream carries. **A new rule rather than a section of
  `rules/helix-file.md`**, whose whole subject is reading a screen. Four existing rules change,
  **and all four are at their caps** — `helix-file` 110/110, `follow-stream` 88/88,
  `dashboard-ui` 118/118, `iterm-api` 115/115 — **so each edit that does not fit in place is
  paid for by a cut in the same rule, and the close-out commit names the cut.**
  `rules/helix-file.md`: `track_helix` becomes `track_files` (the same length), the
  `OKO_DEBUG_READS` sentence says it counts command-line reads too, and its frontmatter
  `covers` is re-read. `rules/follow-stream.md`: its `file` table row, "where `job` is `hx` or
  `mdview`". `rules/dashboard-ui.md`: its process-cell sentence, the tight one.
  `rules/iterm-api.md`: `commandLine` among the variables watched. `rules/INDEX.md` is
  regenerated. `README.md` gains an mdview paragraph beside the Helix one, `mdview` in the
  stream section's `file` sentence, and `oko-probe mdview` in its probe list. **The
  `CLAUDE.md` observable line changes** — "the file open in a Helix tab" becomes "the file open
  in a Helix or mdview tab" — and so does the spec's `note`, which regenerates `specs/INDEX.md`.
  **§2.18 gets a dated note** on its last paragraph, whose "no editor but `hx`" this phase
  narrows for the stream; §2.17's list is re-read and the expected answer is no change, since
  its screen mechanism is still `hx` alone. §1's sketch is re-read: its row 3 names the
  *directory* `mdview`, running Claude, and is not this phase's row, so the expected answer is
  no change. OQ-17 was resolved in the review round, and the close-out confirms it still
  describes what shipped. mdview's `CLAUDE.md` sentence is committed in that repository.
  `/tmp/oko-11/` and `/tmp/oko-11.jsonl` are deleted. Commit plan: **on `main`, no branch and
  no PR**, as Phases 9 and 10 took — the spec, OQ-17's resolution and the review record first,
  then the probe, then the parser and its fixtures, then the watcher and the renames, then the
  table and the stream, then rules, README, `CLAUDE.md` and the dated note. **One push.** The
  release is its own `chore:` commit afterwards, as 0.3.0 and 0.4.0 were.

**CORRECTED 2026-09-21 (at the close-out, from running this gate).** Two preconditions this
gate assumes and does not state, each learned by running into it. **The gate passed on all
twelve checks; neither note excuses a failure.**

- **Every timed check needs the screen unlocked.** The first attempt ran on past a screen lock,
  and iTerm2's `jobName` poll slowed until a quit took about 30 s to post and a symlinked
  mdview's start about 4 s — past checks 1 and 4's clocks — and two mdviews started in that
  gap posted nothing at all. It was iTerm2's and not Oko's: an `oko-probe watch` in O saw each
  notification in the same poll as the stream, and missed the same ones. The run of record was
  taken afterwards, unlocked, from check 1 in a fresh window.
- **Check 10's panex must start after the new `oko` has run once.** panex-tui gives
  `oko --version` 300 ms to answer, and the first launch of a binary `cargo install` has just
  written took longer, so a panex started straight after the install bound no `O`. A second
  start drew the cards; one `oko --version` beforehand avoids the first.

**What the run of record measured.** Check 1 named the file 1.45 s after the keystroke and
check 5 cleared it 1.52 s after `q`; check 3's loop read exactly its three pairs in order;
check 6 wrote four lines for D's arrival and departure, A's and C's unchanged in every one;
check 7 grew the log **1, 0, 0, 0**; check 8's transition went `mdview` → `hx` with no `zsh`
between, and the cell read `hx`, never `hx plain.md`. **OQ-17 stands as resolved**: an
`oko-probe watch` over checks 1–8 saw 17 of 17 job changes post `jobName` first and
`commandLine` in the same millisecond, and every start in an already-subscribed pane drew its
one line of plain `mdview`. **And check 4 measured what §2.19 left open**: an argument needing
both quotes is written bare with backslashes — `mdview both\'\"q.md` — which the parser refuses.

### Phase 12 — ready is not idle: work left running in the background

*Produces the observable: **yes**, and it changes the observable's own sentence: a Claude Code
tab is working, waiting for input, ready for a prompt, **or ready with work it started still
running in the background**. After this phase a turn that ends with a background shell, a
`Monitor` or a background subagent still running reads `◔ background`, not `○ ready`, and
reads `○ ready` again once the last of that work has finished and the agent's woken turn has
ended. **The risk is the inverse of the one this fixes**: a row left saying `background` after
the work is gone, which is why the gate spends its checks on the clearing — one task, two tasks
finishing at different times, a prompt typed in between — and on the version skew §2.20's
derived design exists for.*

- **Scope.**
  - ~~Settle OQ-18 and OQ-19 in this phase's review round, not during implementation.~~
    Settled 2026-10-18, in that round: the one word counted is `"running"` (OQ-18), and every
    completion wakes a turn that opens with `UserPromptSubmit` and closes with `Stop` (OQ-19).
    The capture hook lived in scratch projects and went with them; nothing here edits
    `~/.claude/settings.json`. **The hook's fixtures are OQ-18's table**: each test builds a
    `Stop` event from that row's `background_tasks` array, verbatim.
  - **The status file** (`src/status.rs`).
    - **`Entry` gains `background: u32`**, the count of background tasks running when `Stop`
      fired. `Entry::to_json` writes it **only when it is above zero**, as it writes `tool` only
      when there is one; `Entry::from_json` reads it through an optional accessor, and a missing
      or non-numeric value is **zero** — "nothing running", never a corrupt file, for the reason
      a missing `tool` is "no tool".
    - **`Status` gains `Background`** — word `background`, glyph `◔`. **Derived, never written**:
      `as_written` answers `None` for it beside `Stale`, and `parse` does not know the word.
      `Entry::shown` derives it: a written `Ready` whose `background` is above zero shows
      `Background`, carrying the same `Age::bucket` every status carries. It never goes stale —
      only a `Working` ages out, and that test is unchanged.
    - **Tests**: `background_is_derived_and_never_written` (a `Background` entry fails
      `to_json`, and a file whose `status` is `"background"` fails `from_json`);
      `a_ready_with_work_running_shows_background_and_never_ages` (a `ready` with `background: 1`
      written two hours ago shows `Background` with `Age::H1`, and the same entry with
      `background: 0` shows `Ready`); `the_background_key_is_absent_at_zero` (a zero count writes
      no key; a file Phase 3 wrote, with neither `tool` nor `background`, reads as zero).
  - **The hook** (`src/bin/oko-hook.rs`).
    - **`action`'s `Stop` | `StopFailure` arm counts** the entries of the event's
      `background_tasks` array whose `status` is one of OQ-18's words, held as a literal beside
      the arm with OQ-18 cited. A missing array, an empty one, or an entry with no `status` adds
      nothing. **`session_crons` is not read** (§2.20).
    - **`Action::Write` carries the count beside the status and the tool**, and `run` puts it in
      the `Entry`. Every arm but that one writes zero, and the `idle` closure is where that is
      said once — §2.20's rule is total over §2.3's table by construction, as §2.12's is.
    - **`settings_block` does not change**: `Stop` and `StopFailure` are registered bare
      already, so no user re-pastes anything, and the `--print-settings` output is byte-for-byte
      what 0.5.0 prints — check 12 compares them.
    - **Tests**: `only_stop_records_background_work`, built as `only_pre_tool_use_records_a_tool`
      is — `Stop` with OQ-18 (b)'s fixture writes `(Ready, None, 1)`, `StopFailure` given the
      same array writes the same, and **every other event in the table writes zero even when
      handed that same array**, which no real event carries and which is what proves the rule is
      the event's and not the field's; `a_stop_with_nothing_running_is_plain_ready`, over
      fixtures (a) and (e) and an event with no `background_tasks` key at all;
      `a_cron_is_not_background_work`, a `Stop` whose `session_crons` holds one entry and whose
      `background_tasks` is empty, which writes zero. The existing test helper `written` returns
      the count too, and `only_pre_tool_use_records_a_tool` follows mechanically.
  - **The table** (`src/ui.rs`). `STATUS_WIDTH` becomes **17** and its doc comment counts
    `◔ background >10m` — 1 + 1 + 10 + 1 + 4. `render_status` draws `Background` in
    **`Color::Blue`**: not `Green`, which is `ready`'s and would say "done" in colour while the
    word said otherwise, and not `Cyan`, `working`'s. The word is in the plain voice, not
    dimmed — unlike `stale`, it is a claim about the agent. `the_status_column_holds_the_widest_cell_the_ladder_can_produce`
    iterates over `Background` too, and its literal becomes 17.
  - **The stream** (`src/follow.rs`). **No change to `row_json`'s code**: it publishes
    `shown.status.word()`, so the derived value is published as `stale` is. Its doc comment's
    sentence on the effective value — "`stale` included" — names `background` beside it, and
    `background_is_a_status_the_stream_publishes` sits beside
    `stale_is_a_status_the_stream_publishes`. `SCHEMA` stays 1 (§2.20).
  - **The prose this makes false is corrected in the same pass**: `src/status.rs`'s module
    documentation and `Status::Ready`'s ("the turn is over; ready for the next prompt"),
    `Age`'s and `Entry::shown`'s "four statuses", `Entry::tool`'s "`waiting` and `ready` never
    age", `src/ui.rs:render_status`'s "the other three", `src/follow.rs:row_json`'s "`stale` included", and
    the comment on `action`'s `Stop` arm.
  - **Not in scope, each a decision rather than an omission:** no count, task list or
    description on the table or the stream; no process-tree inspection; nothing for
    `session_crons`; no new hook registration; no change to `working`, `waiting` or `stale` or
    to either staleness clock; and nothing in panex-tui, whose fallback arm already draws the
    word (§2.20), and which needs its own glyph for it if it wants one.
- **Exit gate.** **Runs in a fresh window, with the screen unlocked** (Phase 11's close-out),
  and **against the installed build**: the hook Claude Code runs is the one
  `~/.claude/settings.json` names, `~/.cargo/bin/oko-hook`, so the code under test reaches
  these checks only through `cargo install --path .`, done first. A Claude session already open
  picks it up on its next hook firing, since the path does not change. **Every `oko` below is
  that installed build.** The old build is `37da13e`, the 0.5.0 release:
  `git worktree add /tmp/oko-12-old 37da13e`, `cargo build` there, and let
  `OLD=/tmp/oko-12-old/target/debug/oko`.
  - **Two tabs.** Tab 1 is split: the dashboard, `oko`, in a pane **at least 80 columns wide**,
    and **O**, the observer. Tab 2 is split: `oko --follow > /tmp/oko-12.jsonl`, and **C**, a
    shell in a new empty directory `/tmp/oko-12/`, where the runner first takes
    `echo ${TERM_SESSION_ID#*:}` and sets `C` to it in O, and then starts `claude`.
  - **Two helpers, in O.** `mark` as Phase 11 defines it, over `/tmp/oko-12.jsonl`;
    `st() { tail -n +"$1" /tmp/oko-12.jsonl | jq -r --arg id "$C" 'select(.rows?) | .rows[] | select(.session_id == $id) | .status' | sed -n '/^working$/,$p' | uniq; }`,
    C's status on every snapshot since line `$1`, **from its first `working`**, repeats
    collapsed — so a snapshot some other row writes between `mark` and the prompt, carrying C's
    `ready`, is not read as part of the check; and
    `f() { jq -c '{status, background}' ~/.oko/status/$C.json; }`, the file as written.
  - **Each prompt below is typed into C verbatim**, and "the turn ends" means Claude Code's
    prompt is back. **"Within 2 seconds"** is the watcher's tick, which re-reads
    `~/.oko/status` when its mtime moves, with the hook's own start-up as margin.
  1. **Nothing running is `ready`, as before.** Prompt `say hi`. When the turn ends: within 2
     seconds C's cell reads `○ ready`, and `f` prints `{"status":"ready","background":null}`.
  2. **A background shell reads `background`, and `ready` once it ends.** `n=$(mark)`. Prompt
     `Run "sleep 90" with run_in_background, then end your turn without waiting for it.` When
     the turn ends: within 2 seconds the cell reads `◔ background` and `f` prints
     `{"status":"ready","background":1}`. **Then wait**: when the sleep finishes, Claude is
     woken, and that turn ends, the cell reads `○ ready` within 2 seconds and `f` prints
     `background: null`. `st $n` reads **exactly** `working`, `background`, `working`, `ready` —
     the prompt, the `Stop`, the woken turn's `UserPromptSubmit` (OQ-19), its `Stop`. A `ready`
     anywhere but last is a hook that wrote the status before the count.
  3. **A `Monitor`, the same.** `n=$(mark)`. Prompt
     `Start a Monitor on "sleep 60; echo done", then end your turn.` The same three outcomes as
     check 2, with the same `st $n` shape.
  4. **A background subagent, the same.** `n=$(mark)`. Prompt
     `Launch a background agent whose only job is to run "sleep 60" and report back; end your turn without waiting.`
     The same outcomes and the same `st $n`, **with one difference in where its middle
     `working` begins**: the subagent's own tool calls write it (§2.20), so the cell may leave
     `◔ background` for `◐ working` before the report arrives. Whatever the order of those calls
     against the `Stop`, the collapsed sequence is the same four lines, and `background` appears
     in it — the `Stop` always writes it. **One race can hide it**: a subagent `PreToolUse`
     landing within one 100 ms tick (`src/iterm/watch.rs:IDLE_TICK`) of the `Stop` overwrites the
     file before the stream samples it. `f` read at once is the tiebreak; re-run before suspecting
     the hook.
  5. **Two tasks: the count falls and the word holds.** `n=$(mark)`. Prompt
     `Run "sleep 45" and "sleep 150", each with run_in_background, then end your turn.` When the
     turn ends: `◔ background`, `f` shows `background: 2`. When the first is reported and that
     woken turn ends: the cell **still** reads `◔ background` and `f` shows `1`. When the second
     is: `○ ready`, `null`. `st $n` reads exactly `working`, `background`, `working`,
     `background`, `working`, `ready`. **This is the check a build that clears on any woken
     `Stop` fails.**
  6. **A prompt during background work is `working`, and its end goes back to `background`.**
     Prompt as in check 2, with `sleep 120`. While it runs, prompt `say hi`: the cell reads
     `◐ working` during that turn and `◔ background` after it, with `f` showing `1`. Then wait for
     `○ ready`.
  7. **A cron is not background work.** Prompt
     `Schedule a one-shot reminder 30 minutes from now with CronCreate, then end your turn.`
     When the turn ends: `○ ready` and `background: null`. Then prompt `Delete that reminder.`
     `CronCreate` is a deferred tool in Claude Code 2.1.303, present in the session that drafted
     this; on a version without it the check is recorded as not runnable, not passed — the
     outcome follows from the hook never reading `session_crons`, which
     `a_cron_is_not_background_work` covers either way.
  8. **The age, in full.** Prompt as in check 2, with `sleep 420`. Five minutes after the turn
     ends, the cell reads **`◔ background >5m`**, untruncated, in a dashboard pane 80 columns
     wide. **Run check 9 during this wait**, not after it: the sleep ends two minutes after
     `>5m` appears.
  9. **An old dashboard reads it as `ready`, not as a plain tab.** During check 8's wait, with
     `f` showing `background: 1`, open a new pane in Tab 1 and run `$OLD`:
     C's row reads process **`claude`** and status **`○ ready`** — the row an old dashboard
     always drew. **A blank status cell is the failure §2.20's derived design exists to
     prevent**: it is what an old reader does with a status word it cannot parse. Quit it and
     close the pane, and let the sleep end in `○ ready`.
  10. **Stopping a task from `/tasks`, recorded; and the next prompt repairs it.** Prompt as in
      check 2, with `sleep 300`; when the turn ends, stop the shell from `/tasks` without typing a
      prompt. Wait 10 seconds and **record** the cell and `f`: that is OQ-19 (c)'s answer, written
      into OQ-19 at the close-out with §2.20's first hole worded to match. Either reading passes
      this half — it is a measurement, not an assertion. **The assertion is the second half**:
      prompt `say hi`, and when that turn ends the cell reads `○ ready` and `f` prints
      `background: null`.
  11. **The installed panex-tui draws the word.** Run `oko --version` once (Phase 11's
      close-out), then `panex` in O and press `O`; with a background shell running in C as in
      check 2, C's card reads `· background`, and every other card is unchanged. Quit panex.
  12. **Nothing else moved.** `oko-hook --print-settings` is byte-for-byte what
      `/tmp/oko-12-old/target/debug/oko-hook --print-settings` prints, apart from the binary's
      path. `cargo test` is green, `cargo clippy --all-targets -- -D warnings` is clean and
      `/Users/ivapo/dev/main/spec-driven-dev/bin/spec-lint --strict .` passes — it is not on
      `PATH` here (`CLAUDE.md`). **Per binary, from counts measured at HEAD on 2026-10-18** —
      `oko` 55, `oko-hook` 17, `oko-probe` 32 — none falls, and `cargo test -- --list` names
      every test this phase's scope names.
- **Close-out.** **Reconciliation.** `rules/claude-status.md` changes most: its event table's
  `Stop` and `StopFailure` row writes `ready` **and the count**, a section states §2.20's
  derivation, its rule over the table, and its clearing by the next `Stop`, and the holes gain
  the one §2.20 leaves. **It is at its cap, 124/124, and its cap rises** — to whatever the
  section needs, at most 140 — because the rule's subject gained a mechanism and this file is
  the one place that has to say how it works; the commit says so. `rules/dashboard-ui.md`
  (118/118) and `rules/follow-stream.md` (88/88) **pay in place**, as Phase 11's edits did,
  and the commit names each cut: the first's status-column row gains `◔ background` and its
  `Length(14)` paragraph becomes `Length(17)`, counted on the new widest cell; the second's
  `status` row gains `background`. `rules/INDEX.md` is regenerated. `README.md`'s status table
  gains a `◔ background` row beside `○ ready`, and its sentence on what never goes stale names
  it. **The `CLAUDE.md` observable line changes** — "working / waiting for input / ready for a
  prompt for a Claude Code tab" gains "or ready with work still running in the background".
  **§1 gets a dated note** beside its 2026-08-15 one, whose "the shipped one is four" this phase
  makes five; the sketch is re-read and the expected answer is no change, since no row in it
  has background work. **§2.3 gets a dated note** on its `Stop` row's gloss, pointing at §2.20.
  OQ-18 and OQ-19 are resolved in the review round, and the close-out confirms both still
  describe what shipped. `/tmp/oko-12/`, `/tmp/oko-12.jsonl` and the `/tmp/oko-12-old`
  worktree (`git worktree remove`) are deleted. Commit plan: **on `main`, no branch and no
  PR**, as Phases 9–11 took — the spec, OQ-18's and OQ-19's resolutions and the review record
  first, then the status file, then the hook and its fixtures, then the table and the stream,
  then rules, README, `CLAUDE.md` and the dated notes. **One push.** The release is its own
  `chore:` commit afterwards, as 0.3.0 through 0.5.0 were.

**CORRECTED 2026-10-18 (at the close-out, from running this gate).** **The gate passed on all
twelve checks.** Three things about how it was run, none of which excuses a failure:

- **The first attempt ran into a screen lock**, Phase 11's precondition again: every
  AppleScript call to iTerm2 took 9–35 s. Checks 1 and 2 had already read the right
  sequences, but the run of record was taken afterwards, unlocked, from check 1.
- **Tab 1 was not split.** On a 1280-pixel display a vertical split gives each pane 78
  columns, under the 80 check 8 needs, so O was closed and the window sized to give the
  dashboard **81** columns. The runner drove C and read the cell over AppleScript instead of
  from O; check 9's pane was a horizontal split, which kept the width.
- **`claude` ran with `--allowedTools` covering `Bash(sleep *)`, `Monitor`, `Agent`,
  `CronCreate`, `CronDelete` and `TaskStop`**, so no permission dialog could put a `waiting`
  into an exact `st` sequence. The session was in auto mode, and no dialog appeared.

**What the run of record measured.** `st` read exactly the expected sequence in checks 2–6:
four lines for each single task and six for check 5's two. Every transition reached the
stream between **0.12 and 0.20 s** after the status file's mtime, timed by a reader stamping
each stream line as it arrived. The cell, polled over AppleScript, agreed every time, with
the poll's own overhead on top. Check 4 saw §2.20's subagent row: `◔ background` for 7 s after
the `Stop`, then `◐ working` from the subagent's first tool call until the woken turn ended.
Check 7's `CronCreate` ran (`c1ac592d`) and the row read `○ ready`. Check 8 read
`◔ background >5m` untruncated, at five minutes to the second. Check 9's 0.5.0 dashboard drew
C as `claude`, `○ ready`. Check 10 is OQ-19 (c)'s answer, above. Check 11's panex card read
`✻ claude · background`. Check 12: `--print-settings` was identical apart from the path; tests
were **59 / 23 / 35** against 55 / 17 / 32; clippy and spec-lint were clean.

### Phase 13 — a status only from the pane it names

*Produces the observable: **yes**, by removing a falsehood from it. After this phase a tab
reads `claude` and a status only when the session reporting it is running in that tab: not for
a VS Code window opened from it, not for a headless Claude its own Claude ran, not for a
`tmux` server or a background daemon started from it. **The risk is the opposite lie** — an
ordinary `claude` losing its status — so the gate starts there.*

- **Scope — the hook alone** (`src/bin/oko-hook.rs`). §2.21 is the design and its two tables
  the referent.
  - **`enum Place { Pane, Elsewhere, Unknown }`** and a pure function that decides it, with the
    two lookups passed in so the tests can hand it §2.21's table: `session_of(pid) ->
    Option<pid_t>` and `proc_of(pid) -> Option<(parent pid, name)>`. In order: `CLAUDE_PID`
    unset, unparseable or `<= 1` → `Unknown`; `L = session_of(C)`, `None` → `Unknown`;
    `P = proc_of(L)`'s parent, `None` → `Unknown`; `P <= 1` → `Elsewhere`; `proc_of(P)`'s name,
    `None` → `Unknown`; name equal to `iTerm2` or beginning `iTermServer` → `Pane`; otherwise
    `Elsewhere`.
  - **The real lookups**: `libc::getsid`, and `libc::proc_pidinfo` with
    `PROC_PIDT_SHORTBSDINFO` into a `libc::proc_bsdshortinfo` — `pbsi_ppid` and `pbsi_comm`.
    **`pbsi_comm` is a 16-byte field that need not be NUL-terminated** (`iTermServer-3.7.9`
    arrives as `iTermServer-3.7`): read to the first NUL or the end of the array, never past
    it. A return that is not the struct's size is `None`. `Cargo.toml`'s `libc = "0.2"` admits
    versions without that struct, so it is raised to `"0.2.189"`, the version already locked.
    Both lookups are
    `#[cfg(target_os = "macos")]`, with a fallback returning `None` elsewhere, so that the
    crate still builds on Linux as `README.md` says it does.
  - **`run` applies §2.21's outcome table.** `action` is unchanged and still decides what the
    event *means*. An event it maps to nothing asks nothing. `Action::Delete` calls
    `remove_if_owned` without asking. `Action::Write` asks: `Pane` writes; `Elsewhere` calls
    `remove_if_owned` with this event's session id; `Unknown` does nothing. The choice is its
    own function from (`Action`, `Place`) to write, remove-own or nothing, so it is tested
    without a filesystem. `Elsewhere` and `Unknown` each leave one line in
    `~/.oko/hook.log` under `OKO_HOOK_DEBUG`, naming `CLAUDE_PID` and, where known, `P`'s name
    — which is what answers "why has my row no status". **Nothing is ever printed, and the exit
    status stays 0**, on every one of these paths.
  - **The prose this makes false**: the module documentation's "It runs *inside the pane*", and
    the comment above `iterm_session_id()`'s use in `run` that names `tmux` as having no
    identity.
  - **Tests**: `a_pane_iterm_opened_is_the_pane` (`P` named `iTerm2`, and `iTermServer-3.7`);
    `every_other_host_is_elsewhere`, over §2.21's other seven rows — `P` of pid 0, and the names
    `Code Helper`, `2.1.337` (the Bash tool's row), `script`, `screen`, `tmux` and `2.1.337`
    again (`--bg`'s);
    `a_lookup_that_fails_is_unknown`, one case per step above, `CLAUDE_PID` absent included;
    `only_a_write_asks_where_it_is`, the (`Action`, `Place`) function over all six pairs;
    `the_lookups_read_a_live_process` (macOS only): `proc_of(own pid)` gives
    `std::os::unix::process::parent_id()`, `proc_of(1)` answers although pid 1 is root's, and
    `session_of(own pid)` is `Some`.
  - **Not in scope**: `src/status.rs`, `src/follow.rs`, `src/ui.rs` and `src/iterm/` do not
    change; neither does the status file's format, `SCHEMA`, or `settings_block` — no user
    re-pastes anything, and panex-tui sees only fewer false rows. No handling for OQ-22. No
    command that cleans old files.
- **Exit gate.** **Against the installed build** (`cargo install --path .` first), since
  `~/.claude/settings.json` names `~/.cargo/bin/oko-hook`. **Before that install**, save
  `oko-hook --print-settings` to `settings-before.json`, for check 8. Checks 1–3 and 6–8 need
  no hands but an iTerm2 pane; **checks 4 and 5 need a person at VS Code**, and are recorded as
  not run, never as passed, without one. `$U` below stands for the made-up id
  `00000000-0000-0000-0000-000000000013`, so nothing lands on a real tab; **type it out in
  every script and command**, since an unset `U` gives the hook an empty id and every "absent"
  passes for nothing. **No `oko` or `oko --follow` runs during checks 3, 6 and 7**: `$U` is in
  no window, so `sweep_status` deletes its file at the next layout change.
  - **A helper, the installed hook fed one event by hand**, saved as `ev.sh`:

    ```sh
    printf '{"session_id":"gate","hook_event_name":"SessionStart","source":"startup"}' |
      CLAUDE_PID=$1 TERM_SESSION_ID=w0t0p0:00000000-0000-0000-0000-000000000013 \
      ~/.cargo/bin/oko-hook
    echo "rc=$?"
    ```

    In every use below it prints exactly `rc=0`, with `OKO_HOOK_DEBUG` unset and set alike.
  1. **An ordinary `claude` is unchanged.** In a new iTerm2 tab, `claude`, then a prompt that
     runs `sleep 5` with Bash: the row reads `claude`, `◐ working` while it runs with
     `"tool":"Bash"` in the file, then `○ ready`; `/exit` removes the file. **A build whose
     name test is wrong fails here and nowhere else in the unit tests**, which are handed the
     names.
  2. **A nested headless Claude leaves its parent alone.** In that same kind of session, ask
     it to run `OKO_HOOK_DEBUG=1 claude -p 'say ok'` with Bash. A shell loop started beforehand samples the
     pane's `claude_session_id` from its file every 0.1 s: **every sample is the parent's id,
     and none finds the file absent**; the tool's output holds the nested reply, and
     `~/.oko/hook.log` gains an `elsewhere` line — without those two, a `claude -p` that never
     started passes. 0.5.0 fails this.
  3. **The same hook, by hand, in five places.** Before each, remove `$U`'s file and `out`;
     after (d) and (e), which are detached, wait 2 seconds before looking.
     (a) `sh ev.sh $$` typed at a pane's shell → the file **exists**;
     (b) the same line run by Claude's Bash tool → **absent**;
     (c) `script -q /dev/null sh -c 'sh ev.sh $$'` → **absent**;
     (d) `screen -dmS g sh -c 'sh ev.sh $$ > out'` → **absent**, `out` reading `rc=0`;
     (e) `tmux -L g new-session -d "sh -c 'sh ev.sh \$\$ > out'"` → the same.
     (a) is the control: without it a hook that never writes passes the other four.
  4. **The reported case.** Quit VS Code entirely (⌘Q), or `code .` reuses the running one
     and its old environment. Launch it with `code .` from a tab holding only a shell, and send
     the extension a prompt. **No file appears for that tab**, and the dashboard row shows the
     shell and a blank status. Then the repair, on the real thing: that session's id is the
     name of the newest `.jsonl` in the project's directory under `~/.claude/projects/`; seed
     the tab's status file with it as `claude_session_id` (the shape of any other file there)
     and send a second prompt. **The file is gone within 2 seconds.**
  5. **VS Code's integrated terminal.** In that VS Code's terminal, record
     `echo $TERM_SESSION_ID` (OQ-21's answer), start `claude` and send a prompt: no file under
     that id appears or changes.
  6. **A real multiplexer and a background session.** With `TERM_SESSION_ID=w0t0p0:$U` set,
     run `claude -p 'say ok'` inside a private `tmux -L g` server started for this, and
     `claude --bg 'say ok'` in a trusted directory with no daemon already running
     (`pgrep -f bg-pty-host` prints nothing, so the daemon takes this command's environment),
     each with `OKO_HOOK_DEBUG=1`: `$U`'s file never appears, and
     `~/.oko/hook.log` gains an `elsewhere` line naming `tmux` for the first and, for the
     second, the Claude binary's own process name (`claude --version`'s number on the native
     build). **The log line is the
     assertion that the hook ran at all** — an absent file alone also passes for a hook that
     never fired. `claude rm` the session afterwards.
  7. **Repair removes only its own.** Seed `$U`'s file with `claude_session_id` `gate`; run
     check 3(b): the file is gone. Seed it with `someone-else`; run it again: byte-for-byte
     unchanged.
  8. **Nothing else moved.** `oko-hook --print-settings` matches `settings-before.json`; `oko --follow`'s header still reads `schema: 1`; `git diff` for the phase
     touches nothing under `src/` but `src/bin/oko-hook.rs`; `cargo test` is green,
     `cargo clippy --all-targets -- -D warnings` clean, and
     `/Users/ivapo/dev/main/spec-driven-dev/bin/spec-lint --strict .` passes. Per binary, from
     counts measured at HEAD on 2026-12-05 — `oko` 59, `oko-hook` 23, `oko-probe` 35 — none
     falls, and `oko-hook` lists the five tests named above.
- **Close-out.** **Reconciliation.** `rules/claude-status.md` changes: "The file, and the
  join" states §2.21's rule, its three outcomes and the repair; its `tmux` sentence is
  corrected; the holes gain OQ-22 and the cases given up. **It is at its cap, 140/140, and the
  cap rises** to what that needs, at most 160, and the commit says so. `rules/INDEX.md` is
  regenerated. `rules/follow-stream.md` and `rules/dashboard-ui.md`: re-read, expected "none
  needed" — a row is still a Claude row iff a file exists. `README.md`'s status-column setup
  gains the Claude Code 2.1.214 minimum, which sessions report nothing (`tmux`, `screen`,
  other nested terminals, VS Code, background sessions), and the `rm` for a file an earlier
  build left behind. `CLAUDE.md`'s observable line and §1: **none needed** — both describe
  what a tab's own Claude reports. OQ-21 is resolved from check 5 if it ran. Commit plan:
  **on `main`**, as Phases 9–12 took — the spec and its review record first, then the hook and
  its tests, then rules, README and the dates. **One push.** The release is its own `chore:`
  commit afterwards.

**NOTE 2026-12-05 (from running this gate). Checks 1, 2, 3, 6, 7 and 8 passed; checks 4 and 5
were not run**, needing a person at VS Code, so the phase has no `shipped` date yet. How the
run differed from what is written above:

- **An `oko --follow` belonging to the author's `panex` stayed running** through checks 3, 6
  and 7 rather than being stopped. The one tab the gate opened was open before they began, and
  each "absent" in 6 is backed by its `elsewhere` log line. Check 3's are backed by its control
  and, with `OKO_HOOK_DEBUG` set, by the log lines for (b)–(e).
- **Check 6's `tmux` command must leave Claude a descriptor on the pane's terminal.** The first
  attempt redirected all three: `tmux` saw the pane's terminal close, ended the pane and its
  server, and left `claude` a child of `launchd` with no terminal. The hook refused it,
  rightly, logging no host name. Redirecting stdout alone logged `host=tmux`.
- **Check 1 ran with `claude --model haiku --allowedTools 'Bash(sleep 5)'`**, and read the row
  from a second `oko --follow` rather than from the dashboard's cell.

Measured: check 1's file went `ready`, `working`, `working` with `Bash`, `working`, `ready`,
and `/exit` removed it; check 2 took 23 samples, all the parent's id; `--bg` logged
`host=2.1.337`; tests were **59 / 28 / 35** against 59 / 23 / 35.

**NOTE 2026-12-05, later the same day. Checks 4 and 5 ran, with the author at VS Code, and
passed: the gate passes on all eight, and the phase is shipped.**

- **Check 4.** VS Code was quit and relaunched with `code .` from the tab holding only a shell.
  The extension's prompt left that tab with no status file. Then a file was seeded for the tab,
  owned by that session's id: **it was gone in the same second as the next prompt**.
- **The repair of the originally reported file was not isolated.** A prompt was sent to the old
  VS Code before it was quit, and the file was gone afterwards, but either that prompt or the
  quit's `SessionEnd` could have removed it. The seeded file is what check 4's repair rests on.
- **Check 5.** The integrated terminal showed the tab's id (OQ-21). A `claude` there was sent a
  prompt and answered, and no status file appeared for the tab.

### Phase 14 — a tab whose conversation moved to the background

*Produces the observable: **yes**. A tab left with `←` reads what its conversation is doing,
where 0.6.0 leaves its last status, usually a false `ready`. **The risk is §2.21's lie coming
back**, a background session on a tab that is not its own, so half the gate is refusals.*

- **Scope — the hook, and one lookup in `src/status.rs`.** §2.22 is the design.
  - **In `src/status.rs`, a new `pane_owned_by(dir, claude_session_id) -> Option<String>`**: the
    `iterm_session_id` of the entry in `dir` with that owner, the newest `at` where there are
    several, reading only `.json` files as `Store::refresh` does. A missing
    directory is `None`; an unreadable file is skipped.
  - **In `src/bin/oko-hook.rs`, `struct Peer { pid: i32, session_id: String, job_id:
    Option<String>, parked_job_id: Option<String> }`** and its parser from `pid`, `sessionId`,
    `jobId` and `parkedJobId`. No `pid` or no `sessionId` is not a peer.
  - **`job_of(me: i32, ending: bool, job_dir: Option<&str>, peers: &[Peer]) -> Option<String>`**,
    pure: `me`'s `job_id` where `me` is among the peers, `None` if it has none. Where `me` is
    absent: `None` unless `ending`, and then the last component of `job_dir`, or `None` if any
    peer's `job_id` equals it. `ending` is `Action::Delete`; `job_dir` is `CLAUDE_JOB_DIR`.
  - **`moved_tabs(me: i32, job: &str, peers: &[Peer]) -> Vec<&Peer>`**, pure: the peers other
    than `me` whose `parked_job_id` is `job`.
  - **The directory** is `$CLAUDE_CONFIG_DIR/sessions` where that is set and not empty, else
    `$HOME/.claude/sessions`. `<CLAUDE_PID>.json` is read first, and the rest only if it has a
    `jobId`, or if it is missing, the action is `Delete` and `CLAUDE_JOB_DIR` is set.
  - **`moved(action) -> (Status, Option<String>, u32)`**, pure: `Write` as it is, `Delete` as
    `(Ready, None, 0)`.
  - **`run`** does §2.21's effect first, unchanged. Then, if the place is `Elsewhere`, for each
    of `moved_tabs` whose own `place` is `Pane` and whose `session_id` has a pane, it writes
    `moved(action)` there with `claude_session_id` = that peer's `session_id`. **`Delete` must
    now ask where it is too**, for this step alone: its §2.21 effect stays `RemoveOwn` whatever
    the answer. An event `action` maps to nothing still looks nothing up. **The early return when
    the hook has no `TERM_SESSION_ID` becomes a skip of §2.21's effect alone**: a daemon started
    without the variable has moved tabs like any other. A failure for one tab is logged under
    `OKO_HOOK_DEBUG` and does not stop the next. Nothing is printed; the exit status stays 0.
  - **The prose this makes false**: the module documentation's "a write is made only after
    `place` has found the session in a pane", `run`'s comments "Only a write asks where the
    session is" and the one on having no iTerm2 identity. The test
    `only_a_write_asks_where_it_is` still holds of `effect` and is renamed
    `the_place_changes_only_a_write`.
  - **Tests**: in `oko-hook`, `a_moved_tab_is_found_by_its_job` (matched after the background
    `session_id` changed; `me` never matched; two tabs both found);
    `no_job_moves_no_tab` (`me` absent and not ending, `me` without `job_id` though `job_dir` is
    set, a peer with neither field);
    `an_ending_session_is_known_by_its_job_dir` (`me` absent: found; a peer still holding the
    job: `None`; no `job_dir`: `None`);
    `a_session_file_parses_or_is_no_peer`; `an_ended_conversation_leaves_its_tab_ready`
    (`moved` on both actions, tool and count kept on `Write`). In `src/status.rs`,
    `a_pane_is_found_by_its_owner` (found, not found, no directory, a corrupt file beside it, the
    newer of two).
  - **Not in scope**: the status file's format, `SCHEMA`, `settings_block`, `src/iterm/`,
    `src/follow.rs`, `src/ui.rs`. Nobody re-pastes settings, and panex-tui needs no change.
    Nothing for OQ-22 or OQ-24.
- **Exit gate.** Checks 1–4 use the built `target/debug/oko-hook`, **with `HOME` set to a fresh
  directory `G`**, so neither the real status files nor Claude Code's are read or written, and
  `CLAUDE_CONFIG_DIR` unset. They run from the Bash tool of a Claude in an iTerm2 pane, where
  `$CLAUDE_PID` is a process *in a pane* and the tool's own shell `$$` is one *elsewhere*
  (§2.21's table). The fixture, rebuilt before each check: `G/.claude/sessions/$$.json` with
  `pid` `$$`, `sessionId` `bg-1`, `jobId` `job-1`; `G/.claude/sessions/$CLAUDE_PID.json` with
  `pid` `$CLAUDE_PID`, `sessionId` `tab-1`, `parkedJobId` `job-1`;
  `G/.oko/status/PANE-1.json`, a `ready` owned by `tab-1`.
  Events are fed on stdin with `CLAUDE_PID=$$`, `TERM_SESSION_ID=w0t0p0:PANE-2` and `session_id`
  `bg-1`, and `CLAUDE_JOB_DIR` unset but where a check sets it. Every run exits 0 and prints
  nothing, and `PANE-2.json` never exists.
  1. **Written to the right tab.** `PreToolUse` with `tool_name` `Bash`: `PANE-1.json` reads
     `working`, `"tool":"Bash"`, owner `tab-1`. `Notification` `permission_prompt`: `waiting`.
     `Stop` with one running background task: `ready`, `"background":1`. The installed 0.6.0
     hook, given the first of these, leaves the file unchanged. The first again with
     `TERM_SESSION_ID` and `ITERM_SESSION_ID` unset: the same result as with them.
  2. **Refused, `PANE-1.json` byte-for-byte unchanged** by `PreToolUse`, with one change to the
     fixture each: (a) the tab's `parkedJobId` is `job-2`; (b) it is absent; (c) `$$.json` has no
     `jobId`; (d) the tab's file names a `pid` that is *elsewhere*, a `sleep` started by the same
     tool call; (e) it names a `pid` that has exited; (f) `PANE-1.json` is owned by `other`;
     (g) `G/.claude/sessions` does not exist.
  3. **Endings.** `SessionEnd` from `bg-1` over a `working` leaves `PANE-1.json` as `ready`,
     owner `tab-1`. **The same with `$$.json` removed and `CLAUDE_JOB_DIR=G/.claude/jobs/job-1`**:
     the same result. That again, with a third session file, `pid` 1,
     `sessionId` `bg-0`, `jobId` `job-1`: byte-for-byte unchanged, which is the nested
     `claude -p`. `SessionEnd` with `session_id` `tab-1`, `CLAUDE_PID` the pane's and
     `TERM_SESSION_ID=w0t0p0:PANE-1` removes it.
  4. **`/clear`, both ways round.** `SessionEnd` `clear` from `bg-1` and `SessionStart` `clear`
     from `bg-2`, in each order: `ready`, owner `tab-1`.
  5. **The real thing, against the installed build** (`cargo install --path .`). In a tab whose
     conversation was moved with `←`, while it works: `oko --follow` reports that tab `working`,
     and `ready` or `background` after its turn ends. Its status file's owner is the tab's
     original session id throughout. **An already moved tab will do**, and is the reported case.
     Every other Claude tab's row still agrees with what that tab shows. **Then an ending, which
     needs a person at a throwaway tab**: `claude`, a prompt that runs `sleep 60`, `←`, and
     `claude stop <job>` while it sleeps. The row reads `ready` within 2 seconds, **three times
     out of three**, since the file is gone at only some endings, and check 3 is what covers both; exiting that `claude` then
     removes the status file. Recorded as not run, never as passed, without one.
  6. **Nothing else moved.** `oko-hook --print-settings` is the same before and after; `git diff`
     for the phase touches nothing under `src/` but the two files named; `cargo test` is green,
     from 59 / 28 / 35 (`oko` / `oko-hook` / `oko-probe`) at HEAD on 2026-12-23 to 60 / 34 / 36,
     `src/status.rs`'s test counting in all three; `cargo clippy --all-targets -- -D warnings`
     and `spec-lint --strict .` are clean.
- **Close-out.** `rules/claude-status.md`: "Which sessions are written" gains the moved tab, the
  *elsewhere* row and "no status, on purpose" are corrected, and the holes gain OQ-24 and the
  reliance on an undocumented field. It is at its cap, 160/160, which rises to at most 180, and
  the commit says so. `rules/INDEX.md` is regenerated. `rules/follow-stream.md` and
  `rules/dashboard-ui.md`: none needed, since a row is still a Claude row iff a file exists.
  `README.md`'s list of sessions that report nothing is corrected for background sessions. §1 and
  `CLAUDE.md`'s observable: none needed. Commit plan, on `main`: the spec and its review; the
  hook and its tests; the rule, README and dates. One push. The release is its own `chore:`
  commit afterwards.

**NOTE 2026-12-23 (from running this gate). Checks 1–4 and 6 passed. Check 5 ran against a
stand-in and not in an iTerm2 tab**, so the phase has no `shipped` date yet.

- **Checks 1–4** ran on the debug build and again on the installed one. Tests are 60 / 34 / 36.
- **Check 5's stand-in**: real `claude` 2.1.357 sessions and the installed hook, under a small
  pseudo-terminal program named `iTermServer-t`, which §2.21's rule takes for a pane, each with a
  made-up pane id. The status file was read, not `oko --follow`. In seven runs of seven: `←` kept
  the owner; a tool run in the moved conversation read `working` with `Bash`; `claude stop` while
  it ran gave `ready`. In the two runs that watched for the tab's `claude` to quit, its exit
  removed the file. Leaving agent view took a second pair of `ctrl+c`.
- **Not run**: a moved conversation in a real tab, seen through `oko --follow`. The tab first
  reported had been given a new session before the build was installed.

### Phase 15 — background work outlives a clear

*Produces the observable: **yes**. A tab cleared while a background task runs, and whose file
holds the count, reads `background` where it now reads `ready`. The risk is a `background` that never ends, so the gate watches one
end with nobody at the keyboard.*

- **Scope — the hook, and one lookup in `src/status.rs`.** §2.23 is the design.
  - **In `src/status.rs`, a new `background_of(dir, iterm_session_id) -> u32`**: the `background`
    of that pane's file. No file, or one that does not parse, is `0`.
  - **In `src/bin/oko-hook.rs`, a variant `Action::Clear`**, which `action` returns for
    `SessionStart` with source `clear`; `startup` and `resume` stay as they are. For `SessionEnd`
    with `reason` `clear`, `action` returns `None`; any other reason, or none, is `Delete`.
  - **`effect` treats `Clear` as it does `Write`**, in all three places.
  - **`moved` becomes `written(action, held: u32)`**, since both callers now use it for both:
    `Clear` is `(Ready, None, held)`, and `Write` and `Delete` are unchanged and ignore `held`.
    Each caller passes `background_of` for the pane it is about to write: this session's own in
    `run`, the tab's in `write_moved_tabs`.
  - **The prose this makes false**: `action`'s comment that every event but `Stop` clears the
    count, and the one above `idle` that only two arms are spelled out; the documentation of
    `Action` and of the renamed `moved`; `Entry::background`'s in `src/status.rs`, and
    `remove_if_owned`'s account of `/clear`.
  - **Tests**: in `oko-hook`, `a_clear_keeps_the_running_count` (`action` gives `Clear`; `written`
    keeps `held` for it and ignores it for `Write` and `Delete`; `effect` in the three places);
    `the_end_of_a_clear_does_nothing` (reason `clear` is no action; `other` and an absent reason
    are `Delete`). In `src/status.rs`, `a_count_is_read_back_from_a_pane` (a count, none, no file,
    a corrupt file). The test helper named `written` is renamed `action_writes`.
  - **Not in scope**: OQ-26; the status file's format, `SCHEMA`, `settings_block`, which already
    registers both events; `src/iterm/`, `src/follow.rs`, `src/ui.rs`; panex-tui.
- **Exit gate.** Checks 1 and 2 feed the built hook by hand with `HOME` set to a fresh directory,
  as Phase 14's do and from the same place, a Bash tool of a Claude in an iTerm2 pane.
  1. **An ordinary tab.** `CLAUDE_PID=$CLAUDE_PID`, `TERM_SESSION_ID=w0t0p0:PANE-1`, and a
     `PANE-1.json` that is `ready`, `background` 2, owner `old`. `SessionEnd` `clear` from `old`:
     byte-for-byte unchanged. Then `SessionStart` `clear` from `new`: `ready`, 2, owner `new`. In
     the other order: the same status, count and owner. From a `working` with a `tool`: `ready`, no count, no
     tool. With no file: `ready`, no count. `SessionStart` `startup` over the count: `ready`, no
     count. `SessionEnd` `other` from its owner: absent.
  2. **A moved tab.** Phase 14's fixture, `PANE-1.json` holding `background` 2: `SessionEnd`
     `clear` from `bg-1` and `SessionStart` `clear` from `bg-2`, in each order: `ready`, 2, owner
     `tab-1`. Phase 14's checks 1–4 all still pass; its check 4 starts from a `working`, so it
     still expects no count.
  3. **The real thing, against the installed build**, in a pane or in Phase 14's stand-in for
     one: a `claude` whose agent starts `sleep 40` in the background, then `/clear`, then nothing
     typed. The file reads `ready` with `background` 1 and a new owner after the clear, and, once
     the sleep ends, `working` and then `ready` with no count, **all with no key pressed**. A
     second session with a `sleep 300` that is prompted after the clear: `background` 1 after that
     turn. **0.6.0 with Phase 14 fails the first**, reading no count after the clear. A third whose
     agent starts a `Monitor` on `sleep 30`: as the first. (A subagent would test less: its tool
     call has already written over the count, §2.23.)
  4. **Nothing else moved.** `oko-hook --print-settings` is unchanged; under `src/` the phase
     touches only the two files named; `cargo test` goes from 60 / 34 / 36 to 61 / 37 / 37,
     `src/status.rs`'s test counting in all three; clippy with `-D warnings` and
     `spec-lint --strict .` are clean.
- **Close-out.** `rules/claude-status.md`: the event table splits `clear` out of `SessionStart` and
  `SessionEnd`; "Background work" states the exception; the moved tab's `SessionEnd` sentence and
  the join's account of `/clear` are corrected; the holes gain OQ-26, the clear with a subagent at work, and that
  a `/clear` no longer drops the count of a task stopped from `/tasks`. It is at 179/180, so it pays
  in place or its cap rises to at most 190, and the commit says so. `rules/INDEX.md` regenerated.
  `README.md`, §1 and `CLAUDE.md`'s observable: none needed, since `background` already means
  this. `rules/follow-stream.md` and `rules/dashboard-ui.md`: none needed. Commit plan, on `main`:
  the spec and its review; the hook and its tests; the rule and dates. One push.

**NOTE 2026-12-24 (from running this gate). All four checks passed, and the phase is shipped**,
ahead of Phase 14, which waits only for its check in a real tab.

- **Checks 1 and 2** ran on the debug build, with Phase 14's checks 1–4 passing beside them. The
  build before, given check 1's two events, lost the count.
- **Check 3** ran in Phase 14's stand-in, on the installed build. The shell and the `Monitor`:
  `ready` with 1 and a new owner after the clear, `working` 28 seconds later when the task ended,
  then `ready` with none, no key pressed. The prompted one: 1 after its turn. In all three,
  closing the terminal removed the file.
- **Check 4.** Tests are 61 / 37 / 37.

### Phase 16 — a prompt that was answered

*Produces the observable: **yes**. A tab whose permission prompt was approved reads `working`
while the command runs, and one whose prompt was refused reads `ready`, where both now read
`waiting`. **The risk is clearing a `waiting` that is true**, so the gate also watches prompts
nobody has answered.*

- **Scope — the hook, and the store that reads its files.** §2.24 is the design.
  - **In `src/status.rs`, `Entry` gains `session_file: Option<String>`**, written only when set and
    read as optional, as `tool` is. An older dashboard ignores the key.
  - **`answer_of(text: &str) -> Option<(Status, OffsetDateTime)>`**, pure, over a session file's
    text: `busy` is `Working`, `idle` is `Ready`, `shell` is `Background`, with the time from
    `statusUpdatedAt` (milliseconds). Any other word, a missing field or bad JSON is `None`.
  - **`Entry::answered(&self, status, at) -> Entry`**: a copy with that time, no
    `session_file`, and: for `Working`, that status, `background` 0 and a `tool` that is set, since
    `Entry::shown` asks only whether there is one; for `Ready`, that status, 0 and no tool; for
    `Background`, a `Ready` with `background` 1, which `shown` turns into the word.
  - **`Store` keeps, per pane, the session file's mtime and its last answer.** `Store::refresh`
    updates them **after its directory gate, on every call**: that gate returns early when the
    directory has not moved, which is the case this phase is for. Only entries that are `Waiting`
    with a `session_file` are looked at. An mtime that has not moved is not re-read; a failed
    `stat` or read is no answer. What belongs to an entry that was replaced or removed is dropped,
    so a second prompt in the same pane starts with none.
  - **`Store::status_of`** shows the answered entry where there is an answer.
  - **In `src/bin/oko-hook.rs`, `Peer` gains `waiting: bool`**, true where the file's `status` is
    `waiting`, and **`open_prompt(me: i32, peers: &[Peer]) -> Option<i32>`**, pure: the peer to ask
    is the one whose `job_id` is `me`'s `parked_job_id` where `me` has one, and `me` where it has
    none; its `pid` if it is waiting, else `None`. `me` not among the peers is `None`. The file named is `sessions_dir()/<that pid>.json`.
  - **It is looked up once per event, for a `Waiting` alone**, and handed to both callers of
    `entry`, `run` and `write_moved_tabs`. `<CLAUDE_PID>.json` is read first, and the rest of the
    directory only if that one has a `parkedJobId`. No `CLAUDE_PID` is `None`.
  - **The prose this makes false**: `src/status.rs`'s module documentation, "in one direction" and
    "two of the five statuses are derived"; `Status::Waiting`'s; `Age`'s "time since the last hook
    fired"; `Store::refresh`'s "this is one `stat`"; `action`'s comment that the next
    tool call is what clears a stale `waiting`; `src/iterm/watch.rs`'s on the tick being one `stat`.
  - **Tests**: in `src/status.rs`, `a_session_file_says_how_a_prompt_was_answered` (`answer_of` on
    `busy`, `idle`, `shell`, `waiting`, an unknown word, no `statusUpdatedAt`, not JSON);
    `an_answered_prompt_stops_waiting` (a `Store` over two scratch files, the status directory
    untouched between steps: `waiting`, then `busy`, then `idle`, then `shell`; the age counted from the answer;
    the longer clock; the session file deleted: `waiting`; a new `waiting` entry: `waiting`);
    `the_session_file_key_is_absent_when_unset`. In `oko-hook`, `only_an_open_prompt_names_its_file`
    (`me` waiting; `me` busy; with a parked job: the job waiting, the job busy while `me` is waiting,
    the job absent, another job waiting; `me` absent). `Peer`'s own parser test gains the new field.
  - **Not in scope**: what is open in OQ-28, and OQ-29; `settings_block`, `SCHEMA`, `src/follow.rs`, `src/ui.rs`;
    panex, which draws the words it is given.
- **Exit gate.**
  1. **The hook by hand**, with `HOME` a fresh directory, from the Bash tool of a Claude in an iTerm2
     pane, as in Phase 14's checks. `Notification` `permission_prompt` with a session file for
     `$CLAUDE_PID` saying `waiting`: `PANE-1.json` is `waiting` with that `session_file`. The file
     saying `busy`, and no file: `waiting`, no key. `CLAUDE_CONFIG_DIR` set to a second directory:
     the path is under it. `PostToolUse` after the first: `working`, no key. **A moved tab**, by
     Phase 14's fixture with `"status":"waiting"` added to `$$.json` and `"status":"busy"` to the
     tab's: `agent_needs_input` from `tab-1`, with `CLAUDE_PID` the pane's and
     `TERM_SESSION_ID=w0t0p0:PANE-1`, and `permission_prompt` from `bg-1`, in each order and after
     each event: `waiting`, the key names `$$.json`, owner `tab-1`. The first again with `$$.json`
     saying `busy`, and the tab's own file once `busy` and once `waiting`: no key. Every run exits 0 and prints nothing.
  2. **The real thing, against the installed build**, in a throwaway iTerm2 tab with `oko --follow`
     running: a `claude --permission-mode default` told to run
     `python3 -c "import time; time.sleep(30)"` in the foreground.
     (a) Left unanswered for 60 seconds: `waiting` throughout, once it appears. (b) Approved:
     `working` within 1 second, and until the command ends. (c) Refused with Esc: `ready` within
     1 second, with nothing typed. (d) Two subagents with that prompt each, both prompts open and both
     approved within 30 seconds, before either command can end: approving one leaves `waiting`,
     approving both gives `working`. (e) In a tab moved with `←`, the prompt opened, and
     approved **once the row reads `waiting` and within 5 seconds of the prompt appearing**: `working`
     within 1 second. A row that never read `waiting` tested nothing, and is run again. **The build
     before fails (b), (c) and (e).**
  3. **panex shows (b)**, restarted so that it runs the installed `oko`, with no change to panex.
  4. **Nothing else moved.** `oko-hook --print-settings` is unchanged; under `src/` only the two
     files named, and comments in `src/iterm/watch.rs`; `cargo test` goes from 61 / 37 / 37 to
     64 / 41 / 40, `src/status.rs`'s three counting in all three; clippy with `-D warnings` and
     `spec-lint --strict .` are clean.
- **Close-out.** `rules/claude-status.md`: the opening claim that Oko never reads Claude Code, the
  file's format, what ages a status, and the holes: the refused permission goes, "a user interrupt
  fires nothing" is corrected, and what is open in OQ-28, and OQ-29, come. It is at 185/190, so it pays in place or its cap rises to
  at most 200, and the commit says so. `rules/dashboard-ui.md`: the tick is no longer one `stat`;
  it is at its cap, so it pays in place. `rules/INDEX.md` regenerated. `README.md`: "Two things
  nothing reports" loses the refusal, and the setup section's "the two cases nothing reports at all"
  is corrected with it. `rules/follow-stream.md`, §1 and `CLAUDE.md`'s observable:
  none needed, since every word keeps its meaning. Commit plan, on `main`: the spec and its review;
  the code and its tests; the rules, README and dates. One push. Installing replaces the hook every
  open Claude session runs, so it waits until the owner says nothing important is running.

**NOTE 2026-12-30 (from running this gate). Checks 1 and 4 passed. Check 2 ran against a stand-in
and not in an iTerm2 tab, and check 3 has not run**, so the phase has no `shipped` date yet.

- **Check 1** ran on the debug build and again on the installed one. **Check 4**: tests are
  64 / 41 / 40.
- **Check 2's stand-in**: real `claude` 2.1.358 sessions and the debug hook, under a copy of `tmux`
  named `iTermServer-t`, which §2.21's rule takes for a pane, and a small reader over `Store`
  polling every 100 ms in place of `oko --follow`. (a) unanswered for 20 seconds: `waiting`
  throughout; (b), (c) and (e): the row changed within 0.15 seconds of the key.
- **Not run**: (d), two prompts open at once, on this build; anything in a real tab or in panex.
