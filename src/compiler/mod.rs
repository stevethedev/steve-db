mod compiler;
mod lexer;
mod parser;

pub use compiler::compile;
use lexer::{lex, Error as LexerError, Identifier, Literal, Reserved, Token};
use parser::parse;
