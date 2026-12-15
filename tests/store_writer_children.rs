//! The lock of a writer while the process starts others: a process
//! that is started on another thread has every file of this one
//! between its fork and its exec, the lock file too, and the system
//! keeps the lock of a file for as long as any process has it open.
//! A lock that is dropped is given back at once all the same, so the
//! next writer of this process is never told that another one writes.
//! It is of Unix, where a process is started so.
#![cfg(unix)]

use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use aildb::store::writer::lock;

#[test]
fn a_lock_that_is_dropped_is_free_while_processes_are_started() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("i.aildb");
    let done = Arc::new(AtomicBool::new(false));
    let starters: Vec<_> = (0..4)
        .map(|_| {
            let done = done.clone();
            std::thread::spawn(move || {
                while !done.load(Ordering::Relaxed) {
                    let _ = Command::new("true")
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .status();
                }
            })
        })
        .collect();
    let mut failed = None;
    for turn in 0..200000 {
        if let Err(e) = lock(&path) {
            failed = Some((turn, e.to_string()));
            break;
        }
    }
    done.store(true, Ordering::Relaxed);
    for s in starters {
        s.join().unwrap();
    }
    assert_eq!(failed, None);
}
