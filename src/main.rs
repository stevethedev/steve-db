use crate::storage::{start_workers, MemoryManager};
use std::sync::mpsc::channel;

mod compiler;
mod data;
mod engine;
mod executor;
mod index;
mod repl;
mod serdes;
mod storage;
mod worker;

fn main() {
    let (db_tx, db_rx) = channel::<String>();
    let (repl_tx, repl_rx) = channel::<String>();

    let repl_thread = std::thread::spawn(move || {
        println!("Started REPL thread");
        repl::start(db_tx, repl_rx);
        println!("Closed REPL thread");
    });

    let db_thread = std::thread::spawn(move || {
        let (join_storage, storage_req) = start_workers(MemoryManager::default());
        // let mut storage_mgr = MemoryManager::default();
        println!("Started database thread");
        while let Some(message) = db_rx.iter().next() {
            crate::engine::run_query(storage_req.clone(), message);
            if let Err(err) = repl_tx.send(String::from("Message received")) {
                eprintln!("Error: {:?}", err);
            }
        }
        println!("Closing database thread");
        join_storage().expect("STORAGE thread panicked");
    });

    db_thread.join().expect("DB Thread panicked");
    repl_thread.join().expect("REPL Thread panicked");
}
