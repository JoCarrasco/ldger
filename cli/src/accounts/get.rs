use super::account_db_operations;
use rusqlite::Connection;
use rusqlite::{Error, ErrorCode};

pub fn run(conn: &Connection, name: &str) -> Result<(), Box<dyn std::error::Error>> {
   match account_db_operations::get_account(conn, name) {
        Ok(account) => println!("Account found: {} (ID: {})", account.name, account.id),
        Err(e) => match e {
            // 1. Handle Not Found
            Error::QueryReturnedNoRows => {
                println!("Error: No account found with the name '{}'.", name);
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