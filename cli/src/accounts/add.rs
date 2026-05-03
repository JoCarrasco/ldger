use super::account_db_operations;
use rusqlite::Connection;
use rusqlite::{Error, ErrorCode};

pub fn run(conn: &Connection, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    match account_db_operations::add_account(conn, name) {
        Ok(1) => println!("Account '{}' added successfully.", name),
        Ok(_) => eprintln!("Unexpected result when adding account '{}'.", name),
        Err(e) => match e {
            // 1. Handle Duplicate Keys
            Error::SqliteFailure(err, Some(ref msg))
                if err.code == ErrorCode::ConstraintViolation =>
            {
                println!("Error: That name is already taken! Details: {}", msg);
            }

            // 2. Handle Missing Table (no such table: ...)
            Error::SqliteFailure(err, Some(ref msg)) if msg.contains("no such table") => {
                eprintln!("Error: The database table does not exist. Did you run the migrations?");
                return Err(e.into()); // Propagate the error up
            }

            // 3. Handle other SQLite specific errors
            Error::SqliteFailure(err, _) => {
                println!("General SQLite error: {:?}", err);
            }

            // 4. Everything else
            _ => println!("An unexpected error occurred: {}", e),
        },
    }
    Ok(())
}
