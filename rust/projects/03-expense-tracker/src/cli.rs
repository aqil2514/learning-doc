use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about = "Expense Tracker Cli")]
pub struct Cli {
    #[command(subcommand)]
    pub commands: ExpenseTrackerCli,
}

#[derive(Debug, Subcommand)]
pub enum ExpenseTrackerCli {
    Add {
        nominal: i64,
        category: String,
        note: Option<String>,
        #[arg(short, long)]
        date: Option<String>,
    },
    List {
        #[arg(short, long)]
        category: Option<String>,
    },
    Report {
        #[arg(short, long)]
        month: Option<String>,
    },
}
