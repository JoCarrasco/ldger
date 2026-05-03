use directories::ProjectDirs;
use rusqlite::Connection;
use std::fs;
use std::path::PathBuf;

pub fn init() -> Result<Connection, Box<dyn std::error::Error>> {
    // Load .env if present
    dotenvy::dotenv().ok();

    let db_path = get_db_path()?;

    // Ensure the directory exists
    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let conn = Connection::open(&db_path)?;

    println!("Database initialized at: {:?}", db_path);

    initialize_accounts_table(&conn)?;

    Ok(conn)
}

pub fn get_db_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    // Check for environment variable override
    if let Ok(path) = std::env::var("DATABASE_URL") {
        return Ok(PathBuf::from(path));
    }

    let proj_dirs = ProjectDirs::from("com", "ldger", "ldger")
        .ok_or("Could not determine project directories")?;

    let data_dir = proj_dirs.data_dir();
    Ok(data_dir.join("ldger.db"))
}

pub fn get_config_dir() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let proj_dirs = ProjectDirs::from("com", "ldger", "ldger")
        .ok_or("Could not determine project directories")?;

    let config_dir = proj_dirs.config_dir();
    if !config_dir.exists() {
        fs::create_dir_all(config_dir)?;
    }

    Ok(config_dir.to_path_buf())
}

/// Initializes the table. No need to check manually; 'IF NOT EXISTS' handles it.
pub fn initialize_accounts_table(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    let result = conn.execute(
        "CREATE TABLE IF NOT EXISTS accounts (
            id BLOB PRIMARY KEY,
            name TEXT NOT NULL
        )",
        [],
    );

    match result {
        Ok(_) => Ok(()),
        Err(e) => match e {
            rusqlite::Error::SqliteFailure(err, Some(ref msg)) if msg.contains("no such table") => {
                eprintln!(
                    "Error: The database table 'accounts' does not exist. Did you run the migrations?"
                );
                Err(e.into())
            }
            _ => Err(e.into()),
        },
    }
}
