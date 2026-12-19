use std::{
    collections::VecDeque,
    fs::File,
    io::{self, ErrorKind, Result},
};

use crate::todo::todo::Todo;

pub fn load_todos() -> Result<VecDeque<Todo>> {
    let file = match File::open("todos.json") {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(VecDeque::new());
        }
        Err(error) => return Err(error),
    };

    serde_json::from_reader(file).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
}

pub fn save_todos(todos: &VecDeque<Todo>) -> Result<()> {
    let file = File::create("todos.json")?;
    serde_json::to_writer_pretty(file, todos).map_err(|error| io::Error::other(error))
}
