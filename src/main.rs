#![deny(clippy::all)]
#![warn(clippy::cargo, clippy::nursery, clippy::pedantic)]
#![cfg_attr(
    not(test),
    deny(
        clippy::clone_on_ref_ptr,
        clippy::create_dir,
        clippy::else_if_without_else,
        clippy::expect_used,
        clippy::unneeded_field_pattern,
        clippy::unwrap_in_result,
        clippy::unwrap_used
    )
)]

use crate::data::{ReplRequest, ReplResponse};
use crate::storage::{start_workers, PersistentStorageManager};
use std::sync::mpsc::channel;

mod compiler;
mod crypto;
mod data;
mod engine;
mod executor;
mod index;
mod repl;
mod serdes;
mod storage;
mod worker;

fn main() {
    let (db_tx, db_rx) = channel::<ReplRequest>();
    let (repl_tx, repl_rx) = channel::<ReplResponse>();

    let repl_thread = std::thread::spawn(move || {
        repl::start(&db_tx, &repl_rx);
    });

    let db_thread = std::thread::spawn(move || {
        let (join_storage, storage) = start_workers(PersistentStorageManager::default());
        while let Some(message) = db_rx.iter().next() {
            let response = crate::engine::process_request(&storage, message);
            if let Err(err) = repl_tx.send(response) {
                eprintln!("Error: {:?}", err);
            }
        }
        join_storage().ok();
    });

    db_thread.join().ok();
    repl_thread.join().ok();
}
