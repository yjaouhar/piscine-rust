// use ref_cell::*;
use std::{cell::RefCell, rc::Rc};

#[derive(Debug)]
pub struct Tracker {
    pub messages: Rc<RefCell<Vec<String>>>,
    pub value: usize,
    pub max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Self {
            messages: Rc::new(RefCell::new(Vec::new())),
            value: 0,
            max,
        }
    }

    pub fn set_value(&self, value: &Rc<i32>) {
        let c = Rc::strong_count(value);
        if c > self.max {
            self.messages
                .borrow_mut()
                .push(format!("Error: You can't go over your quota!"));
        } else {
            let p = (c * 100) / self.max;
            self.messages
                .borrow_mut()
                .push(format!("Warning: You have used up over {}% of your quota!" , p));
        }
    }
        pub fn peek(&self, value: &Rc<i32>) {
        let c = Rc::strong_count(value);
            let p = (c * 100) / self.max;
            self.messages
                .borrow_mut()
                .push(format!("Info: This value would use {}% of your quota" , p));
        
    }
}
