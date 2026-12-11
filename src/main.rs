use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: i32,
    title: String,
    done: bool,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len()<2{
        println!("Usage: todo <add | list | done | delete>");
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
            println!("{:?}", new_todo);
        }
        "list" => println!("We will list all the tasks"),
        "done" => println!("All the tasks done"),
        "delete" => println!("The task is deleted!"),
        _ => println!("Unknown Command"),
    }
}