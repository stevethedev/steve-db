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
            println!("Message: {}", message);
            repl_tx.send(String::from("Message received"));
        }
        println!("Closing database thread");
    });

    if let Err(err) = repl_thread.join() {
        eprintln!("Error: {:?}", err);
    }
    if let Err(err) = db_thread.join() {
        eprintln!("Error: {:?}", err);
    }
}
