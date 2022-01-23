use crate::compiler;
use crate::executor;
use crate::storage::StorageWorkerSender;

pub fn run_query(storage: StorageWorkerSender, query: String) {
    let instructions = match compiler::compile(query) {
        Ok(instr) => instr,
        Err(err) => {
            eprintln!("{}", err);
            return;
        }
    };

    match executor::run(storage, instructions) {
        Ok(Some((fields, values))) => {
            println!("{:?}", fields);
            values.iter().for_each(|v| println!("{:?}", v));
        }
        Ok(None) => {
            println!("No results");
        }
        Err(err) => {
            eprintln!("Error: {:?}", err);
        }
    };
}
