use rusqlite::Connection;
use crate::accounts::account_db_operations;

pub fn run(conn: &Connection, old_name: &str, new_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    match account_db_operations::modify_account(conn, old_name, new_name) {
        Ok(()) => {
            println!("Account '{}' modified successfully. to '{}'", old_name, new_name);
        }
        Err(e) => {
            eprintln!("Error modifying account '{}': {}", old_name, e);
        }
    }
    Ok(())
}