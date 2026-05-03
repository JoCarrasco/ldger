use clap::{Parser, Subcommand};

pub mod accounts;
pub mod db;

#[derive(Parser)]
#[command(name = "ldger")]
#[command(about = "A command line ledger tool", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Sets a custom config file
    #[arg(short, long, value_name = "FILE")]
    pub config: Option<std::path::PathBuf>,

    /// Turn debugging information on
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub debug: u8,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Transactions Module
    Tx,

    /// Accounts Module
    Acc {
        #[command(subcommand)]
        command: accounts::AccountCommands,
    },

    /// Budgets
    Bdg,

    /// Piggy Banks
    Pg,
}

impl Cli {
    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        // Initialize database
        let conn: rusqlite::Connection = db::init()?;
        
        let cli = Cli::parse();

        match &cli.command {
            Commands::Tx => {
                println!("Transactions module");
            },
            Commands::Acc { command } => {
                accounts::handle_command(&conn, command)?;
            }
            Commands::Bdg => {
                println!("Budgets");
            }
            Commands::Pg => {
                println!("Piggy Banks")
            }
        }

        Ok(())
    }
}

