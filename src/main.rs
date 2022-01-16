use std::sync::mpsc::channel;

mod compiler;
mod data;
mod engine;
mod repl;
mod serdes;

fn main() {
    let (db_tx, db_rx) = channel::<String>();
    let (repl_tx, repl_rx) = channel::<String>();

    let repl_thread = std::thread::spawn(move || {
        println!("Started REPL thread");
        repl::start(db_tx, repl_rx);
        println!("Closed REPL thread");
    });
    let db_thread = std::thread::spawn(move || {
        println!("Started database thread");
        while let Some(message) = db_rx.iter().next() {
            crate::engine::run_query(message);
            if let Err(err) = repl_tx.send(String::from("Message received")) {
                eprintln!("Error: {:?}", err);
            }
        }
        println!("Closing database thread");
    });

    db_thread.join().expect("DB Thread panicked");
    repl_thread.join().expect("REPL Thread panicked");
}
