mod cli;
mod storage;

use cli::{CLI, Commands};
use storage::{Todo, load, next_id, print_todo, save};

use anyhow::{Context, Result, bail};
use clap::Parser;

const API_URL: &str = "https://jsonplaceholder.typicode.com/todos";

#[tokio::main]
async fn main() -> Result<()> {
    let cli = CLI::parse();
    let mut todos = load()?;
    match cli.command {
        Commands::Import { limit } => {
            let remote: Vec<Todo> = reqwest::get(API_URL)
                .await?
                .error_for_status()?
                .json()
                .await?;

            let mut added = 0;
            for t in remote.into_iter().take(limit) {
                if !todos.iter().any(|x| x.id == t.id) {
                    todos.push(t);
                    added += 1;
                }
            }

            save(&todos)?;
            println!("Imported {added} todos.");
        }
        Commands::List { done, pending } => {
            let mut shown = 0;

            for t in todos
                .iter()
                .filter(|t| !done || t.completed)
                .filter(|t| !pending || !t.completed)
            {
                print_todo(t);
                shown += 1;
            }

            if shown == 0 {
                println!("Nothing to show, Try `add` or `import`");
            }
        }
        Commands::Add { title } => {
            let todo = Todo {
                id: next_id(&todos),
                user_id: 1,
                title,
                completed: false,
            };

            print_todo(&todo);
            todos.push(todo);
            save(&todos)?;
        }
        Commands::Done { id } => {
            let todo = todos
                .iter_mut()
                .find(|t| t.id == id)
                .with_context(|| format!("no todo with id {id}"))?;
            todo.completed = true;
            print_todo(todo);
            save(&todos)?;
        }

        Commands::Delete { id } => {
            let before = todos.len();
            todos.retain(|t| t.id != id);
            if todos.len() == before {
                bail!("no todo with id {id}");
            }
            save(&todos)?;
            println!("Deleted #{id}.");
        }
        Commands::Push { id } => {
            let todo = todos
                .iter()
                .find(|t| t.id == id)
                .with_context(|| format!("no todo with id {id}"))?;

            let client = reqwest::Client::new();
            // JSONPlaceholder only has todos 1..=200, so PUT those and POST new ones.
            let req = if id <= 200 {
                client.put(format!("{API_URL}/{id}"))
            } else {
                client.post(API_URL)
            };

            let resp: serde_json::Value = req
                .json(todo)
                .send()
                .await?
                .error_for_status()?
                .json()
                .await?;

            println!(
                "Server responded:\n{}",
                serde_json::to_string_pretty(&resp)?
            );
        }
        _ => bail!("Unknown command"),
    }
    Ok(())
}
