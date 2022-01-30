use crate::data::{Field, Record};

#[derive(Debug)]
pub enum Request {
    SelectRole {
        role: String,
        password: String,
    },
    SelectDatabase {
        role: String,
        database: String,
    },
    Query {
        role: String,
        database: String,
        query_string: String,
    },
}

#[derive(Debug)]
pub enum Response {
    SelectedRole(String),
    SelectedDatabase(String),
    QuerySuccess {
        fields: Vec<Field>,
        records: Vec<Record>,
    },
    Failure {
        message: String,
    },
}
