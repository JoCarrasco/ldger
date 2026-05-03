use rusqlite::{params, Connection, Result};
use uuid::Uuid;

#[derive(Debug)]
pub struct Account {
    pub id: Uuid,
    pub name: String,
}

pub fn check_account_exists(conn: &Connection, name: &str) -> Result<bool> {
    let mut stmt = conn.prepare("SELECT COUNT(*) FROM accounts WHERE name = ?1")?;
    let count: i64 = stmt.query_row(params![name], |row| row.get(0))?;
    Ok(count > 0)
}

/// Adds a new account. 
/// We use the params! macro for better readability.
pub fn add_account(conn: &Connection, name: &str) -> Result<usize, rusqlite::Error> {
    if check_account_exists(conn, name)? {
        eprintln!("Error: An account with the name '{}' already exists.", name);
        return Ok(0); // Indicate that no new account was added
    }

    let id = Uuid::now_v7();

    let result = conn.execute(
        "INSERT INTO accounts (id, name) VALUES (?1, ?2)",
        params![id.as_bytes(), name],
    )?;

    Ok(result)
}

/// Lists accounts.
/// Note: I swapped 'AccountArr' for a standard Vec<Account> for flexibility.
pub fn list_accounts(conn: &Connection, limit: Option<u32>) -> Result<Vec<Account>> {
    let val = limit.unwrap_or(10);
    let mut stmt = conn.prepare("SELECT id, name FROM accounts LIMIT ?1")?;

    let account_iter = stmt.query_map([val], |row| {
        let bytes: Vec<u8> = row.get(0)?;
        Ok(Account {
            id: Uuid::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?,
            name: row.get(1)?,
        })
    })?;

    // Collect the iterator into a Result<Vec<Account>> automatically
    account_iter.collect()
}

pub fn get_account(conn: &Connection, name: &str) -> Result<Account, rusqlite::Error> {
    let result = conn.query_row(
        "SELECT id, name FROM accounts WHERE name = ?1",
        params![name],
        |row| {
            let bytes: Vec<u8> = row.get(0)?;
            Ok(Account {
                id: Uuid::from_slice(&bytes).map_err(|_| rusqlite::Error::InvalidQuery)?,
                name: row.get(1)?,
            })
        },
    )?;

    Ok(result)
}

pub fn delete_account(conn: &Connection, name: &str) -> Result<()> {
    let affected = conn.execute("DELETE FROM accounts WHERE name = ?1", params![name])?;
    
    if affected == 0 {
        // Optional: return an error or handle the case where the name didn't exist
    }
    
    Ok(())
}

pub fn modify_account(conn: &Connection, old_name: &str, new_name: &str) -> Result<()> {
    let affected = conn.execute(
        "UPDATE accounts SET name = ?1 WHERE name = ?2",
        params![new_name, old_name],
    )?;

    if affected == 0 {
        eprintln!("Error: No account found with the name '{}'.", old_name);
        // Optional: return an error or handle the case where the old name didn't exist
    }

    Ok(())
}