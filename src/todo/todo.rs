use std::fmt;

use serde::{Deserialize, Serialize};

use crate::todo::todo_error::TodoError;

pub enum TodoStatus {
    Pending,
    Completed,
}

impl fmt::Display for TodoStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoStatus::Completed => write!(f, "completed"),
            TodoStatus::Pending => write!(f, "pending"),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct Todo {
    title: String,
    description: String,
    completed: bool,
}

impl Todo {
    pub fn new(title: &str, description: &str) -> Self {
        Self {
            title: String::from(title),
            description: String::from(description),
            completed: false,
        }
    }
    pub fn get_title(&self) -> &str {
        &self.title
    }
    pub fn get_description(&self) -> &str {
        &self.description
    }
    pub fn get_status(&self) -> TodoStatus {
        if self.completed {
            TodoStatus::Completed
        } else {
            TodoStatus::Pending
        }
    }
    pub fn mark_complete(&mut self) -> Result<(), TodoError> {
        if self.completed {
            return Err(TodoError::TodoAlreadyCompleted);
        }
        self.completed = true;
        Ok(())
    }
}
