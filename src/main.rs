use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json;
use std::fs;
use std::io::Error;

#[derive(Serialize, Deserialize, Debug, Clone)]
struct TodoItem {
    name: String,
    done: bool,
}

struct FileBackend {
    directory: String,
    name: String,
}

impl FileBackend {
    fn json_path(&self) -> String {
        if self.directory.ends_with('/') {
            format!("{}{}", self.directory, self.name)
        } else {
            format!("{}/{}", self.directory, self.name)
        }
    }

    fn save_list(&self, todo_list: &Vec<TodoItem>) -> Result<(), Error> {
        let json = serde_json::to_string_pretty(&todo_list)?;
        fs::write(self.json_path(), json)?;
        Ok(())
    }

    fn fetch_list(&self) -> Result<Vec<TodoItem>, Error> {
        if let Ok(content) = fs::read_to_string(self.json_path()) {
            match serde_json::from_str(&content) {
                Ok(list) => Ok(list),
                Err(_) => Ok(Vec::new()),
            }
        } else {
            Ok(Vec::new())
        }
    }
}

fn strike_through(text: &str) -> String {
    text.chars().map(|c| format!("{}̶", c)).collect()
}

use colored::*; // Add at the top

fn print_task(todo_list: &Vec<TodoItem>) {
    if todo_list.is_empty() {
        println!("{}", "No ToDos found!".yellow().bold());
        return;
    }

    println!("{}", "📝 ToDo List:".cyan().bold());
    println!("{}", "-".repeat(40));

    for (i, task) in todo_list.iter().enumerate() {
        let index_str: ColoredString = format!("{:>2}.", i + 1).blue().bold();
        let name_str: ColoredString = if task.done {
            strike_through(&task.name).dimmed()
        } else {
            task.name.clone().color("white")
        };
        let status_str: ColoredString = if task.done {
            "✔ Done".green().bold()
        } else {
            "✗ Pending".red()
        };

        println!("{} {:<25} [{}]", index_str, name_str, status_str);
    }

    println!("{}", "-".repeat(40));
}

fn remove_indices(mut todo_list: Vec<TodoItem>, mut indices: Vec<usize>) -> Vec<TodoItem> {
    indices.sort_unstable_by(|a: &usize, b: &usize| b.cmp(a));
    for idx in indices {
        if idx < todo_list.len() {
            todo_list.remove(idx);
        }
    }
    todo_list
}

fn sort_todo_list(todo_list: Vec<TodoItem>) -> Vec<TodoItem>{
    let mut sorted_list : Vec<TodoItem> = Vec::new();
    for todo in &todo_list{
        if !todo.done {
            sorted_list.push(todo.clone());
        }
    }
    for todo in &todo_list{
        if todo.done {
            sorted_list.push(todo.clone());
        }
    }
    return sorted_list;
}

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "A simple CLI ToDo app", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add one or more tasks
    Add { tasks: Vec<String> },

    /// Mark tasks done by index
    Done { indices: Vec<usize> },

    /// Remove tasks by index
    Rm { indices: Vec<usize> },

    /// Remove all done tasks
    Clean,

    /// Reset all tasks
    Reset,

    /// Sort to display open tasks first
    Sort,

    /// List all tasks
    List,
}

fn main() {
    let backend = FileBackend {
        directory: "/Users/simi/todo".to_string(),
        name: "todo_list.json".to_string(),
    };

    let mut todo_list = backend.fetch_list().expect("Failed to read ToDos");
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { tasks } => {
            for task in tasks {
                todo_list.push(TodoItem { name: task, done: false });
            }
        }
        Commands::Done { indices } => {
            for idx in indices {
                if idx > 0 && idx <= todo_list.len() {
                    todo_list[idx - 1].done = true;
                }
            }
        }
        Commands::Rm { indices } => {
            let rm_indices: Vec<usize> = indices
                .into_iter()
                .filter(|&i| i > 0 && i <= todo_list.len())
                .map(|i| i - 1)
                .collect();
            todo_list = remove_indices(todo_list, rm_indices);
        }
        Commands::Clean => {
            let done_indices: Vec<usize> = todo_list
                .iter()
                .enumerate()
                .filter(|(_, t)| t.done)
                .map(|(i, _)| i)
                .collect();
            todo_list = remove_indices(todo_list, done_indices);
        }
        Commands::Sort => {
            todo_list = sort_todo_list(todo_list);
        }
        Commands::Reset => todo_list.clear(),
        Commands::List => {} // nothing to change
    }

    backend.save_list(&todo_list).expect("Failed to save ToDos");
    print_task(&todo_list);
}
