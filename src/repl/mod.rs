use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender};

pub fn start(tx: Sender<String>, rx: Receiver<String>) {
    loop {
        let user_input = match read_line() {
            Err(err) => {
                eprintln!("Unexpected error: {}", err);
                break;
            }
            Ok(user_input) => user_input,
        };

        let trimmed = user_input.trim();

        if trimmed.len() == 0 {
            continue;
        }

        if let Some('.') = trimmed.chars().next() {
            match trimmed {
                ".quit" => {
                    break;
                }
                msg => {
                    println!("Invalid command: {}", msg);
                    continue;
                }
            }
        }

        if let Err(err) = tx.send(user_input) {
            eprintln!("Error: {:?}", err);
        }
        if let Err(err) = rx.recv().map(|val| println!("{}", val)) {
            eprintln!("Error: {:?}", err);
        }
    }
}

fn read_line() -> io::Result<String> {
    print!("db > ");
    std::io::stdout().flush()?;

    let mut result = String::new();
    std::io::stdin().read_line(&mut result)?;

    Ok(result)
}
