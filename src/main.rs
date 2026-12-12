use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: i32,
    title: String,
    done: bool,
}

fn load_todos() -> Vec<Todo> {
    match std::fs::read_to_string("todos.json") {
        Ok(content) => serde_json::from_str(&content).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn save_todos(todos: &[Todo]) {
    let json = serde_json::to_string_pretty(todos).unwrap();
    std::fs::write("todos.json", json).unwrap();
}

fn list_todos(){
    let todos = load_todos();
    for todo in &todos{
        if todo.done == true{
            println!("[X] {:?}", todo.title);
        }else{
            println!("[] {:?}", todo.title);
        }
    }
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
            if args.len() < 3 {
                println!("Usage: todo add <title>");
                return;
            }
            let mut todos = load_todos();
            let new_todo = Todo {
                id: todos.len() as i32 + 1,
                title: args[2].clone(),
                done: false,
            };
            todos.push(new_todo);
            save_todos(&todos);
            println!("Task added!");
        }
        "list" => list_todos(),
        "done" => println!("All the tasks done"),
        "delete" => println!("The task is deleted!"),
        _ => println!("Unknown Command"),
    }
}