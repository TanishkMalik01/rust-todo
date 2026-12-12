use serde::{Deserialize, Serialize};
use std::{env, vec};

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: i32,
    title: String,
    done: bool,
}

fn save_todos(todos: &[Todo]) {
    let json = serde_json::to_string_pretty(todos).unwrap();
    std::fs::write("todos.json", json).unwrap();
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("Usage: todo <add|list|done|delete>");
        return;
    }

    let command = args[1].as_str();

    match command {
        "add" => {
    let new_todo = Todo {
        id: 1,
        title: args[2].clone(),
        done: false,
    };
    let mut todos = load_todos();
    save_todos(&todos);
    println!("Task added!");
}
        "list" => println!("We will list all the tasks"),
        "done" => println!("All the tasks done"),
        "delete" => println!("The task is deleted!"),
        _ => println!("Unknown Command"),
    }
}

fn load_todos() -> Vec<Todo> {
    match std::fs::read_to_string("todos.json") {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}