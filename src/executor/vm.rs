use crate::compiler::{Command, Creatable};
use crate::data::{DataType, Field, Instruction};
use crate::executor::iterators::{
    RecordIterator, SimpleRecordIterator, UnionRecordIterator, UniversalRecordIterator,
};
use crate::executor::processor::Processor;
use crate::serdes::Serializable;
use crate::storage::StorageManager;

pub fn run<S>(storage_mgr: &mut S, instructions: Vec<Instruction>)
where
    S: StorageManager,
{
    let mut proc = Processor::new();

    for instr in instructions {
        match instr {
            Instruction::ShowDatabases => {
                println!("{:?}", storage_mgr.list_database_names().unwrap());
            }
            Instruction::CreateDatabase(db) => {
                storage_mgr.write_database_md(db.name(), db.serialize());
            }
            Instruction::CreateTable(table) => {
                storage_mgr
                    .write_table_md(table.name(), table.serialize())
                    .unwrap();
            }
            Instruction::ShowTables => {
                println!("{:?}", storage_mgr.list_table_names().unwrap());
            }
            _ => unimplemented!(),
        }
    }
}
