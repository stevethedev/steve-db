mod generator;
mod lexer;
mod parser;

pub use crate::data::Instruction;
use generator::generate;
use lexer::{lex, Literal, Reserved, Token};
use parser::parse;
pub use parser::{Command, Creatable};

pub fn compile(role: &str, source: &str) -> Result<Vec<Instruction>, String> {
    let tokens = lex(source).map_err(|err| format!("Lexer Error: {}", err))?;
    let commands = parse(tokens).map_err(|err| format!("Parser Error: {}", err))?;
    let instructions =
        generate(role, commands).map_err(|err| format!("Generator Error: {}", err))?;

    Ok(instructions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{DataType, Field};

    #[test]
    fn test_alter_table_rename() {
        assert_eq!(
            compile("test", "alter table foo rename to bar;"),
            Ok(vec![Instruction::RenameTable {
                database: None,
                table: String::from("foo"),
                name: String::from("bar")
            }])
        );
    }

    #[test]
    fn test_alter_table_rename_compound() {
        assert_eq!(
            compile("test", "alter table super.foo rename to bar;"),
            Ok(vec![Instruction::RenameTable {
                database: Some("super".to_string()),
                table: String::from("foo"),
                name: String::from("bar")
            }])
        );
    }

    #[test]
    fn test_alter_table_rename_column() {
        assert_eq!(
            compile("test", "alter table foo rename column bar to baz;"),
            Ok(vec![Instruction::RenameTableField {
                database: None,
                table: String::from("foo"),
                field: String::from("bar"),
                to: String::from("baz")
            }])
        );
    }

    #[test]
    fn test_alter_table_add_column() {
        assert_eq!(
            compile("test", "alter table foo add column bar integer;"),
            Ok(vec![Instruction::AddTableField {
                database: None,
                table: String::from("foo"),
                field: Field::create(String::from("bar"), DataType::Integer)
            }])
        );
    }

    #[test]
    fn test_alter_table_add_primary_key() {
        assert_eq!(
            compile("test", "alter table foo add primary key (bar);"),
            Ok(vec![Instruction::SetTableKey {
                database: None,
                table: String::from("foo"),
                pkey: vec![String::from("bar")]
            }])
        );
    }

    #[test]
    fn test_alter_table_drop_column() {
        assert_eq!(
            compile("test", "alter table foo drop column bar;"),
            Ok(vec![
                Instruction::Read {
                    database: None,
                    table: String::from("foo")
                },
                Instruction::StageMetadata {
                    database: None,
                    table: String::from("foo")
                },
                Instruction::DropColumn {
                    database: None,
                    table: String::from("foo"),
                    column: String::from("bar")
                },
                Instruction::StageIndex {
                    database: None,
                    table: String::from("foo")
                },
                Instruction::Write {
                    database: None,
                    table: String::from("foo")
                },
                Instruction::AcceptStagedMetadata {
                    database: None,
                    table: String::from("foo")
                },
                Instruction::AcceptStagedIndex {
                    database: None,
                    table: String::from("foo")
                },
            ])
        );
    }

    #[test]
    fn test_alter_table_drop_primary_key() {
        assert_eq!(
            compile("test", "alter table foo drop primary key;"),
            Ok(vec![Instruction::SetTableKey {
                database: None,
                table: String::from("foo"),
                pkey: vec![]
            }])
        );
    }
}
