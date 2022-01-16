use crate::compiler;

pub fn run_query(query: String) {
    compiler::compile(query);
}
