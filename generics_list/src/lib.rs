#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T: std::fmt::Debug> List<T> {
    pub fn new() -> List<T> {
        List { head: None }
    }

    pub fn push(&mut self, value: T) {
        self.head = Some(Node {
            value: value,
            next: self.head.take().map(|s| Box::new(s)),
        });
    }

    pub fn pop(&mut self) {
        let ss = self.head.take().map(|s| s);
        match ss {
            Some(n) => self.head = n.next.map(|f| *f),
            _ => {}
        }
    }

    pub fn len(&self) -> usize {
        let mut counter = 0;
        let mut n =  self.head.as_ref() ;

        while  let Some(c) = n {
            n = c.next.as_ref().map(|f| &**f);
           counter+=1
        }
        counter
    }
}
