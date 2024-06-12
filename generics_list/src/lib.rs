#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
    len: usize,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> List<T> {
        List { 
            head: None,
            len:0,
        }
    }

    pub fn push(&mut self, value: T) {
        let new_node = Node {
            value: value,
            next: self.head.take().map(Box::new),
        };
        self.head = Some(new_node);
        self.len += 1;
    }

    pub fn pop(&mut self) {
        if let Some(node) = self.head.take(){
            self.len -= 1;
            self.head = node.next.map(|node| *node);
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }
}