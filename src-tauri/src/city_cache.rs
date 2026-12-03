//! KG Cities map cache, as reported by open Foundry windows.
//!
//! KG Cities keeps city maps in the game page's own storage, one per server address, so KLC cannot
//! read it from outside. It asks an open Foundry window instead, through the functions KG Cities
//! offers there (`game.modules.get("kg-cities").api.mapCache`). KLC runs the script and reads the
//! answer; the page gets no access to KLC.
//!
//! Incognito windows are left out: their storage is separate and gone when they close.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

const SIZE_WAIT: Duration = Duration::from_secs(4);
/// KG Cities itself gives up on a clear after 30 seconds, and says why.
const CLEAR_WAIT: Duration = Duration::from_secs(35);
const ASK_EVERY: Duration = Duration::from_millis(40);

/// Labels of the incognito windows.
static INCOGNITO: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static NEXT_RUN: AtomicU32 = AtomicU32::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Size {
    bytes: u64,
    pieces: u64,
}

/// Remember whether a Foundry window that is being opened is incognito.
pub fn opened(label: &str, incognito: bool) {
    if let Ok(mut set) = INCOGNITO.lock() {
        let set = set.get_or_insert_with(HashSet::new);
        if incognito {
            set.insert(label.to_string());
        } else {
            set.remove(label);
        }
    }
}

/// The Foundry windows whose storage lasts, with their server's address.
fn windows(app: &AppHandle) -> Vec<(String, WebviewWindow)> {
    let incognito = INCOGNITO.lock().ok().and_then(|s| s.clone()).unwrap_or_default();
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| label.starts_with("foundry") && !incognito.contains(label))
        .filter_map(|(_, w)| Some((w.url().ok()?.origin().ascii_serialization(), w)))
        .collect()
}

/// Run a script in the page and read its result, as JSON.
fn eval(window: &WebviewWindow, js: String, wait: Duration) -> Option<Value> {
    let (send, receive) = mpsc::channel();
    window.eval_with_callback(js, move |result| drop(send.send(result))).ok()?;
    serde_json::from_str(&receive.recv_timeout(wait).ok()?).ok()
}

/// Call a KG Cities map cache function in the page and wait for its answer. `None` when the page
/// does not have it (still loading, no game joined, or no KG Cities with this function).
fn call(window: &WebviewWindow, function: &str, wait: Duration) -> Option<Result<Size, String>> {
    let until = Instant::now() + wait;
    let run = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
    let started = eval(window, start_script(function, run), wait)?;
    if started != Value::Bool(true) {
        return None;
    }
    while Instant::now() < until {
        std::thread::sleep(ASK_EVERY);
        let answer = eval(window, answer_script(run), until.saturating_duration_since(Instant::now()))?;
        if !answer.is_null() {
            return Some(read_answer(answer));
        }
    }
    Some(Err("KG Cities did not answer".into()))
}

/// Starts the call. A script's result cannot be waited for from here, so the answer is left on the
/// page for `answer_script` to collect.
fn start_script(function: &str, run: u32) -> String {
    format!(
        r#"(() => {{
            const cache = typeof game === "undefined" ? null : game?.modules?.get?.("kg-cities")?.api?.mapCache;
            if (typeof cache?.{function} !== "function") return false;
            const runs = (globalThis.__klcRuns ??= {{}});
            (async () => cache.{function}())().then(
                (v) => {{ runs[{run}] = {{ bytes: Number(v?.bytes), pieces: Number(v?.pieces) }}; }},
                (e) => {{ runs[{run}] = {{ error: String(e?.message ?? e) }}; }}
            );
            return true;
        }})()"#
    )
}

fn answer_script(run: u32) -> String {
    format!(
        r#"(() => {{
            const answer = globalThis.__klcRuns?.[{run}];
            if (!answer) return null;
            delete globalThis.__klcRuns[{run}];
            return answer;
        }})()"#
    )
}

fn read_answer(answer: Value) -> Result<Size, String> {
    if let Some(error) = answer.get("error").and_then(Value::as_str) {
        return Err(error.chars().take(200).collect());
    }
    serde_json::from_value(answer).map_err(|_| "KG Cities gave an answer KLC could not read".into())
}

/// What KG Cities keeps on this PC, per server that is open now. Each window counts what was there
/// when it loaded plus its own, so with two on one server the larger count is the closer one.
pub fn sizes(app: &AppHandle) -> HashMap<String, Size> {
    let mut found: HashMap<String, Size> = HashMap::new();
    for (origin, window) in windows(app) {
        if let Some(Ok(size)) = call(&window, "size", SIZE_WAIT) {
            let known = found.entry(origin).or_insert(size);
            if size.bytes > known.bytes {
                *known = size;
            }
        }
    }
    found
}

/// Delete what KG Cities keeps for one server, which has to be open. Every window on that server is
/// told, so that none goes on counting what is gone.
pub fn clear(app: &AppHandle, origin: &str) -> Result<Size, String> {
    let mut left = None;
    for (_, window) in windows(app).into_iter().filter(|(o, _)| o == origin) {
        if let Some(result) = call(&window, "clear", CLEAR_WAIT) {
            left = Some(result?);
        }
    }
    left.ok_or_else(|| "Join the server first".into())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_answers() {
        let read = |s: &str| read_answer(serde_json::from_str(s).unwrap());
        assert_eq!(read(r#"{"bytes":31000000,"pieces":12}"#), Ok(Size { bytes: 31000000, pieces: 12 }));
        assert_eq!(read(r#"{"error":"disk is busy"}"#), Err("disk is busy".to_string()));
        // NaN arrives as null; negative and fractional sizes are no sizes either.
        assert!(read(r#"{"bytes":null,"pieces":1}"#).is_err());
        assert!(read(r#"{"bytes":-5,"pieces":1}"#).is_err());
        assert!(read(r#""text""#).is_err());
    }
}
