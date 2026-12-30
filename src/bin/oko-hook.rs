//! The hook Claude Code runs. Phase 3 of `specs/tab_dashboard_spec.md`.
//!
//!     oko-hook                    read one hook event on stdin, write one status file
//!     oko-hook --print-settings   print the registration block for ~/.claude/settings.json
//!
//! It is the one place where Claude Code's session id and iTerm2's `TERM_SESSION_ID` are both
//! readable, and §2.4's join is made by writing them into the same file. **The variable names a
//! pane; it does not say the session is in it** — anything started from a pane inherits it,
//! wherever it then runs. So a session writes to the pane it names only after [`place`] has found
//! it in a pane iTerm2 opened (§2.21). The one session that writes from elsewhere is a tab's own
//! conversation after `←` moved it to the background, and it writes to that tab, found through
//! Claude Code's session files and never through the variable (§2.22).
//!
//! **It is silent on both streams and exits 0 on every path**, including its own failures.
//! For `UserPromptSubmit` and `SessionStart`, Claude Code adds plain-text stdout to Claude's
//! context — a stray `echo` here would prepend text to the user's prompt in every Claude
//! session on the machine. And for `SessionStart` and `SessionEnd` it shows *stderr* to the
//! user, so a diagnostic there is just as visible. Set `OKO_HOOK_DEBUG` to get the errors
//! in `~/.oko/hook.log` instead.
//!
//! A binary rather than a shell script because parsing this JSON in shell needs `jq`, which
//! is present here and guaranteed nowhere.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use time::OffsetDateTime;

// `status` and nothing else: this binary has no `iterm` reference at all, and giving it
// one would compile perfectly and show up only as three extra tests (§4, Phase 8 check 3).
#[path = "../status.rs"]
mod status;

use status::{Entry, Status, background_of, pane_owned_by, remove_if_owned, status_dir, write};

/// The two things it does. Claude Code runs this binary; a human runs it once, to get the
/// block to paste — so those are the only two lines that belong here.
const USAGE: &str = "\
oko-hook — the hook Claude Code runs, so Oko's status column has something to show.

usage:
  oko-hook                    read one hook event on stdin and write one status file
  oko-hook --print-settings   print the registration block for ~/.claude/settings.json
  oko-hook --help, -h         print this

Claude Code invokes the first form itself; you never run it by hand. Merge the second
form's output into ~/.claude/settings.json as a top-level `hooks` key, then restart any
Claude session you want in the table.

It is silent on both streams and exits 0 on every path, including its own failures — for
some events Claude Code feeds a hook's stdout into Claude's context, and shows its stderr
to the user. Set OKO_HOOK_DEBUG=1 to send errors to ~/.oko/hook.log instead.";

fn main() {
    // Nothing this program can fail at is worth showing a human mid-session (§2.3).
    if let Err(e) = run() {
        log_debug(&format!("{e:#}"));
    }
}

fn run() -> Result<()> {
    // Ahead of the stdin read, which is the whole point: matched on nothing but
    // `--print-settings`, this binary answered `--help` by *blocking* in `read_to_string`.
    // A hang is a worse first contact than a wrong answer, because nothing on screen says
    // what happened.
    if matches!(std::env::args().nth(1).as_deref(), Some("--help" | "-h")) {
        println!("{USAGE}");
        return Ok(());
    }

    if std::env::args().nth(1).as_deref() == Some("--print-settings") {
        println!("{}", settings_block()?);
        return Ok(());
    }

    let mut stdin = String::new();
    std::io::stdin().read_to_string(&mut stdin).context("reading the hook event on stdin")?;
    let event: serde_json::Value =
        serde_json::from_str(&stdin).context("parsing the hook event as JSON")?;

    let claude_session_id =
        string(&event, "session_id").context("the hook event carries no session_id")?;
    let hook_event_name =
        string(&event, "hook_event_name").context("the hook event carries no hook_event_name")?;

    // An event we do not register for, or one whose matcher let through something we do not
    // act on. Doing nothing is the correct answer, not an error — and nothing is looked up.
    let Some(action) = action(hook_event_name, &event) else {
        return Ok(());
    };
    // A delete is of this session's own file or of nothing, which is safe from anywhere
    // (§2.21), so the place never changes what it does here. It asks for §2.22's sake.
    let place = this_place();
    let prompt = prompt_file(&action);

    // With no iTerm2 identity — Claude Code in Terminal.app, say — there is no pane of its own
    // to write to, and a file nothing can match is one nothing can sweep (OQ-4). A moved tab is
    // not found by this variable, so its lookup below goes ahead either way.
    let own = match iterm_session_id() {
        None => Ok(()),
        Some(pane) => match effect(&action, place) {
            Effect::Write => {
                let held = background_of(&status_dir()?, &pane);
                write(&entry(pane, claude_session_id, written(&action, held), prompt.clone()))
            }
            Effect::RemoveOwn => remove_if_owned(&pane, claude_session_id),
            Effect::Nothing => Ok(()),
        },
    };
    if place == Place::Elsewhere {
        write_moved_tabs(&action, prompt.as_deref());
    }
    own
}

fn entry(
    iterm_session_id: String,
    claude_session_id: &str,
    (status, tool, background): (Status, Option<String>, u32),
    session_file: Option<String>,
) -> Entry {
    Entry {
        iterm_session_id,
        claude_session_id: claude_session_id.to_string(),
        status,
        at: OffsetDateTime::now_utc(),
        tool,
        background,
        session_file,
    }
}

/// What one hook firing does to the status file.
///
/// `Write` carries the tool in flight and the count of background tasks as well as the
/// status, because [`write`] builds a whole `Entry` and renames it over the file — there is
/// no "leave that field alone", so every event that writes has to decide both (§2.12,
/// §2.20).
enum Action {
    Write(Status, Option<String>, u32),
    /// A `/clear`: `ready`, with the count the file already holds. The one event that keeps
    /// anything, because the work runs on and nothing about the clear says so (§2.23).
    Clear,
    Delete,
}

/// What an action writes to a pane whose file now counts `held` background tasks.
///
/// `Delete` writes only to a moved tab (§2.22), and `ready` rather than nothing: the tab's own
/// `claude` is still there, and its file is the only record of which pane it is in, so a resumed
/// conversation needs it.
fn written(action: &Action, held: u32) -> (Status, Option<String>, u32) {
    match action {
        Action::Write(status, tool, background) => (*status, tool.clone(), *background),
        Action::Clear => (Status::Ready, None, held),
        Action::Delete => (Status::Ready, None, 0),
    }
}

/// One of Claude Code's session files, `<config>/sessions/<pid>.json`, as far as §2.22 reads it.
///
/// **Undocumented, and measured on 2.1.357** (OQ-23). A field that goes missing finds no link,
/// and the hook is then exactly §2.21's. `status` was measured on 2.1.358 (OQ-27).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Peer {
    pid: i32,
    session_id: String,
    /// The background job this process is running.
    job_id: Option<String>,
    /// The background job this tab's own conversation was moved to.
    parked_job_id: Option<String>,
    /// It has a prompt, or a dialog of its own, open in front of a human (§2.24).
    waiting: bool,
}

impl Peer {
    fn from_json(text: &str) -> Option<Peer> {
        let v: serde_json::Value = serde_json::from_str(text).ok()?;
        Some(Peer {
            pid: i32::try_from(v.get("pid")?.as_i64()?).ok()?,
            session_id: string(&v, "sessionId")?.to_owned(),
            job_id: string(&v, "jobId").map(str::to_owned),
            parked_job_id: string(&v, "parkedJobId").map(str::to_owned),
            waiting: string(&v, "status") == Some("waiting"),
        })
    }

    fn read(path: &Path) -> Option<Peer> {
        Peer::from_json(&fs::read_to_string(path).ok()?)
    }
}

/// The background job `me` is running, if it is running one.
///
/// Claude Code may delete a process's session file before its `SessionEnd` hook runs, so an
/// ending session with no file is known by `CLAUDE_JOB_DIR` instead — **unless another process
/// still holds that job**. A nested `claude -p` inherits the variable and loses its file the same
/// way, and would otherwise announce its working parent as `ready`.
fn job_of(me: i32, ending: bool, job_dir: Option<&str>, peers: &[Peer]) -> Option<String> {
    if let Some(peer) = peers.iter().find(|p| p.pid == me) {
        return peer.job_id.clone();
    }
    let job = Path::new(job_dir.filter(|_| ending)?).file_name()?.to_str()?;
    let held = peers.iter().any(|p| p.job_id.as_deref() == Some(job));
    (!held).then(|| job.to_owned())
}

/// The tabs whose own conversation is now `job`.
fn moved_tabs<'a>(me: i32, job: &str, peers: &'a [Peer]) -> Vec<&'a Peer> {
    peers.iter().filter(|p| p.pid != me && p.parked_job_id.as_deref() == Some(job)).collect()
}

/// The process whose session file says there is a prompt open, for a `waiting` that `me`
/// writes (§2.24).
///
/// A moved tab's `claude` announces its job's prompt before the job does, and its own file says
/// `busy`. So where there is a parked job, **that one alone is asked**: the tab's file also says
/// `waiting` for a dialog of its own, and closing that must not clear the job's prompt.
fn open_prompt(me: i32, peers: &[Peer]) -> Option<i32> {
    let own = peers.iter().find(|p| p.pid == me)?;
    let asked = match &own.parked_job_id {
        Some(job) => peers.iter().find(|p| p.job_id.as_ref() == Some(job))?,
        None => own,
    };
    asked.waiting.then_some(asked.pid)
}

/// The session file a `waiting` names, so the dashboard can see the prompt answered: no hook
/// fires when it is.
///
/// `None` for any other status, and for a prompt that no file says is open, which then waits for
/// the next hook. The check is what keeps a kind of prompt never measured from being cleared
/// while it is still open.
fn prompt_file(action: &Action) -> Option<String> {
    let Action::Write(Status::Waiting, ..) = action else {
        return None;
    };
    let (me, sessions) = (claude_pid()?, sessions_dir()?);
    let own = Peer::read(&sessions.join(format!("{me}.json")))?;
    let peers = if own.parked_job_id.is_some() { peers_in(&sessions)? } else { vec![own] };
    let path = sessions.join(format!("{}.json", open_prompt(me, &peers)?));
    std::path::absolute(path).ok()?.to_str().map(str::to_owned)
}

/// Every session file that parses.
fn peers_in(sessions: &Path) -> Option<Vec<Peer>> {
    let dir = fs::read_dir(sessions).ok()?;
    Some(dir.flatten().filter_map(|e| Peer::read(&e.path())).collect())
}

/// Where Claude Code keeps its session files.
fn sessions_dir() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    let config = set("CLAUDE_CONFIG_DIR").or_else(|| Some(set("HOME")?.join(".claude")))?;
    Some(config.join("sessions"))
}

/// Writes this event to every tab whose conversation this session is (§2.22).
///
/// The tab's file is found by its owner, and **keeps that owner**: it is the tab's own `claude`
/// whose exit has to delete it. That `claude` must itself be in a pane, which also drops a
/// session file left behind by a process that has died.
fn write_moved_tabs(action: &Action, prompt: Option<&str>) {
    let (Some(me), Some(sessions), Ok(statuses)) = (claude_pid(), sessions_dir(), status_dir())
    else {
        return;
    };
    let ending = matches!(action, Action::Delete);
    let job_dir = std::env::var("CLAUDE_JOB_DIR").ok();

    // One small read settles it for every session that is not a background one.
    let could_be_a_job = match Peer::read(&sessions.join(format!("{me}.json"))) {
        Some(peer) => peer.job_id.is_some(),
        None => ending && job_dir.is_some(),
    };
    if !could_be_a_job {
        return;
    }
    let Some(peers) = peers_in(&sessions) else {
        return;
    };
    let Some(job) = job_of(me, ending, job_dir.as_deref(), &peers) else {
        return;
    };

    for tab in moved_tabs(me, &job, &peers) {
        if place(Some(tab.pid), session_of, proc_of).0 != Place::Pane {
            continue;
        }
        if let Some(pane) = pane_owned_by(&statuses, &tab.session_id)
        {
            let held = background_of(&statuses, &pane);
            let prompt = prompt.map(str::to_owned);
            if let Err(e) = write(&entry(pane, &tab.session_id, written(action, held), prompt)) {
                log_debug(&format!("the tab of job {job}: {e:#}"));
            }
        }
    }
}

/// Where the Claude Code session that fired this hook is running, relative to the pane its
/// `TERM_SESSION_ID` names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    /// In a pane iTerm2 opened.
    Pane,
    /// Somewhere else that merely inherited the variable.
    Elsewhere,
    /// A lookup did not answer, which is no evidence either way.
    Unknown,
}

/// What is done to the status file, once the event and the place are both known.
#[derive(Debug, PartialEq, Eq)]
enum Effect {
    Write,
    /// Delete the pane's file if this session owns it, and otherwise nothing.
    RemoveOwn,
    Nothing,
}

/// §2.21's outcome table. **The `RemoveOwn` on a write from elsewhere is the repair** for a
/// file an earlier build wrote wrongly: the sweep only takes files whose pane has gone.
fn effect(action: &Action, place: Place) -> Effect {
    match (action, place) {
        (Action::Delete, _) | (Action::Write(..) | Action::Clear, Place::Elsewhere) => {
            Effect::RemoveOwn
        }
        (Action::Write(..) | Action::Clear, Place::Pane) => Effect::Write,
        (Action::Write(..) | Action::Clear, Place::Unknown) => Effect::Nothing,
    }
}

/// **The session is in its pane iff the parent of its session leader is iTerm2** (§2.21).
///
/// `claude` is Claude Code's own pid. iTerm2 starts every pane as a new POSIX session whose
/// leader it parents, and what runs in the pane stays in that session unless it leaves:
/// `tmux`, `screen`, a nested terminal, an editor, a background daemon and a detached tool
/// call each lead somewhere else.
///
/// The two lookups are passed in so the tests can hand this §2.21's table. `proc_of` answers
/// a process's parent pid and name. The second value is the name of the leader's parent,
/// where it was read, for the log.
fn place(
    claude: Option<i32>,
    session_of: impl Fn(i32) -> Option<i32>,
    proc_of: impl Fn(i32) -> Option<(i32, String)>,
) -> (Place, Option<String>) {
    let host = claude
        .filter(|&pid| pid > 1)
        .and_then(session_of)
        .and_then(&proc_of)
        .map(|(parent, _)| parent);
    match host {
        None => (Place::Unknown, None),
        // `launchd`, or nothing above it: the leader is no pane of anybody's.
        Some(pid) if pid <= 1 => (Place::Elsewhere, None),
        Some(pid) => match proc_of(pid) {
            None => (Place::Unknown, None),
            // The server's name carries its version and is cut to 15 bytes, so a prefix.
            Some((_, name)) if name == "iTerm2" || name.starts_with("iTermServer") => {
                (Place::Pane, Some(name))
            }
            Some((_, name)) => (Place::Elsewhere, Some(name)),
        },
    }
}

/// Claude Code's own pid, which it hands every hook.
fn claude_pid() -> Option<i32> {
    std::env::var("CLAUDE_PID").ok()?.parse().ok()
}

/// [`place`] for the process that fired this hook, logging any answer but the ordinary one —
/// which is what answers "why has my row no status".
///
/// `CLAUDE_PID` and not this process's parent: command hooks run in a session of their own,
/// behind an `sh -c`, so the hook can answer nothing about itself. A Claude Code older than
/// 2.1.214 does not set it, and gets no status.
fn this_place() -> Place {
    let (found, host) = place(claude_pid(), session_of, proc_of);
    if found != Place::Pane {
        let verdict = if found == Place::Elsewhere { "elsewhere" } else { "unknown" };
        log_debug(&format!(
            "{verdict}: CLAUDE_PID={} host={}",
            std::env::var("CLAUDE_PID").as_deref().unwrap_or("unset"),
            host.as_deref().unwrap_or("?"),
        ));
    }
    found
}

#[cfg(target_os = "macos")]
fn session_of(pid: i32) -> Option<i32> {
    // SAFETY: getsid takes a pid by value and touches no memory of ours.
    let sid = unsafe { libc::getsid(pid) };
    (sid >= 0).then_some(sid)
}

/// A process's parent pid and name.
///
/// **The short form, on purpose**: a pane's session leader is `login`, owned by root, where
/// `PROC_PIDTBSDINFO` is refused and `PROC_PIDT_SHORTBSDINFO` answers.
#[cfg(target_os = "macos")]
fn proc_of(pid: i32) -> Option<(i32, String)> {
    // SAFETY: the struct is plain integers and a byte array, for which all-zero is valid.
    let mut info: libc::proc_bsdshortinfo = unsafe { std::mem::zeroed() };
    let size = libc::c_int::try_from(std::mem::size_of_val(&info)).ok()?;
    // SAFETY: the buffer is `info`, and `size` is its length.
    let read = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDT_SHORTBSDINFO,
            0,
            std::ptr::from_mut(&mut info).cast(),
            size,
        )
    };
    if read != size {
        return None;
    }
    // A 16-byte field that need not be NUL-terminated, so never read it as a C string.
    let name: Vec<u8> =
        info.pbsi_comm.iter().map(|&c| c as u8).take_while(|&b| b != 0).collect();
    Some((i32::try_from(info.pbsi_ppid).ok()?, String::from_utf8_lossy(&name).into_owned()))
}

// The crate builds off macOS without being able to work there; these keep that true.
#[cfg(not(target_os = "macos"))]
fn session_of(_pid: i32) -> Option<i32> {
    None
}

#[cfg(not(target_os = "macos"))]
fn proc_of(_pid: i32) -> Option<(i32, String)> {
    None
}

/// §2.3's table, which is the referent for this function and the thing to change first.
///
/// The matchers in [`settings_block`] already narrow most of these; the checks here are the
/// second line of defence, and the `Notification` split cannot be done by matcher at all —
/// its two rows write opposite statuses, so only `notification_type` tells them apart.
///
/// **The tool in flight is one rule over that whole table: `PreToolUse` sets it, every other
/// event clears it** (§2.12). Enumerating ten answers would leave the eleventh event to a
/// guess; this way the rule is total by construction and stays total when a row is added.
/// **The background count is the same rule with the event changed: `Stop` and `StopFailure`
/// set it, every other event clears it** (§2.20) — but for [`Action::Clear`], which keeps it.
fn action(hook_event_name: &str, event: &serde_json::Value) -> Option<Action> {
    // Most arms below write no tool and no background work. The ones that set or keep either
    // are spelled out on their own.
    let idle = |status| Some(Action::Write(status, None, 0));

    match hook_event_name {
        // `compact` fires on auto-compaction *mid-turn*: registered bare it would tell a
        // human "this agent is done, go prompt it" while it works. `fork` is excluded as
        // ambiguous rather than wrong — the next real event corrects it either way.
        "SessionStart" => match string(event, "source")? {
            "startup" | "resume" => idle(Status::Ready),
            "clear" => Some(Action::Clear),
            _ => None,
        },

        // The one event that records a tool: it starts one, and nothing has finished it.
        // A `working` carrying a tool ages against `OKO_TOOL_STALE_AFTER` instead, so a
        // quiet fifteen-minute build reports `working` rather than `stale`.
        "PreToolUse" => Some(Action::Write(
            Status::Working,
            string(event, "tool_name").map(str::to_owned),
            0,
        )),

        // A tool finished, or a prompt was submitted, or auto mode denied a call and the
        // agent runs on. Nothing here fires when a *human* answers a prompt, yes or no: the
        // `waiting` names a file that says so instead (§2.24, [`prompt_file`]).
        // `PostToolUse` is what clears the tool, which is the whole of "not in flight".
        "UserPromptSubmit" | "PostToolUse" | "PermissionDenied" => idle(Status::Working),

        // Nine notification types exist and only these six mean anything to a row.
        // `idle_prompt` is the one that must never reach `waiting`: it fires about a minute
        // after every turn, and subscribed bare it would make `ready` unreachable and stop
        // `waiting` meaning *this agent is blocked*.
        "Notification" => match string(event, "notification_type")? {
            "permission_prompt"
            | "agent_needs_input"
            | "elicitation_dialog"
            | "elicitation_url_dialog" => idle(Status::Waiting),
            "elicitation_complete" | "elicitation_response" => idle(Status::Working),
            _ => None,
        },

        // The turn is over, however it ended. `Stop` does not fire on a user interrupt and
        // an API error fires `StopFailure` instead — the interrupt is the hole OQ-4 (c)'s
        // staleness rule exists for, not something an eleventh registration fixes.
        //
        // Over is not idle: the turn may have left work running, and a `ready` carrying a
        // count shows `background` (§2.20). The reference documents the array on `Stop`
        // alone; an API error does not stop the shells a turn started, and an absent array
        // counts as nothing, so reading it on `StopFailure` costs nothing if it never comes.
        "Stop" | "StopFailure" => {
            Some(Action::Write(Status::Ready, None, background_tasks(event)))
        }

        // The other half of a `/clear`. A delete here would lose the count before the
        // `SessionStart` that follows could keep it, and that event replaces the file anyway.
        "SessionEnd" if string(event, "reason") == Some("clear") => None,
        "SessionEnd" => Some(Action::Delete),

        _ => None,
    }
}

/// The UUID after the colon in `TERM_SESSION_ID` — the join key (§2.4).
///
/// `ITERM_SESSION_ID` is read second, the **same two names in the same order** as
/// `src/iterm/watch.rs:resolve_own_session`. A pane exporting only the second would
/// otherwise join on Oko's side while this silently wrote nothing.
fn iterm_session_id() -> Option<String> {
    let raw = std::env::var("TERM_SESSION_ID")
        .or_else(|_| std::env::var("ITERM_SESSION_ID"))
        .ok()
        .filter(|s| !s.is_empty())?;
    // Observed shape: `w0t2p0:F79BC39C-…`. The `wNtMpK` prefix is a position and is
    // deliberately not the key — positions change when tabs are reordered.
    let uuid = raw.split_once(':').map_or(raw.as_str(), |(_, uuid)| uuid);
    (!uuid.is_empty()).then(|| uuid.to_string())
}

/// The `status` words that mean a background task is still running — OQ-18's answer,
/// measured against Claude Code 2.1.303. A finished task leaves the list rather than changing
/// its word, so this is the whole set; a word a later version adds fails *off*, counting as
/// nothing and reading as the `ready` every earlier build showed.
const RUNNING: &[&str] = &["running"];

/// How many entries of the event's `background_tasks` are running.
///
/// Counted by `status` and never by `type`, which OQ-18 found already disagrees with the
/// reference — a `Monitor` is listed as `"shell"`. A missing array, or an entry with no
/// `status`, adds nothing. **`session_crons` is not read**: a cron is a time, not a process.
fn background_tasks(event: &serde_json::Value) -> u32 {
    let Some(tasks) = event.get("background_tasks").and_then(serde_json::Value::as_array)
    else {
        return 0;
    };
    let running = tasks
        .iter()
        .filter(|task| string(task, "status").is_some_and(|word| RUNNING.contains(&word)))
        .count();
    u32::try_from(running).unwrap_or(u32::MAX)
}

fn string<'a>(event: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    event.get(key)?.as_str()
}

/// The block to paste into `~/.claude/settings.json`.
///
/// Oko does not edit that file itself: it is the user's global configuration, outside this
/// repo, and a program that rewrites it is a program that can corrupt it.
fn settings_block() -> Result<String> {
    let exe = std::env::current_exe().context("finding this binary's own path")?;
    let exe = exe.canonicalize().unwrap_or(exe);
    let Some(command) = exe.to_str() else {
        bail!("this binary's path is not valid UTF-8, so it cannot go in a JSON settings file");
    };

    // `timeout` is 5 seconds everywhere except SessionEnd, whose hooks share a 1.5-second
    // budget that a longer per-hook timeout would *raise*. The default is 600 s, which is a
    // long time to hold up every tool call if a home directory ever hangs.
    let hook = serde_json::json!([{ "type": "command", "command": command, "timeout": 5 }]);
    let brief = serde_json::json!([{ "type": "command", "command": command }]);
    let any_tool =
        |name: &str| (name.to_string(), serde_json::json!([{ "matcher": "*", "hooks": hook }]));
    let unmatched = |name: &str| (name.to_string(), serde_json::json!([{ "hooks": hook }]));

    // Each event matches on a different field: tool events on `tool_name`, `Notification`
    // on `notification_type`, `SessionStart` on `source`. `UserPromptSubmit` and `Stop`
    // support no matcher at all. Every matcher below is load-bearing (§2.3).
    let hooks = serde_json::Value::Object(serde_json::Map::from_iter([
        (
            "SessionStart".to_string(),
            serde_json::json!([{ "matcher": "startup|resume|clear", "hooks": hook }]),
        ),
        unmatched("UserPromptSubmit"),
        any_tool("PreToolUse"),
        any_tool("PostToolUse"),
        any_tool("PermissionDenied"),
        (
            "Notification".to_string(),
            serde_json::json!([{
                "matcher": "permission_prompt|agent_needs_input|elicitation_dialog|elicitation_url_dialog|elicitation_complete|elicitation_response",
                "hooks": hook,
            }]),
        ),
        unmatched("Stop"),
        unmatched("StopFailure"),
        ("SessionEnd".to_string(), serde_json::json!([{ "hooks": brief }])),
    ]));

    serde_json::to_string_pretty(&serde_json::json!({ "hooks": hooks }))
        .context("rendering the settings block")
}

/// Errors go here, and only when asked for: every other channel is visible to a human
/// mid-session.
fn log_debug(message: &str) {
    if std::env::var_os("OKO_HOOK_DEBUG").is_none() {
        return;
    }
    let Ok(dir) = status::oko_dir() else {
        return;
    };
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(mut file) =
        std::fs::OpenOptions::new().create(true).append(true).open(dir.join("hook.log"))
    {
        let now = OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_default();
        let _ = writeln!(file, "{now} {message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(name: &str, extra: serde_json::Value) -> serde_json::Value {
        let mut v = serde_json::json!({ "session_id": "c1", "hook_event_name": name });
        for (k, value) in extra.as_object().unwrap() {
            v[k] = value.clone();
        }
        v
    }

    fn action_writes(name: &str, extra: serde_json::Value) -> Option<(Status, Option<String>, u32)> {
        match action(name, &event(name, extra)) {
            Some(Action::Write(status, tool, background)) => Some((status, tool, background)),
            _ => None,
        }
    }

    /// OQ-18's table, verbatim: each `background_tasks` array a turn's `Stop` carried.
    fn oq18(case: char) -> serde_json::Value {
        let tasks = match case {
            'a' | 'e' => serde_json::json!([]),
            'b' => serde_json::json!([{"id":"bzoff0jnj","type":"shell","status":"running","description":"Run sleep in background","command":"sleep 30"}]),
            'c' => serde_json::json!([{"id":"b18qut1lj","type":"shell","status":"running","description":"sleep 20 then echo done","command":"sleep 20; echo done"}]),
            'd' => serde_json::json!([{"id":"a7400e40a873f4913","type":"subagent","status":"running","description":"Sleep then report","agent_type":"general-purpose"}]),
            _ => unreachable!(),
        };
        serde_json::json!({ "background_tasks": tasks, "session_crons": [] })
    }

    #[test]
    fn only_pre_tool_use_records_a_tool() {
        assert_eq!(
            action_writes("PreToolUse", serde_json::json!({ "tool_name": "Bash" })),
            Some((Status::Working, Some("Bash".to_string()), 0))
        );

        // §2.12's rule is total over §2.3's table, so this list is that table minus the one
        // event above and minus `SessionEnd`, which deletes rather than writes.
        let tool = serde_json::json!({ "tool_name": "Bash" });
        let notification =
            |kind: &str| serde_json::json!({ "notification_type": kind.to_string() });
        let others = [
            ("SessionStart", serde_json::json!({ "source": "startup" }), Status::Ready),
            ("UserPromptSubmit", serde_json::json!({}), Status::Working),
            // These two carry a `tool_name` of their own and must still clear: a tool that
            // finished, or a call auto mode refused, is exactly "not in flight".
            ("PostToolUse", tool.clone(), Status::Working),
            ("PermissionDenied", tool, Status::Working),
            ("Notification", notification("permission_prompt"), Status::Waiting),
            ("Notification", notification("elicitation_complete"), Status::Working),
            ("Stop", serde_json::json!({}), Status::Ready),
            ("StopFailure", serde_json::json!({}), Status::Ready),
        ];
        for (name, extra, status) in others {
            assert_eq!(action_writes(name, extra), Some((status, None, 0)), "{name}");
        }
    }

    #[test]
    fn only_stop_records_background_work() {
        for case in ['b', 'c', 'd'] {
            assert_eq!(action_writes("Stop", oq18(case)), Some((Status::Ready, None, 1)), "({case})");
        }
        assert_eq!(action_writes("StopFailure", oq18('b')), Some((Status::Ready, None, 1)));

        // Every other event in the table, handed the same array — which no real one carries,
        // and which is what proves the rule is the event's and not the field's.
        let with = |mut extra: serde_json::Value| {
            extra["background_tasks"] = oq18('b')["background_tasks"].clone();
            extra
        };
        let notification =
            |kind: &str| serde_json::json!({ "notification_type": kind.to_string() });
        let others = [
            ("SessionStart", serde_json::json!({ "source": "startup" })),
            ("UserPromptSubmit", serde_json::json!({})),
            ("PreToolUse", serde_json::json!({ "tool_name": "Bash" })),
            ("PostToolUse", serde_json::json!({ "tool_name": "Bash" })),
            ("PermissionDenied", serde_json::json!({ "tool_name": "Bash" })),
            ("Notification", notification("permission_prompt")),
            ("Notification", notification("elicitation_complete")),
        ];
        for (name, extra) in others {
            assert_eq!(action_writes(name, with(extra)).map(|w| w.2), Some(0), "{name}");
        }
    }

    #[test]
    fn a_stop_with_nothing_running_is_plain_ready() {
        for case in ['a', 'e'] {
            assert_eq!(action_writes("Stop", oq18(case)), Some((Status::Ready, None, 0)), "({case})");
        }
        assert_eq!(action_writes("Stop", serde_json::json!({})), Some((Status::Ready, None, 0)));
        // Two shells running, one finished-or-unworded: only the word OQ-18 saw counts.
        let mixed = serde_json::json!({ "background_tasks": [
            {"id":"x","type":"shell","status":"running"},
            {"id":"y","type":"shell","status":"running"},
            {"id":"z","type":"shell","status":"completed"},
            {"id":"w","type":"shell"},
        ]});
        assert_eq!(action_writes("Stop", mixed), Some((Status::Ready, None, 2)));
    }

    #[test]
    fn a_cron_is_not_background_work() {
        let e = serde_json::json!({
            "background_tasks": [],
            "session_crons": [{"id":"c1","cron":"30 14 18 10 *","prompt":"remind me","recurring":false}],
        });
        assert_eq!(action_writes("Stop", e), Some((Status::Ready, None, 0)));
    }

    /// One host from §2.21's table: Claude is 100, its session leader 90, and `leader_parent`
    /// is the leader's parent, named `host`.
    fn hosted(leader_parent: i32, host: &str) -> Place {
        let host = host.to_string();
        place(
            Some(100),
            |_| Some(90),
            move |pid| match pid {
                90 => Some((leader_parent, "leader".to_string())),
                p if p == leader_parent => Some((1, host.clone())),
                _ => None,
            },
        )
        .0
    }

    #[test]
    fn a_pane_iterm_opened_is_the_pane() {
        assert_eq!(hosted(50, "iTerm2"), Place::Pane);
        // As the kernel hands it over: `iTermServer-3.7.9`, cut.
        assert_eq!(hosted(50, "iTermServer-3.7"), Place::Pane);
    }

    #[test]
    fn every_other_host_is_elsewhere() {
        // The VS Code extension: the leader is `launchd`, whose parent is pid 0.
        assert_eq!(hosted(0, "kernel_task"), Place::Elsewhere);
        // VS Code's terminal, the Bash tool, `script`, `screen`, `tmux` and `--bg`. A native
        // Claude Code build is named for its version.
        for host in ["Code Helper", "2.1.337", "script", "screen", "tmux", "2.1.337"] {
            assert_eq!(hosted(50, host), Place::Elsewhere, "{host}");
        }
    }

    #[test]
    fn a_lookup_that_fails_is_unknown() {
        let leader = |pid| (pid == 90).then(|| (50, "login".to_string()));
        let never = |_| -> Option<(i32, String)> { None };
        // `CLAUDE_PID` unset or unparseable, and a pid that cannot be a Claude's.
        for claude in [None, Some(1), Some(0), Some(-1)] {
            assert_eq!(place(claude, |_| Some(90), leader).0, Place::Unknown, "{claude:?}");
        }
        // Then each lookup in turn: the session, the leader, the leader's parent.
        assert_eq!(place(Some(100), |_| None, leader).0, Place::Unknown);
        assert_eq!(place(Some(100), |_| Some(90), never).0, Place::Unknown);
        assert_eq!(place(Some(100), |_| Some(90), leader).0, Place::Unknown);
    }

    #[test]
    fn the_place_changes_only_a_write() {
        let write = Action::Write(Status::Ready, None, 0);
        assert_eq!(effect(&write, Place::Pane), Effect::Write);
        assert_eq!(effect(&write, Place::Elsewhere), Effect::RemoveOwn);
        assert_eq!(effect(&write, Place::Unknown), Effect::Nothing);
        for place in [Place::Pane, Place::Elsewhere, Place::Unknown] {
            assert_eq!(effect(&Action::Delete, place), Effect::RemoveOwn, "{place:?}");
        }
    }

    fn peer(pid: i32, session: &str, job: Option<&str>, parked: Option<&str>) -> Peer {
        Peer {
            pid,
            session_id: session.to_owned(),
            job_id: job.map(str::to_owned),
            parked_job_id: parked.map(str::to_owned),
            waiting: false,
        }
    }

    #[test]
    fn only_an_open_prompt_names_its_file() {
        let open = |peer: Peer| Peer { waiting: true, ..peer };
        // An ordinary tab, or the background process itself: its own file, if that says so.
        assert_eq!(open_prompt(10, &[open(peer(10, "s", None, None))]), Some(10));
        assert_eq!(open_prompt(10, &[peer(10, "s", None, None)]), None);
        assert_eq!(open_prompt(20, &[open(peer(20, "b", Some("j"), None))]), Some(20));

        // A moved tab: its job's file, and never its own.
        let tab = || peer(10, "s", None, Some("j"));
        let job = || peer(20, "b", Some("j"), None);
        assert_eq!(open_prompt(10, &[tab(), open(job())]), Some(20));
        assert_eq!(open_prompt(10, &[open(tab()), job()]), None);
        assert_eq!(open_prompt(10, &[open(tab())]), None);
        let other = open(peer(30, "o", Some("k"), None));
        assert_eq!(open_prompt(10, &[tab(), job(), other]), None);

        assert_eq!(open_prompt(10, &[open(peer(11, "s", None, None))]), None);
    }

    #[test]
    fn a_moved_tab_is_found_by_its_job() {
        // `/clear` gave the background process a new session id; its job is what stays.
        let peers = [
            peer(10, "after-clear", Some("job"), Some("job")),
            peer(20, "tab", None, Some("job")),
            peer(30, "other-tab", None, Some("other")),
            peer(40, "second-tab", None, Some("job")),
        ];
        let job = job_of(10, false, None, &peers).unwrap();
        let pids: Vec<i32> = moved_tabs(10, &job, &peers).iter().map(|p| p.pid).collect();
        assert_eq!(pids, [20, 40]);
    }

    #[test]
    fn no_job_moves_no_tab() {
        let peers = [peer(10, "nested", None, None), peer(20, "tab", None, Some("job"))];
        // A nested `claude -p` inherits the job's directory; while its file stands, that says no.
        assert_eq!(job_of(10, true, Some("/jobs/job"), &peers), None);
        assert_eq!(job_of(99, false, Some("/jobs/job"), &peers), None);
        assert!(moved_tabs(10, "unparked", &peers).is_empty());
    }

    #[test]
    fn an_ending_session_is_known_by_its_job_dir() {
        let tab = peer(20, "tab", None, Some("job"));
        let parent = peer(30, "parent", Some("job"), None);
        let ended = [tab.clone()];
        assert_eq!(job_of(10, true, Some("/jobs/job"), &ended).as_deref(), Some("job"));
        assert_eq!(job_of(10, true, None, &ended), None);
        // A nested `claude -p` ending: the job is still its parent's.
        assert_eq!(job_of(10, true, Some("/jobs/job"), &[tab, parent]), None);
    }

    #[test]
    fn a_session_file_parses_or_is_no_peer() {
        assert_eq!(
            Peer::from_json(r#"{"pid":10,"sessionId":"s","jobId":"j","status":"busy"}"#),
            Some(peer(10, "s", Some("j"), None))
        );
        assert_eq!(
            Peer::from_json(r#"{"pid":20,"sessionId":"t","parkedJobId":"j"}"#),
            Some(peer(20, "t", None, Some("j")))
        );
        assert_eq!(
            Peer::from_json(r#"{"pid":10,"sessionId":"s","status":"waiting"}"#),
            Some(Peer { waiting: true, ..peer(10, "s", None, None) })
        );
        for text in [r#"{"sessionId":"s"}"#, r#"{"pid":10}"#, r#"{"pid":"10","sessionId":"s"}"#, "{"]
        {
            assert_eq!(Peer::from_json(text), None, "{text}");
        }
    }

    #[test]
    fn an_ended_conversation_leaves_its_tab_ready() {
        assert_eq!(written(&Action::Delete, 0), (Status::Ready, None, 0));
        let tool = Action::Write(Status::Working, Some("Bash".to_owned()), 0);
        assert_eq!(written(&tool, 0), (Status::Working, Some("Bash".to_owned()), 0));
        assert_eq!(written(&Action::Write(Status::Ready, None, 2), 0), (Status::Ready, None, 2));
    }

    #[test]
    fn a_clear_keeps_the_running_count() {
        let e = event("SessionStart", serde_json::json!({ "source": "clear" }));
        let clear = action("SessionStart", &e).unwrap();
        assert!(matches!(clear, Action::Clear));
        assert_eq!(written(&clear, 2), (Status::Ready, None, 2));
        assert_eq!(written(&clear, 0), (Status::Ready, None, 0));
        // Nothing else reads what the file held.
        assert_eq!(written(&Action::Write(Status::Ready, None, 1), 2), (Status::Ready, None, 1));
        assert_eq!(written(&Action::Delete, 2), (Status::Ready, None, 0));

        assert_eq!(effect(&clear, Place::Pane), Effect::Write);
        assert_eq!(effect(&clear, Place::Elsewhere), Effect::RemoveOwn);
        assert_eq!(effect(&clear, Place::Unknown), Effect::Nothing);
    }

    #[test]
    fn the_end_of_a_clear_does_nothing() {
        let end = |extra| action("SessionEnd", &event("SessionEnd", extra));
        assert!(end(serde_json::json!({ "reason": "clear" })).is_none());
        assert!(matches!(end(serde_json::json!({ "reason": "other" })), Some(Action::Delete)));
        assert!(matches!(end(serde_json::json!({})), Some(Action::Delete)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_lookups_read_a_live_process() {
        let own = i32::try_from(std::process::id()).unwrap();
        let parent = i32::try_from(std::os::unix::process::parent_id()).unwrap();
        let (found, name) = proc_of(own).unwrap();
        assert_eq!(found, parent);
        assert!(name.starts_with("oko_hook"), "{name}");
        // Root's, as a pane's `login` is.
        assert!(proc_of(1).is_some());
        assert!(session_of(own).is_some());
    }

    #[test]
    fn a_pre_tool_use_without_a_name_falls_back_to_the_ordinary_clock() {
        assert_eq!(action_writes("PreToolUse", serde_json::json!({})), Some((Status::Working, None, 0)));
    }

    #[test]
    fn idle_prompt_still_writes_nothing() {
        // The matcher that stops `ready` becoming unreachable, checked here too because
        // this function is the only filter that can split the two `Notification` rows.
        let e = event("Notification", serde_json::json!({ "notification_type": "idle_prompt" }));
        assert!(action("Notification", &e).is_none());
        let e = event("SessionStart", serde_json::json!({ "source": "compact" }));
        assert!(action("SessionStart", &e).is_none());
    }
}
