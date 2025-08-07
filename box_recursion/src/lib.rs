#[derive(Debug,Clone, PartialEq)]
pub enum Role {
    CEO,
    Manager,
    Worker,
}

impl From<&str> for Role {
    fn from(s: &str) -> Self {
        match s {
            "CEO" => Role::CEO,
            "Manager" => Role::Manager,
            _ => Role::Worker,
        }
    }
}

#[derive(Debug)]
pub struct WorkEnvironment {
    pub grade: Link,
}

pub type Link = Option<Box<Worker>>;

#[derive(Debug, Clone)]
pub struct Worker {
    pub role: Role,
    pub name: String,
    pub next: Link,
}

impl WorkEnvironment {
    pub fn new() -> Self {
        Self { grade: None }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        self.grade = Some(Box::new(Worker {
            role: Role::from(role),
            name: name.to_string(),
            next: self.grade.take(),
        }));
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        let last = self.grade.take()?;
        self.grade = last.next;

        Some(last.name)
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        let last = self.grade.as_ref()?;

        Some((last.name.to_string(), last.role.clone()))
    }
}
