mod err;

use std::{error::Error, fs::File, io::Read};

pub use crate::err::*;

#[derive(Debug, Eq, PartialEq)]
pub struct Task {
    pub id: u32,
    pub description: String,
    pub level: u32,
}

#[derive(Debug, Eq, PartialEq)]
pub struct TodoList {
    pub title: String,
    pub tasks: Vec<Task>,
}

impl TodoList {
  pub fn get_todo(path: &str) -> Result<TodoList, Box<dyn Error>> {

        let mut file = File::open(path).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let mut contents = String::new();
        file.read_to_string(&mut contents).map_err(|e| {
            Box::new(ReadErr {
                child_err: Box::new(e),
            }) as Box<dyn Error>
        })?;

        let parsed = json::parse(&contents);
        match parsed {
            Ok(todo_json) => {
                let title = todo_json["title"].as_str().unwrap_or("").to_string();
                let tasks_json = &todo_json["tasks"];
                
                if !tasks_json.is_array() || tasks_json.len() == 0 {
                    return Err(Box::new(ParseErr::Empty));
                }

                let mut tasks = Vec::new();
                for t in tasks_json.members() {
                    let task = Task {
                        id: t["id"].as_u32().unwrap_or(0),
                        description: t["description"].as_str().unwrap_or("").to_string(),
                        level: t["level"].as_u32().unwrap_or(0),
                    };
                    tasks.push(task);
                }

                Ok(TodoList { title, tasks })
            }
            Err(e) => Err(Box::new(ParseErr::Malformed(Box::new(e)))),
        }
    }
}
