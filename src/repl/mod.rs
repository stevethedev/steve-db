use crate::data::{DataType, Field, Record, ReplRequest, ReplResponse};
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender};

pub fn start(tx: Sender<ReplRequest>, rx: Receiver<ReplResponse>) {
    let mut outer_role = None;

    let mut database = String::from("default");

    loop {
        if outer_role.is_none() {
            outer_role = match authenticate(&tx, &rx, None) {
                Some(role) => {
                    println!();
                    println!("Connected as: {}", role);
                    println!();
                    Some(role)
                }
                None => {
                    println!();
                    println!("Authentication failed");
                    println!();
                    continue;
                }
            };
        }

        let role = outer_role.as_ref().unwrap();

        let user_input = match read(&format!("{}@{}> ", role, database)) {
            Err(err) => {
                eprintln!("Unexpected error: {}", err);
                break;
            }
            Ok(user_input) => user_input,
        };

        let trimmed = user_input.trim();

        if trimmed.is_empty() {
            continue;
        }

        if let Some('.') = trimmed.chars().next() {
            let commands = trimmed.split_whitespace().collect::<Vec<_>>();
            match commands[0] {
                ".h" | ".help" => {
                    println!(".h[elp]           - This help output.");
                    println!(".q[uit]           - Exit the REPL.");
                    println!(".r[ole] [<role>]  - Change which role to connect as.");
                    println!(".u[se] <database> - Change over to use the designated <database>.");
                }
                ".q" | ".quit" => {
                    break;
                }
                ".r" | ".role" => {
                    outer_role = authenticate(&tx, &rx, commands.get(1).map(|s| s.to_string()));
                    continue;
                }
                ".u" | ".use" => {
                    let db_name = match commands.get(1) {
                        Some(dbname) => dbname.to_string(),
                        None => {
                            eprintln!("Correct usage: .u[se] <database>");
                            continue;
                        }
                    };
                    let request = ReplRequest::SelectDatabase {
                        role: role.clone(),
                        database: db_name.clone(),
                    };

                    if let Err(err) = tx.send(request) {
                        eprintln!("Error: {}", err);
                        continue;
                    }

                    match rx.recv() {
                        Err(err) => {
                            eprintln!("Error: {}", err);
                        }
                        Ok(ReplResponse::SelectedDatabase(db)) => {
                            database = db;
                        }
                        _ => {
                            println!("Could not connect to database: {}", db_name);
                        }
                    };
                    continue;
                }
                msg => {
                    println!("Invalid command: {}", msg);
                    continue;
                }
            }
        }

        if let Err(err) = tx.send(ReplRequest::Query {
            role: role.clone(),
            database: database.clone(),
            query_string: user_input,
        }) {
            eprintln!("Error: {:?}", err);
        }
        if let Err(err) = rx.recv().map(|val| match val {
            ReplResponse::QuerySuccess { fields, records } => print_records(fields, records),
            val => println!("{:?}", val),
        }) {
            eprintln!("Error: {:?}", err);
        }
    }
}

fn print_records(fields: Vec<Field>, records: Vec<Record>) {
    if fields.is_empty() || records.is_empty() {
        println!();
        println!("No records");
        println!();
        return;
    }

    let mut widths = vec![0; fields.len()];
    let mut values = vec![];

    for (i, field) in fields.iter().enumerate() {
        widths[i] = field.name().len();
    }

    for record in records.iter() {
        let mut row = vec![];
        for (i, field) in record.iter().enumerate() {
            widths[i] = widths[i].max(field.to_string().len());
            row.push(field.to_string());
        }
        values.push(row);
    }

    println!();
    for (index, field) in fields.iter().enumerate() {
        print!("| {:^width$} ", field.name(), width = widths[index]);
    }
    println!("|");

    for (index, _) in fields.iter().enumerate() {
        print!("|-{:-<width$}-", "-", width = widths[index]);
    }
    println!("|");

    for row in values.iter() {
        for (index, value) in row.iter().enumerate() {
            match fields[index].data_type() {
                DataType::Integer => print!("| {:>width$} ", value, width = widths[index]),
                DataType::Null => print!("| {:^width$} ", value, width = widths[index]),
                _ => print!("| {:<width$} ", value, width = widths[index]),
            }
        }
        println!("|");
    }
    println!();
}

fn read(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    std::io::stdout().flush()?;

    let mut result = String::new();
    std::io::stdin().read_line(&mut result)?;

    while result.ends_with('\r') || result.ends_with('\n') {
        result.pop();
    }

    Ok(result)
}

fn authenticate(
    tx: &Sender<ReplRequest>,
    rx: &Receiver<ReplResponse>,
    role: Option<String>,
) -> Option<String> {
    let role = match role {
        Some(role) => role,
        None => read("role: ").ok()?,
    };
    let password = rpassword::prompt_password_stdout("password: ").ok()?;

    tx.send(ReplRequest::SelectRole { role, password }).ok()?;

    match rx.recv().ok()? {
        ReplResponse::SelectedRole(role) => Some(role),
        _ => None,
    }
}
