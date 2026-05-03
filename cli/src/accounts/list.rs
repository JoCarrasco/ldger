use rusqlite::Connection;
use rusqlite::{Error, ErrorCode};
use super::account_db_operations;

pub fn run(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    let result = account_db_operations::list_accounts(conn, None);

    match result {
        Ok(accounts) => {
            if accounts.is_empty() {
                println!("No accounts found.");
            } else {
                println!("Accounts:");
                for account in accounts {
                    println!("- {} (ID: {})", account.name, account.id);
                }
            }
        }
        Err(e) => {
            eprintln!("Error listing accounts: {}", e);
        }
    }

    Ok(())
}
