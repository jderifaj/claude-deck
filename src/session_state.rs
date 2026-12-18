//! What each session is doing, for the pane header's "needs you" dot and
//! context meter.
//!
//! Sessions started by Claude Deck get hooks that run
//! `claude-deck --hook <event>`; each writes the session's activity to
//! ~/.claude-deck/state/<session>.activity.json. The status line
//! (`usage::run_statusline`) writes how full the context is to
//! <session>.context.json. Separate files, so the two never overwrite each
//! other. Files are named `<app pid>-<session>`, from the
//! `CLAUDE_DECK_APP` and `CLAUDE_DECK_SESSION` the pane sets, so a dev build
//! running beside the installed app (both count sessions from 1) never
//! mixes up their states.
//!
//! When ~/.claude-deck/debug exists, the raw input of every hook and status
//! line call is also saved there (the last one per event), to check the
//! field names Claude Code sends.

use std::{collections::HashMap, fs, io::Read, path::PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{catalog::deck_dir, usage::now};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    /// A turn is running.
    Working,
    /// Claude is waiting on you: a permission prompt or a question.
    NeedsYou,
    /// The turn finished. Shown until you look at the pane.
    Done,
    /// Nothing to show: a new session, or you stopped the turn yourself.
    Idle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ActivityState {
    pub activity: Activity,
    /// Unix seconds of the last change.
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ContextState {
    /// Percent of the context used, counted against the auto-compact limit
    /// (100 means Claude is about to compact).
    pub used_percentage: f32,
    pub window_size: Option<u64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SessionState {
    pub activity: Option<ActivityState>,
    pub context: Option<ContextState>,
}

/// Hook events Claude Deck listens to, with the tool matcher for each.
const HOOK_EVENTS: &[(&str, Option<&str>)] = &[
    ("SessionStart", None),
    ("UserPromptSubmit", None),
    ("PreToolUse", Some("AskUserQuestion")),
    ("PermissionRequest", None),
    ("Elicitation", None),
    ("Notification", None),
    ("PostToolUse", None),
    ("PostToolUseFailure", None),
    ("Stop", None),
    ("StopFailure", None),
    ("Interrupt", None),
    ("SessionEnd", None),
];

fn state_dir() -> PathBuf {
    deck_dir().join("state")
}

fn debug_dir() -> PathBuf {
    deck_dir().join("debug")
}

/// This hook's or status line's session: (app pid, session id).
fn session_key() -> Option<(u32, usize)> {
    let app = std::env::var("CLAUDE_DECK_APP").ok()?.parse().ok()?;
    let session = std::env::var("CLAUDE_DECK_SESSION").ok()?.parse().ok()?;
    Some((app, session))
}

fn activity_path((app, session): (u32, usize)) -> PathBuf {
    state_dir().join(format!("{app}-{session}.activity.json"))
}

fn context_path((app, session): (u32, usize)) -> PathBuf {
    state_dir().join(format!("{app}-{session}.context.json"))
}

/// Parse `<app pid>-<session>.<kind>.json`.
fn parse_name(name: &str) -> Option<(u32, usize, &str)> {
    let (key, kind) = name.strip_suffix(".json")?.split_once('.')?;
    let (app, session) = key.split_once('-')?;
    Some((app.parse().ok()?, session.parse().ok()?, kind))
}

/// Write through a temp file and rename, so a reader never sees half a file.
fn write_atomic(path: &PathBuf, bytes: &[u8]) {
    let Some(dir) = path.parent() else { return };
    let tmp = dir.join(format!(".{}.tmp", path.file_name().unwrap_or_default().to_string_lossy()));
    if fs::create_dir_all(dir).is_ok() && fs::write(&tmp, bytes).is_ok() {
        let _ = fs::rename(tmp, path);
    }
}

/// Save a raw hook or status line input when ~/.claude-deck/debug exists.
pub fn debug_dump(name: &str, input: &str) {
    let dir = debug_dir();
    if dir.is_dir() {
        let session = session_key().map_or("none".to_string(), |(app, s)| format!("{app}-{s}"));
        let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        // Only the field names and shapes are needed: never save prompt text.
        let Ok(mut json) = serde_json::from_str::<Value>(input) else { return };
        if let Some(obj) = json.as_object_mut() {
            obj.remove("prompt");
        }
        let _ = fs::write(dir.join(format!("{session}-{name}.json")), serde_json::to_vec_pretty(&json).unwrap_or_default());
    }
}

/// The `hooks` setting for a session: every event in `HOOK_EVENTS` runs
/// `<this binary> --hook <event>`.
pub fn hooks_setting() -> Option<Value> {
    let exe = std::env::current_exe().ok()?;
    let mut hooks = serde_json::Map::new();
    for (event, matcher) in HOOK_EVENTS {
        let command = format!("\"{}\" --hook {event}", exe.display());
        let mut group = json!({ "hooks": [{ "type": "command", "command": command, "timeout": 5 }] });
        if let Some(m) = matcher {
            group["matcher"] = json!(m);
        }
        hooks.insert(event.to_string(), json!([group]));
    }
    Some(Value::Object(hooks))
}

/// What a hook event changes. `None` leaves the state as it is.
fn next_activity(current: Option<Activity>, event: &str, input: &Value) -> Option<Activity> {
    match event {
        // After a compaction, which can happen mid-turn, nothing changes.
        "SessionStart" => (input.get("source").and_then(Value::as_str) != Some("compact")).then_some(Activity::Idle),
        "Interrupt" => Some(Activity::Idle),
        "UserPromptSubmit" => Some(Activity::Working),
        "PreToolUse" | "PermissionRequest" | "Elicitation" => Some(Activity::NeedsYou),
        "Notification" => {
            let kind = input.get("notification_type").and_then(Value::as_str).unwrap_or_default();
            let waits = ["permission", "elicitation", "question"].iter().any(|k| kind.contains(k));
            waits.then_some(Activity::NeedsYou)
        }
        // Only clears "needs you" (the prompt was answered). A background
        // agent's tool calls after the turn ended mustn't mark it working.
        "PostToolUse" | "PostToolUseFailure" => (current == Some(Activity::NeedsYou)).then_some(Activity::Working),
        "Stop" | "StopFailure" => Some(Activity::Done),
        _ => None,
    }
}

/// Hook entry point. Always exits 0 and prints nothing: a hook's exit code 2
/// or output could block Claude or change what it does.
pub fn run_hook(event: Option<&str>) -> i32 {
    let mut input = String::new();
    let _ = std::io::stdin().read_to_string(&mut input);
    let Some(event) = event else { return 0 };
    debug_dump(event, &input);
    let Some(session) = session_key() else { return 0 };
    let path = activity_path(session);
    if event == "SessionEnd" {
        let _ = fs::remove_file(&path);
        let _ = fs::remove_file(context_path(session));
        return 0;
    }
    let json: Value = serde_json::from_str(&input).unwrap_or(Value::Null);
    let current = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<ActivityState>(&s).ok())
        .map(|s| s.activity);
    if let Some(activity) = next_activity(current, event, &json) {
        if Some(activity) != current {
            let state = ActivityState { activity, at: now() };
            write_atomic(&path, &serde_json::to_vec(&state).unwrap_or_default());
        }
    }
    0
}

/// How full the context is, from the status line's input.
fn parse_context(input: &Value) -> Option<ContextState> {
    let window = input.get("context_window")?;
    let used = window.get("used_percentage")?.as_f64()? as f32;
    Some(ContextState { used_percentage: used, window_size: window.get("context_window_size").and_then(Value::as_u64) })
}

/// Called from the status line: record how full the context is.
pub fn record_context(input: &Value) {
    let Some(session) = session_key() else { return };
    if let Some(context) = parse_context(input) {
        write_atomic(&context_path(session), &serde_json::to_vec(&context).unwrap_or_default());
    }
}

/// This app's sessions' states, by Claude Deck session id.
pub fn load_all() -> HashMap<usize, SessionState> {
    let mut out: HashMap<usize, SessionState> = HashMap::new();
    let Ok(entries) = fs::read_dir(state_dir()) else { return out };
    let me = std::process::id();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some((app, id, kind)) = parse_name(&name) else { continue };
        if app != me {
            continue;
        }
        let Ok(text) = fs::read_to_string(entry.path()) else { continue };
        let state = out.entry(id).or_default();
        match kind {
            "activity" => state.activity = serde_json::from_str(&text).ok(),
            "context" => state.context = serde_json::from_str(&text).ok(),
            _ => {}
        }
    }
    out
}

/// Forget a session's state, when its pane closes or (re)starts.
pub fn clear(session: usize) {
    let key = (std::process::id(), session);
    let _ = fs::remove_file(activity_path(key));
    let _ = fs::remove_file(context_path(key));
}

/// At launch: remove the files of app processes that have quit.
pub fn clear_stale() {
    let Ok(entries) = fs::read_dir(state_dir()) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let alive = parse_name(&name).is_some_and(|(app, _, _)| process_alive(app));
        if !alive {
            let _ = fs::remove_file(entry.path());
        }
    }
}

fn process_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else { return false };
    // Signal 0 checks without sending anything; EPERM means it exists but
    // belongs to someone else.
    unsafe { libc::kill(pid, 0) == 0 || *libc::__error() == libc::EPERM }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Activity::*;

    fn step(current: Option<Activity>, event: &str) -> Option<Activity> {
        next_activity(current, event, &Value::Null)
    }

    #[test]
    fn a_turn_goes_working_then_done() {
        assert_eq!(step(Some(Idle), "UserPromptSubmit"), Some(Working));
        assert_eq!(step(Some(Working), "Stop"), Some(Done));
        assert_eq!(step(Some(Working), "StopFailure"), Some(Done));
        assert_eq!(step(Some(Working), "Interrupt"), Some(Idle));
    }

    #[test]
    fn prompts_need_you_until_answered() {
        assert_eq!(step(Some(Working), "PermissionRequest"), Some(NeedsYou));
        assert_eq!(step(Some(Working), "PreToolUse"), Some(NeedsYou));
        assert_eq!(step(Some(NeedsYou), "PostToolUse"), Some(Working));
        assert_eq!(step(Some(NeedsYou), "PostToolUseFailure"), Some(Working));
    }

    #[test]
    fn tool_calls_after_the_turn_leave_it_done() {
        assert_eq!(step(Some(Done), "PostToolUse"), None);
        assert_eq!(step(Some(Working), "PostToolUse"), None);
        assert_eq!(step(None, "PostToolUse"), None);
    }

    #[test]
    fn only_waiting_notifications_need_you() {
        let n = |kind: &str| next_activity(Some(Done), "Notification", &json!({ "notification_type": kind }));
        assert_eq!(n("permission_prompt"), Some(NeedsYou));
        assert_eq!(n("elicitation_dialog"), Some(NeedsYou));
        assert_eq!(n("idle_prompt"), None);
        assert_eq!(n("auth_success"), None);
        assert_eq!(next_activity(Some(Done), "Notification", &Value::Null), None);
    }

    #[test]
    fn compaction_leaves_the_turn_running() {
        let start = |source: &str| next_activity(Some(Working), "SessionStart", &json!({ "source": source }));
        assert_eq!(start("compact"), None);
        assert_eq!(start("startup"), Some(Idle));
        assert_eq!(start("clear"), Some(Idle));
    }

    #[test]
    fn reads_state_file_names() {
        assert_eq!(parse_name("412-3.activity.json"), Some((412, 3, "activity")));
        assert_eq!(parse_name("412-3.context.json"), Some((412, 3, "context")));
        assert_eq!(parse_name(".412-3.activity.json.tmp"), None);
        assert_eq!(parse_name("3.activity.json"), None);
    }

    #[test]
    fn this_process_is_alive() {
        assert!(process_alive(std::process::id()));
    }

    #[test]
    fn parses_context_from_status_line() {
        let v = json!({ "context_window": { "used_percentage": 64.5, "context_window_size": 1_000_000 } });
        assert_eq!(parse_context(&v), Some(ContextState { used_percentage: 64.5, window_size: Some(1_000_000) }));
        assert_eq!(parse_context(&json!({ "context_window": {} })), None);
        assert_eq!(parse_context(&json!({})), None);
    }

    #[test]
    fn every_hook_runs_this_binary() {
        let hooks = hooks_setting().unwrap();
        for (event, matcher) in HOOK_EVENTS {
            let group = &hooks[event][0];
            let command = group["hooks"][0]["command"].as_str().unwrap();
            assert!(command.ends_with(&format!(" --hook {event}")), "{command}");
            assert_eq!(group.get("matcher").and_then(Value::as_str), *matcher);
        }
    }
}
