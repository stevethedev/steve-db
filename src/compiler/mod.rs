mod generator;
mod lexer;
mod parser;

pub use crate::data::Instruction;
use generator::generate;
use lexer::{lex, Identifier, Literal, Reserved, Token};
use parser::parse;
pub use parser::{Command, Creatable};

pub fn compile(source: String) -> Result<Vec<Instruction>, String> {
    let tokens = lex(source).map_err(|err| format!("Lexing error: {:?}", err))?;
    let commands = parse(tokens).map_err(|err| format!("Parsing error: {:?}", err))?;
    let instructions = generate(commands).map_err(|err| format!("Generating error: {:?}", err))?;

    Ok(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, Field};

    #[test]
    fn test_alter_table_rename() {
        assert_eq!(
            compile(String::from("alter table foo rename to bar;")),
            Ok(vec![Instruction::RenameTable(
                String::from("foo"),
                String::from("bar")
            )])
        );
    }

    #[test]
    fn test_alter_table_rename_column() {
        assert_eq!(
            compile(String::from("alter table foo rename column bar to baz;")),
            Ok(vec![Instruction::RenameTableField {
                table: String::from("foo"),
                field: String::from("bar"),
                to: String::from("baz")
            }])
        );
    }

    #[test]
    fn test_alter_table_add_column() {
        assert_eq!(
            compile(String::from("alter table foo add column bar integer;")),
            Ok(vec![Instruction::AddTableField {
                table: String::from("foo"),
                field: Field::create(String::from("bar"), DataType::Integer)
            }])
        )
    }

    #[test]
    fn test_alter_table_add_primary_key() {
        assert_eq!(
            compile(String::from("alter table foo add primary key (bar);")),
            Ok(vec![Instruction::SetTableKey(
                String::from("foo"),
                vec![String::from("bar")]
            )])
        );
    }

    #[test]
    fn test_alter_table_drop_column() {
        assert_eq!(
            compile(String::from("alter table foo drop column bar;")),
            Ok(vec![
                Instruction::Read {
                    table: String::from("foo")
                },
                Instruction::DropColumn {
                    table: String::from("foo"),
                    column: String::from("bar")
                },
                Instruction::Write {
                    table: String::from("foo")
                }
            ])
        )
    }

    #[test]
    fn test_alter_table_drop_primary_key() {
        assert_eq!(
            compile(String::from("alter table foo drop primary key;")),
            Ok(vec![Instruction::SetTableKey(String::from("foo"), vec![])])
        )
    }
}
