pub use std::rc::Rc;

pub struct Node {
    pub ref_list: Vec<Rc<String>>,
}

impl Node {
    pub fn new(ref_list: Vec<Rc<String>>) -> Node {
        Node { ref_list }
    }

    pub fn add_element(&mut self, v: Rc<String>) {
        self.ref_list.push(v)
    }

    pub fn rm_all_ref(&mut self, v: Rc<String>) {
        self.ref_list.retain(|rc| !Rc::ptr_eq(rc, &v))
    }
}

pub fn how_many_references(ref_list: &Rc<String>) -> usize {
    Rc::strong_count(ref_list)
}

