use crate::data::{Field, Record, ReplRequest};
use crate::executor;
use crate::storage::{StorageRequest, StorageResponse, StorageWorkerSender};
use crate::{compiler, ReplResponse};

pub fn process_request(storage: &StorageWorkerSender, request: ReplRequest) -> ReplResponse {
    match request {
        ReplRequest::SelectRole { role, password } => {
            match storage
                .send(StorageRequest::CheckRolePassword {
                    role: role.clone(),
                    password,
                })
                .recv()
            {
                Ok(Ok(StorageResponse::Success)) => ReplResponse::SelectedRole(role),
                _ => ReplResponse::Failure {
                    message: String::from("Authentication failed"),
                },
            }
        }
        ReplRequest::SelectDatabase { role, database } => {
            let database_id = match storage
                .send(StorageRequest::GetDatabaseId {
                    database: database.clone(),
                })
                .recv()
            {
                Ok(Ok(StorageResponse::DatabaseId { id })) => id,
                _ => {
                    return ReplResponse::Failure {
                        message: String::from("Could not open database"),
                    }
                }
            };
            match storage
                .send(StorageRequest::CheckDatabaseAccess { role, database_id })
                .recv()
            {
                Ok(Ok(StorageResponse::Success)) => ReplResponse::SelectedDatabase(database),
                _ => ReplResponse::Failure {
                    message: String::from("Could not open database."),
                },
            }
        }
        ReplRequest::Query {
            role,
            database,
            query_string,
        } => match run_query(storage, &role, &database, &query_string) {
            Err(message) => ReplResponse::Failure { message },
            Ok((fields, records)) => ReplResponse::QuerySuccess { fields, records },
        },
    }
}

fn run_query(
    storage: &StorageWorkerSender,
    role: &str,
    database: &str,
    query_string: &str,
) -> Result<(Vec<Field>, Vec<Record>), String> {
    let instructions = match compiler::compile(role, query_string) {
        Ok(instr) => instr,
        Err(err) => {
            return Err(err);
        }
    };

    match executor::run(storage, role, database, instructions) {
        Ok(Some((fields, values))) => Ok((fields, values)),
        Ok(None) => Ok((vec![], vec![])),
        Err(err) => Err(format!("{}", err)),
    }
}
