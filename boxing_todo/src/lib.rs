mod err;
use err::{ ParseErr, ReadErr };
pub use json::{parse, stringify};
pub use std::error::Error;
use std::fs::File;
use std::io::Read;
use json::JsonValue;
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
        let mut file = match File::open(path) {
            Ok(f) => f,
            Err(e) => return Err(Box::new(ReadErr {child_err: Box::new(e)})),
        };
        let mut content = String::new();
        match file.read_to_string(&mut content) {
            Ok(_) => {},
            Err(e) => return Err(Box::new(ReadErr {child_err: Box::new(e)})),
        };
        let parsed = match parse(&content) {
            Ok(v) => v,
            Err(e) => return Err(Box::new(ParseErr::Malformed(Box::new(e)))),
        };
        let title = match parsed["title"].as_str() {
            None => return Err(Box::new(ParseErr::Empty)),
            Some(s) => s.to_string(),
        };
        if !parsed["tasks"].is_array() {
            return Err(Box::new(ParseErr::Empty));
        }
        let tasks = match json_array_to_tasks(&parsed["tasks"]) {
            None => return Err(Box::new(ParseErr::Empty)),
            Some(v) => v,
        };
        if tasks.is_empty() {
            return Err(Box::new(ParseErr::Empty));
        }
        Ok(TodoList {
            title,
            tasks,
        })
    }
}
fn json_array_to_tasks(arr: &JsonValue) -> Option<Vec<Task>> {
    let mut tasks: Vec<Task> = Vec::new();
    for i in 0.. {
        if arr[i].is_null() {
            break
        }
        let task = Task {
            id: arr[i]["id"].as_u32()?,
            description: arr[i]["description"].as_str()?.to_string(),
            level: arr[i]["level"].as_u32()?,
        };
        tasks.push(task);
    }
    Some(tasks)
}