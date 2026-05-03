use clap::Subcommand;
use rusqlite::Connection;

mod list;
mod account_db_operations;
mod model;
mod get;
mod add;
mod remove;
mod modify;

#[derive(Subcommand)]
pub enum AccountCommands {
    /// List all accounts
    List,

    /// Get an account by name
    Get {
        /// Name of the account
        name: String,
    },

    /// Add an account
    Add {
        /// Name of the account
        name: String,
    },

    /// Remove an account
    Remove {
        /// Name of the account
        name: String,
    },

    /// Modify
    Modify {
        /// Old name of the account
        old_name: String,

        /// New name of the account
        new_name: String,
    }
}

pub fn handle_command(conn: &Connection, command: &AccountCommands) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        AccountCommands::List => {
            list::run(conn)?;
        }
        AccountCommands::Get { name } => {
            get::run(conn, name)?;
        }
        AccountCommands::Add { name } => {
            add::run(conn, name)?;
        }
        AccountCommands::Remove { name } => {
            remove::run(conn, name)?;
        }
        AccountCommands::Modify { old_name, new_name } => {
            modify::run(conn, old_name, new_name)?;
        }
    }
    Ok(())
}
