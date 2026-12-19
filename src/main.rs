use std::{collections::VecDeque, sync::Mutex, thread, time};

use crate::{
    input::get_line::get_input,
    storage::json::{load_todos, save_todos},
    terminal::clear_console,
    todo::{todo::Todo, todo_error::TodoError},
};

mod input;
mod storage;
mod terminal;
mod todo;

static TODOS: Mutex<VecDeque<Todo>> = Mutex::new(VecDeque::new());

fn pause() {
    thread::sleep(time::Duration::from_secs(1));
}

fn main() {
    match load_todos() {
        Ok(loaded_todos) => {
            let mut todos = TODOS.lock().unwrap();
            *todos = loaded_todos;
        }
        Err(error) => {
            eprintln!("[!] Failed to load todos: {error}");
            return;
        }
    }
    let options = [
        "Add todo",
        "List todo",
        "Mark todo as complete",
        "Delete todo",
        "Exit",
    ];
    let mut print_todos = false;

    loop {
        clear_console();
        println!(
            r#" ____            _                   _ _     _     _
|  _ \ _   _ ___| |_ _   _          | | |   (_)___| |_
| |_) | | | / __| __| | | |_____ _  | | |   | / __| __|
|  _ <| |_| \__ \ |_| |_| |_____| |_| | |___| \__ \ |_
|_| \_\\__,_|___/\__|\__, |      \___/|_____|_|___/\__|
                     |___/
----------------------------------------------------------"#
        );
        if print_todos {
            let todos = TODOS.lock().unwrap();
            if !todos.is_empty() {
                println!("\n### TODOS");
                for (i, todo) in todos.iter().enumerate() {
                    println!(
                        r#"
Index       : {}
Title       : {}
Description : {}
Status      : {}
----------------------------------"#,
                        (i + 1),
                        todo.get_title(),
                        todo.get_description(),
                        todo.get_status()
                    );
                }
            } else {
                println!("\n[!] Todos are empty.");
            }
            print_todos = false;
        }

        println!("");

        for (i, value) in options.iter().enumerate() {
            println!("[{}]. {value}", i + 1);
        }

        let choice: u8 = match get_input("\n[*] Enter your choice: ") {
            Ok(value) => value,
            Err(_) => {
                println!("[!] Invalid input");
                pause();
                continue;
            }
        };

        match choice {
            1 => {
                clear_console();

                println!("### Create Todo");
                println!("{:-<20}", "");

                let title: String = match get_input("[*] Enter Title: ") {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("[!] Failed to read title.");
                        pause();
                        continue;
                    }
                };

                let description: String = match get_input("[*] Enter Description: ") {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("[!] Failed to read description.");
                        pause();
                        continue;
                    }
                };

                let mut todos = TODOS.lock().unwrap();

                todos.push_back(Todo::new(&title, &description));

                match save_todos(&todos) {
                    Ok(()) => println!("[+] Todo added and saved."),
                    Err(error) => eprintln!("[!] Failed to save todos: {error}"),
                }

                drop(todos);
                pause();
            }

            2 => print_todos = true,

            3 => {
                println!("\n### Mark Todo as completed.");
                println!("{:-<20}", "");

                let index: usize = match get_input("[*] Enter todo index: ") {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("[!] Invalid index.");
                        pause();
                        continue;
                    }
                };

                let mut todos = TODOS.lock().unwrap();

                match todos.get_mut(index - 1) {
                    Some(todo) => match todo.mark_complete() {
                        Ok(()) => {
                            println!("[+] Todo marked as complete.");
                            if let Err(error) = save_todos(&todos) {
                                eprintln!("[!] Failed to save todos: {error}");
                            }
                        }
                        Err(error) => eprintln!("[!] {error}"),
                    },
                    None => eprintln!("[!] {}", TodoError::TodoNotFound),
                }

                drop(todos);
                pause();
            }

            4 => {
                println!("\n### Delete Todo");
                println!("{:-<20}", "");

                let index: usize = match get_input("[*] Enter todo index: ") {
                    Ok(value) => value,
                    Err(_) => {
                        eprintln!("[!] Invalid index.");
                        pause();
                        continue;
                    }
                };

                let mut todos = TODOS.lock().unwrap();

                match todos.remove(index - 1) {
                    Some(_) => {
                        println!("[+] Todo deleted.");

                        if let Err(error) = save_todos(&todos) {
                            eprintln!("[!] Failed to save todos: {error}");
                        }
                    }
                    None => eprintln!("[!] {}", TodoError::TodoNotFound),
                }

                drop(todos);
                pause();
            }

            5 => {
                println!("\n[!] Exiting...");
                break;
            }
            _ => {
                eprintln!("[!] Invalid choice. Try again.");
                pause();
            }
        }
    }
}
