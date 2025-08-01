mod err;

use crate::err::ParseErr;
use serde::Deserialize;
use std::{error::Error, fs::File, io::Read};

#[derive(Debug, Eq, PartialEq, Deserialize)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq, Deserialize)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {
        let mut file = File::open(path).map_err(|e| Box::new(e))?;

        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .map_err(|e| Box::new(e))?;

        let parsed: Result<TodoList, serde_json::Error> = serde_json::from_str(&contents);

        match parsed {
            Ok(todo) => {
                if todo.tasks.is_empty() {
                    Err(Box::new(ParseErr::Empty))
                } else {
                    Ok(todo)
                }
            }
            Err(e) => Err(Box::new(ParseErr::Malformed(Box::new(e)))),
        }
    }
}
