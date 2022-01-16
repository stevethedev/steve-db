use crate::compiler::{Command, Creatable};
use crate::data::Instruction;
use crate::serdes::Serializable;
use crate::storage::StorageManager;

pub fn run<S>(storage_mgr: &mut S, instructions: Vec<Instruction>)
where
    S: StorageManager,
{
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

//
// use crate::data::{
//     IdentExpression, IteratorOperation, OperExpression, Operation, TableOperation, TupleOperation,
// };
// use crate::serdes::Serializable;
// use std::ops::Deref;
//
// type Accumulator = Box<dyn std::iter::Iterator<Item = Vec<u8>>>;
//
// pub struct VirtualMachine {
//     ops: Vec<Operation>,
//     stack: Vec<Accumulator>,
//     acc: Accumulator,
// }
//
// impl VirtualMachine {
//     pub fn run(&mut self) {
//         self.ops.iter().for_each(|op| unimplemented!());
//     }
//
//     // fn finish(self) {
//     //     let acc = self.acc;
//     //     self.filters.iter().fold(acc, |acc, xf| acc.filter(x));
//     // }
// }
//
// /// Tuple Operations
// impl VirtualMachine {
//     fn set_acc(&mut self, acc: Accumulator) {
//         self.acc = acc;
//     }
// }
//
// fn tuple_op(acc: Accumulator, op: TupleOperation) -> Accumulator {
//     match op {
//         TupleOperation::Compare(compare) => tuple_op_compare(acc, compare),
//         TupleOperation::Boolean(_) => unimplemented!(),
//         TupleOperation::Set(_, _) => unimplemented!(),
//         TupleOperation::Project(_) => unimplemented!(),
//     }
// }
//
// fn tuple_op_compare(acc: Accumulator, compare: OperExpression) -> Accumulator {
//     match compare {
//         OperExpression::Equal(left, right) => tuple_op_compare_equal(acc, left, right),
//         OperExpression::LessThan(_, _) => unimplemented!(),
//         OperExpression::GreaterThan(_, _) => unimplemented!(),
//     }
// }
//
// fn tuple_op_compare_equal(
//     acc: Accumulator,
//     left: IdentExpression,
//     right: IdentExpression,
// ) -> Accumulator {
//     let left = match left {
//         IdentExpression::Column(col_name) => unimplemented!(),
//         IdentExpression::Integer(_) | IdentExpression::String(_) => left,
//     };
//
//     let right = match right {
//         IdentExpression::Column(col_name) => unimplemented!(),
//         IdentExpression::Integer(_) | IdentExpression::String(_) => right,
//     };
//
//     Box::new(acc.filter(|x| false).into_iter())
// }
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//     use crate::data::DataType;
//     use crate::data::IdentExpression::{Column, Integer};
//     use crate::data::OperExpression::Equal;
//     use crate::engine::field::Metadata;
//
//     #[test]
//     fn tuple_operation_equal() {
//         let fields = vec![Metadata::create(String::from("foo"), DataType::Integer)];
//         let tuples = vec![
//             vec![0x01].serialize(),
//             vec![0x10].serialize(),
//             vec![0x50].serialize(),
//             vec![0x30].serialize(),
//         ];
//
//         let acc = tuple_op(
//             Box::new(tuples.into_iter()),
//             TupleOperation::Compare(Equal(Column(String::from("foo")), Integer(0x50))),
//         );
//
//         assert_eq!(acc.collect::<Vec<Vec<_>>>(), vec![vec![0x50].serialize()]);
//     }
// }
