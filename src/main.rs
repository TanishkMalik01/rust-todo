use serde::{Deserialize, Serialize};
use std::env::{self, Args};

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
fn done_task(id:i32){
  let mut todos = load_todos();
        for todo in &mut todos{
            if todo.id == id{
                todo.done = true;
            }
        }
        save_todos(&todos);}
    

fn delete_task(id:i32){
    let mut todos = load_todos();
    todos.retain(|todo| todo.id!=id);
     save_todos(&todos);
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
        "list" => { println!("We'll list all the tasks now! \n ");
            list_todos()
        }, 
        "done" => {
            let id = args[2].parse().unwrap();
            println!("Marked the tasks done");
            done_task(id);
                    },
        "delete" => {println!("The task is deleted!");
                    let id = args[2].parse().unwrap();
                    delete_task(id);},
        _ => println!("Unknown Command"),
    }
}
