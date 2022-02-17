use crate::data::{Field, Record};

#[cfg_attr(test, derive(Debug))]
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

impl std::fmt::Display for Response {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SelectedRole(role) => write!(f, "Selected role: {}", role),
            Self::SelectedDatabase(database) => write!(f, "Selected database: {}", database),
            Self::QuerySuccess { records, .. } => {
                write!(f, "Query success ({} records)", records.len())
            }
            Self::Failure { message } => write!(f, "{}", message),
        }
    }
}
