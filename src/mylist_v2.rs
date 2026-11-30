use anyhow::{Result, anyhow};
use std::fmt;

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Data {
    MyInteger(i32),
    MyFloat(f32),
}

#[derive(PartialEq)]
pub struct LLNode {
    data: Data,
    next: Option<Box<LLNode>>,
}

impl fmt::Display for Data {
    fn fmt(&self, buff: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Data::MyInteger(i) => write!(buff, "{}", i),
            Data::MyFloat(f) => write!(buff, "{}", f),
        }
    }
}

impl LLNode {
    pub fn new(input: Data) -> Self {
        Self { data: input, next: None }
    }

    pub fn get_data(&self) -> Data {
        self.data
    }

    pub fn set_data(&mut self, input: Data) -> Result<Data> {
        self.data = input;
        Ok(self.data)
    }

    pub fn add_node(&mut self, new_node: Box<LLNode>) -> Result<Data> {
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
        let n = LLNode::new(Data::MyInteger(42_i32));
        assert_eq!(n.data, Data::MyInteger(42_i32));
    }
    #[test]
    fn test_get_data_works() {
        let n = LLNode::new(Data::MyFloat(42_f32));
        assert_eq!(n.get_data(), Data::MyFloat(42_f32));
    }
    #[test]
    fn test_set_data_works() {
        let mut n = LLNode::new(Data::MyFloat(42_f32));
        if let Ok(return_value) = n.set_data(Data::MyFloat(24_f32)) {
            assert_eq!(return_value, Data::MyFloat(24_f32));
        } else {
            panic!("The method set_data() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_add_node_works() {
        let mut n = LLNode::new(Data::MyInteger(42_i32));
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(Data::MyInteger(24_i32)))) {
            assert_eq!(return_value, Data::MyInteger(24_i32));
        } else {
            panic!("The method add_node() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_get_next_node_works() {
        let mut n = LLNode::new(Data::MyInteger(42_i32));
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(Data::MyInteger(24_i32)))) {
            assert_eq!(n.get_next_node().unwrap().get_data(), Data::MyInteger(24_i32));
        } else {
            panic!("The method get_next_node() for the struct LLNode fails.");
        }
    }
}
