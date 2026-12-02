use anyhow::{Context, Ok, Result};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: u32,
    #[serde(rename = "userId")]
    pub user_id: u32,
    pub title: String,
    pub completed: bool,
}

pub fn store_path() -> Result<PathBuf> {
    let dir = std::env::current_dir().context("Could not determine the current directory")?;
    Ok(dir.join("todos.json"))
}

pub fn load() -> Result<Vec<Todo>> {
    let path = store_path()?;

    if !path.exists() {
        return Ok(vec![]);
    }

    let data =
        fs::read_to_string(&path).with_context(|| format!("Could not read {}", path.display()))?;
    serde_json::from_str(&data).context("todos.json is corrupted")
}

pub fn save(todos: &[Todo]) -> Result<()> {
    fs::write(store_path()?, serde_json::to_string_pretty(todos)?)?;
    Ok(())
}

pub fn next_id(todos: &[Todo]) -> u32 {
    todos.iter().map(|t| t.id).max().unwrap_or(0) + 1
}

pub fn print_todo(t: &Todo) {
    let mark = if t.completed { "[x]" } else { "[]" };
    println!("{mark} #{:<3} {}", t.id, t.title);
}
