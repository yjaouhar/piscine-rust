#[derive(Debug, PartialEq)]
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
            "Worker" => Role::Worker,
            _ => todo!(),
        }
    }
}

#[derive(Debug)]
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

impl WorkEnvironment {
    pub fn new() -> Self {
        Self { grade: None }
    }

    pub fn add_worker(&mut self, name: &str, role: &str) {
        self.grade = Some(Box::new(Worker {
            role: role.to_string(),
            name: name.to_string(),
            next: self.grade.take(),
        }));
    }

    pub fn remove_worker(&mut self) -> Option<String> {
        todo!()
    }

    pub fn last_worker(&self) -> Option<(String, Role)> {
        
        let last  = self.grade.unwrap().name;
        // println!("-----> {:?}", );
        Some(("hhhh".to_string() , Role::CEO))
    }
}
