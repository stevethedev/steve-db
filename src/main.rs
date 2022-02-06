#![deny(clippy::all)]
#![warn(clippy::cargo, clippy::nursery, clippy::pedantic)]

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
        join_storage().expect("STORAGE thread panicked");
    });

    db_thread.join().expect("DB Thread panicked");
    repl_thread.join().expect("REPL Thread panicked");
}
