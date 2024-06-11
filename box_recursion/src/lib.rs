use std::mem;
#[derive(Debug, Default)]
pub struct WorkEnvironment {
    pub grade: Link,
}
pub type Link = Option<Box<Worker>>;
#[derive(Debug)]
pub struct Worker {
    pub role: String,
    pub name: String,
    pub next: Link,
}
impl Worker {
    fn new(t: String, name: String) -> Self {
        Self {
            role: t,
            name: name,
            next: None,
        }
    }
}
impl WorkEnvironment {
    pub fn new() -> Self {
        Self {
            grade: None,
        }
    }
    pub fn add_worker(&mut self, t: String, name: String) {
        let old = mem::replace(
            &mut self.grade,
            Some(Box::new(Worker::new(t, name)))
        );
        self.grade.as_mut().unwrap().next = old
    }
    pub fn remove_worker(&mut self) -> Option<String> {
        self.grade.take().map(|mut worker| {
            self.grade = worker.next.take();
            worker.name
        })
    }
    pub fn last_worker(&self) -> Option<(String, String)> {
        self.grade.as_ref().map(|worker| (worker.name.clone(), worker.role.clone()))
    }
}