use anyhow::{Result, anyhow};

#[derive(PartialEq)]
pub struct LLNode {
    data: i32,
    next: Option<Box<LLNode>>,
}

impl LLNode {
    pub fn new(input: i32) -> Self {
        Self { data: input, next: None }
    }

    pub fn get_data(&self) -> i32 {
        self.data
    }

    pub fn set_data(&mut self, input: i32) -> Result<i32> {
        self.data = input;
        Ok(self.data)
    }

    pub fn add_node(&mut self, new_node: Box<LLNode>) -> Result<i32> {
        self.next = Some(new_node);
        Ok(self.next.as_ref().expect("Error: Could not find the next node in the list.").get_data())
    }
    
    pub fn get_next_node(&self) -> Result<&Box<LLNode>> {
        if let Some(val) = &self.next {
            Ok(val)
        } else {
            Err(anyhow!("Error: No next node found."))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new_node_creation_works() {
        let n = LLNode::new(42);
        assert_eq!(n.data, 42);
    }
    #[test]
    fn test_get_data_works() {
        let n = LLNode::new(42);
        assert_eq!(n.get_data(), 42);
    }
    #[test]
    fn test_set_data_works() {
        let mut n = LLNode::new(42);
        if let Ok(return_value) = n.set_data(24) {
            assert_eq!(return_value, 24);
        } else {
            panic!("The method set_data() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_add_node_works() {
        let mut n = LLNode::new(42);
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(24))) {
            assert_eq!(return_value, 24);
        } else {
            panic!("The method add_node() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_get_next_node_works() {
        let mut n = LLNode::new(42);
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(24))) {
            assert_eq!(n.get_next_node().unwrap().get_data(), 24);
        } else {
            panic!("The method get_next_node() for the struct LLNode fails.");
        }
    }
}
