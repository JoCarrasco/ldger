use rusqlite::Connection;
use crate::accounts::account_db_operations;

pub fn run(conn: &Connection, name: &str) -> Result<(), Box<dyn std::error::Error>> {
    match account_db_operations::delete_account(conn, name) {
        Ok(_) => println!("Account '{}' deleted successfully.", name),
        Err(e) => match e {
            // 1. Handle Not Found
            rusqlite::Error::QueryReturnedNoRows => {
                println!("Error: No account found with the name '{}'.", name);
            }
            
            // 2. Handle Missing Table (no such table: ...)
            rusqlite::Error::SqliteFailure(err, Some(ref msg)) if msg.contains("no such table") => {
                eprintln!("Error: The database table does not exist. Did you run the migrations?");
                return Err(e.into()); // Propagate the error up
            }

            // 3. Handle other SQLite specific errors
            rusqlite::Error::SqliteFailure(err, _) => {
                println!("General SQLite error: {:?}", err);
            }

            // 4. Everything else
            _ => println!("An unexpected error occurred: {}", e),
        },
    }
    Ok(())
}