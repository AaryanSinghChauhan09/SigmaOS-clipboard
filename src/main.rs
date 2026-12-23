// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! sigmaos-clipboard — SigmaOS clipboard manager.
//!
//! Real clipboard access via arboard (Wayland data-control / X11),
//! plus a persistent, capped history store under the XDG data dir.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const VERSION: &str = "sigmaos-clipboard 0.2.0";
const HISTORY_CAP: usize = 1000;
const WATCH_POLL: Duration = Duration::from_millis(500);

const USAGE: &str = "\
sigmaos-clipboard — SigmaOS clipboard manager

USAGE:
    sigmaos-clipboard get                      Print clipboard text to stdout
    sigmaos-clipboard set <text>               Copy text to the clipboard
    sigmaos-clipboard set -                   Copy stdin to the clipboard
    sigmaos-clipboard history [N]               List history (default 20, newest first)
    sigmaos-clipboard clear                     Clear the history store
    sigmaos-clipboard watch                     Record clipboard changes to history
    sigmaos-clipboard --help | --version

HISTORY FILE:
    $XDG_DATA_HOME/sigmaos/clipboard/history.json  (default ~/.local/share/...)
";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct History {
    entries: Vec<String>,
}

impl History {
    fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    fn load(path: &PathBuf) -> Self {
        match fs::read_to_string(path) {
            Ok(body) => serde_json::from_str(&body).unwrap_or_else(|_| Self::new()),
            Err(_) => Self::new(),
        }
    }

    fn save(&self, path: &PathBuf) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, serde_json::to_string(self).unwrap_or_default())?;
        fs::rename(&tmp, path)
    }

    /// Append `text` unless it duplicates the most recent entry.
    /// Returns true when the history changed.
    fn record(&mut self, text: &str) -> bool {
        if self.entries.last().map(String::as_str) == Some(text) {
            return false;
        }
        self.entries.push(text.to_string());
        if self.entries.len() > HISTORY_CAP {
            let excess = self.entries.len() - HISTORY_CAP;
            self.entries.drain(..excess);
        }
        true
    }

    fn newest_first(&self, n: usize) -> Vec<&str> {
        self.entries
            .iter()
            .rev()
            .take(n)
            .map(String::as_str)
            .collect()
    }
}

fn history_path() -> PathBuf {
    let base = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("sigmaos").join("clipboard").join("history.json")
}

fn clipboard() -> Result<arboard::Clipboard, String> {
    arboard::Clipboard::new().map_err(|e| format!("cannot open system clipboard: {e}"))
}

fn cmd_get() -> Result<(), String> {
    let mut cb = clipboard()?;
    let text = cb
        .get_text()
        .map_err(|e| format!("clipboard read failed: {e}"))?;
    println!("{text}");
    Ok(())
}

fn cmd_set(text: &str) -> Result<(), String> {
    let mut cb = clipboard()?;
    cb.set_text(text.to_string())
        .map_err(|e| format!("clipboard write failed: {e}"))?;
    Ok(())
}

fn cmd_history(n: usize) -> Result<(), String> {
    let h = History::load(&history_path());
    for (i, entry) in h.newest_first(n).iter().enumerate() {
        println!("{:>4}  {}", i + 1, entry.replace('\n', "\\n"));
    }
    if h.entries.is_empty() {
        eprintln!("history is empty (run `sigmaos-clipboard watch` to record)");
    }
    Ok(())
}

fn cmd_clear() -> Result<(), String> {
    let path = history_path();
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("cannot remove {}: {e}", path.display()))?;
    }
    println!("history cleared");
    Ok(())
}

fn cmd_watch() -> Result<(), String> {
    let path = history_path();
    let mut h = History::load(&path);
    let mut cb = clipboard()?;
    let mut last = cb.get_text().unwrap_or_default();
    eprintln!("sigmaos-clipboard watch: recording to {}", path.display());
    loop {
        thread::sleep(WATCH_POLL);
        match cb.get_text() {
            Ok(text) if !text.is_empty() && text != last => {
                last = text.clone();
                if h.record(&text) {
                    if let Err(e) = h.save(&path) {
                        eprintln!("history save failed: {e}");
                    }
                }
            }
            Ok(_) => {}
            Err(e) => eprintln!("clipboard poll failed: {e}"),
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("get") => cmd_get(),
        Some("set") => {
            let rest: Vec<String> = args.collect();
            let text = if rest.first().map(String::as_str) == Some("-") {
                let mut buf = String::new();
                io::stdin()
                    .read_to_string(&mut buf)
                    .map_err(|e| format!("stdin read failed: {e}"))?;
                buf
            } else {
                rest.join(" ")
            };
            if text.is_empty() {
                return Err("set requires text or '-' for stdin".into());
            }
            cmd_set(&text)
        }
        Some("history") => {
            let n = args
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);
            cmd_history(n)
        }
        Some("clear") => cmd_clear(),
        Some("watch") => cmd_watch(),
        Some("--help") | Some("-h") | Some("help") => {
            print!("{USAGE}");
            Ok(())
        }
        Some("--version") | Some("-V") => {
            println!("{VERSION}");
            Ok(())
        }
        Some(other) => Err(format!("unknown command '{other}'\n\n{USAGE}")),
        None => {
            print!("{USAGE}");
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("sigmaos-clipboard: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_records_newest_last_and_dedupes() {
        let mut h = History::new();
        assert!(h.record("one"));
        assert!(!h.record("one"));
        assert!(h.record("two"));
        assert_eq!(h.entries, vec!["one", "two"]);
    }

    #[test]
    fn history_newest_first_orders_and_limits() {
        let mut h = History::new();
        for i in 0..5 {
            h.record(&i.to_string());
        }
        let top = h.newest_first(3);
        assert_eq!(top, vec!["4", "3", "2"]);
    }

    #[test]
    fn history_caps_at_limit() {
        let mut h = History::new();
        for i in 0..(HISTORY_CAP + 10) {
            h.record(&i.to_string());
        }
        assert_eq!(h.entries.len(), HISTORY_CAP);
        assert_eq!(h.entries.first().map(String::as_str), Some("10"));
    }

    #[test]
    fn history_save_load_roundtrip() {
        let dir = env::temp_dir().join(format!("sigmaos-clip-test-{}", std::process::id()));
        let path = dir.join("history.json");
        let mut h = History::new();
        h.record("alpha");
        h.record("beta");
        h.save(&path).unwrap();
        let loaded = History::load(&path);
        assert_eq!(loaded.entries, vec!["alpha", "beta"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn history_load_missing_or_corrupt_is_empty() {
        let path = env::temp_dir().join("sigmaos-clip-missing-history.json");
        assert!(History::load(&path).entries.is_empty());
        fs::write(&path, "{not json").unwrap();
        assert!(History::load(&path).entries.is_empty());
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn newest_first_zero_is_empty() {
        let mut h = History::new();
        h.record("x");
        assert!(h.newest_first(0).is_empty());
    }

    #[test]
    fn usage_lists_all_commands() {
        for cmd in ["get", "set", "history", "clear", "watch"] {
            assert!(USAGE.contains(cmd), "USAGE missing {cmd}");
        }
    }
}
