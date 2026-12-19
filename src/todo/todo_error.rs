use std::fmt;

pub enum TodoError {
    // TodoAlreadyExists,
    TodoNotFound,
    TodoAlreadyCompleted,
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // TodoError::TodoAlreadyExists => write!(f, "CONFLICT: Todo already exists."),
            TodoError::TodoAlreadyCompleted => write!(f, "CONFLICT: Todo already completed."),
            TodoError::TodoNotFound => write!(f, "NOT_FOUND: Todo not found."),
        }
    }
}
