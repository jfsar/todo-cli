use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo-cli")]
#[command(about = "A simple CLI todo manager")]

pub struct CLI {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Import {
        #[arg(short, long, default_value_t = 10)]
        limit: usize,
    },
    /// List local todos
    List {
        #[arg(long, conflicts_with = "pending")]
        done: bool,
        #[arg(long)]
        pending: bool,
    },
    /// Add a new local todo
    Add { title: String },
    /// Mark a todo as completed
    Done { id: u32 },
    /// Delete a todo
    Delete { id: u32 },
    /// Send a todo to the (fake) API with POST or PUT
    Push { id: u32 },
}
