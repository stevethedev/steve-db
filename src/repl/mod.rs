use crate::data::{DataType, Field, Record, ReplRequest, ReplResponse};
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender};

pub fn start(tx: &Sender<ReplRequest>, rx: &Receiver<ReplResponse>) {
    let mut repl = Repl::new();
    repl.start();
    while repl.is_running() {
        repl.pass(tx, rx);
    }
}

struct Repl {
    running: bool,
    role: Option<String>,
    database: String,
    output: Option<std::fs::File>,
}

impl Repl {
    fn new() -> Self {
        Self {
            running: false,
            role: None,
            database: String::from("default"),
            output: None,
        }
    }

    fn start(&mut self) {
        self.running = true;
    }

    const fn is_running(&self) -> bool {
        self.running
    }

    fn get_role(
        &mut self,
        tx: &Sender<ReplRequest>,
        rx: &Receiver<ReplResponse>,
    ) -> Option<String> {
        match self.role.as_ref() {
            None => {
                self.role = if let Some(role) = self.authenticate(tx, rx, None) {
                    self.write_line("");
                    self.write_line(&format!("Connected as: {}", role));
                    self.write_line("");
                    Some(role)
                } else {
                    self.write_err("");
                    self.write_err("Authentication failed");
                    self.write_err("");
                    return None;
                };
                self.role.clone()
            }

            Some(role) => Some(role.clone()),
        }
    }

    fn pass(&mut self, tx: &Sender<ReplRequest>, rx: &Receiver<ReplResponse>) {
        if let Some(role) = self.get_role(tx, rx) {
            self.request_input(&role, tx, rx);
        }
    }

    fn request_input(&mut self, role: &str, tx: &Sender<ReplRequest>, rx: &Receiver<ReplResponse>) {
        let user_input = match self.read(&format!("{}@{}> ", role, &self.database)) {
            Err(err) => {
                self.write_err(&format!("Unexpected error: {}", err));
                self.running = false;
                return;
            }
            Ok(user_input) => user_input,
        };

        let trimmed = user_input.trim();

        if trimmed.is_empty() {
            return;
        }

        if trimmed.starts_with('.') {
            let commands = trimmed.split_whitespace().collect::<Vec<_>>();
            match *commands.get(0).expect("Guaranteed to have a value") {
                ".h" | ".help" => {
                    self.write_line(".h[elp]                   - This help output.");
                    self.write_line(".q[uit]                   - Exit the REPL.");
                    self.write_line(".r[ole] [<role>]          - Change which role to connect as.");
                    self.write_line(
                        ".s[pool] [file=spoolfile] - Write REPL interactions to a file.",
                    );
                    self.write_line(".s[pool] off              - Stop writing to a spool file.");
                    self.write_line(
                        ".u[se] <database>         - Change over to use the designated <database>.",
                    );
                }
                ".q" | ".quit" => {
                    self.running = false;
                    return;
                }
                ".s" | ".spool" => {
                    if commands.get(1) == Some(&"off") && self.output.is_some() {
                        self.output = None;
                        self.write_line("Spool stopped");
                        return;
                    }
                    let filename = commands.get(1).unwrap_or(&"spoolfile");
                    let file = std::fs::OpenOptions::new()
                        .append(true)
                        .create(true)
                        .open(std::path::Path::new(filename));
                    match file {
                        Ok(file) => {
                            self.output = Some(file);
                            self.write_line("Spool started");
                        }
                        Err(err) => {
                            self.write_err(&err.to_string());
                        }
                    }
                    return;
                }
                ".r" | ".role" => {
                    self.role = self.authenticate(tx, rx, commands.get(1).map(|&s| s.to_string()));
                    return;
                }
                ".u" | ".use" => {
                    let db_name = if let Some(&dbname) = commands.get(1) {
                        dbname.to_string()
                    } else {
                        self.write_err("Correct usage: .u[se] <database>");
                        return;
                    };
                    let request = ReplRequest::SelectDatabase {
                        role: role.to_string(),
                        database: db_name.clone(),
                    };

                    if let Err(err) = tx.send(request) {
                        self.write_err(&format!("Error: {}", err));
                        return;
                    }

                    match rx.recv() {
                        Err(err) => {
                            self.write_err(&format!("Error: {}", err));
                        }
                        Ok(ReplResponse::SelectedDatabase(db)) => {
                            self.database = db;
                        }
                        _ => {
                            self.write_line(&format!("Could not connect to database: {}", db_name));
                        }
                    };
                    return;
                }
                msg => {
                    self.write_line(&format!("Invalid command: {}", msg));
                    return;
                }
            }
        }

        if let Err(err) = tx.send(ReplRequest::Query {
            role: role.to_string(),
            database: self.database.clone(),
            query_string: user_input,
        }) {
            self.write_err(&err.to_string());
        }
        if let Err(err) = rx.recv().map(|val| match val {
            ReplResponse::QuerySuccess { fields, records } => self.print_records(&fields, &records),
            val => self.write_line(&format!("{}", val)),
        }) {
            self.write_err(&err.to_string());
        }
    }

    fn write(&mut self, text: &str) {
        print!("{}", text);
        self.write_spool(text, false);
    }

    fn write_line(&mut self, text: &str) {
        println!("{}", text);
        self.write_spool(text, true);
    }

    fn write_spool(&mut self, text: &str, newline: bool) {
        if let Some(x) = self.output.as_mut() {
            x.write(text.as_bytes()).ok();

            if newline {
                #[cfg(windows)]
                x.write(b"\r\n").ok();
                #[cfg(not(windows))]
                x.write(b"\n").ok();
            }
        }
    }

    fn write_err(&mut self, text: &str) {
        eprintln!("{}", text);
        self.write_spool(text, true);
    }

    fn print_records(&mut self, fields: &[Field], records: &[Record]) {
        if fields.is_empty() || records.is_empty() {
            self.write_line("");
            self.write_line("No records");
            self.write_line("");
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

        self.write_line("");
        for (index, field) in fields.iter().enumerate() {
            self.write(&format!(
                "| {:^width$} ",
                field.name(),
                width = widths[index]
            ));
        }
        self.write_line("|");

        for (index, _) in fields.iter().enumerate() {
            self.write(&format!("|-{:-<width$}-", "-", width = widths[index]));
        }
        self.write_line("|");

        for row in &values {
            for (index, value) in row.iter().enumerate() {
                self.write(&match fields[index].data_type() {
                    DataType::Integer => format!("| {:>width$} ", value, width = widths[index]),
                    DataType::Null => format!("| {:^width$} ", value, width = widths[index]),
                    DataType::Char(_) => format!("| {:<width$} ", value, width = widths[index]),
                });
            }
            self.write_line("|");
        }
        self.write_line("");
    }

    fn read(&mut self, prompt: &str) -> io::Result<String> {
        self.write(prompt);
        std::io::stdout().flush()?;

        let mut result = String::new();
        std::io::stdin().read_line(&mut result)?;

        while result.ends_with('\r') || result.ends_with('\n') {
            result.pop();
        }

        self.write_spool(&result, true);
        Ok(result)
    }

    fn authenticate(
        &mut self,
        tx: &Sender<ReplRequest>,
        rx: &Receiver<ReplResponse>,
        role: Option<String>,
    ) -> Option<String> {
        let role = match role {
            Some(role) => role,
            None => self.read("role: ").ok()?,
        };
        let password = rpassword::prompt_password_stdout("password: ").ok()?;

        tx.send(ReplRequest::SelectRole { role, password }).ok()?;

        match rx.recv().ok()? {
            ReplResponse::SelectedRole(role) => Some(role),
            _ => None,
        }
    }
}
