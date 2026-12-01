use anyhow::{Result, anyhow};
use std::fmt;

#[derive(Copy, Clone, PartialEq)]
pub enum Data<T> {
    MyData(T),
}

#[derive(PartialEq)]
pub struct LLNode<T> {
    data: Data<T>,
    next: Option<Box<LLNode<T>>>,
}

impl fmt::Display for Data<T> {
    fn fmt(&self, buff: &mut fmt::Formatter) -> fmt::Result {
        if let Data::MyData(v) = self.MyData {
            write!(buff, "{}", v)
        }
    }
}

impl<T> LLNode<T> {
    pub fn new(input: Data<T>) -> Self {
        Self { data: input, next: None }
    }

    pub fn get_data(&self) -> Result<&T> {
        if let Data::MyData(v) = self.data.MyData {
            Ok(&v)
        } else {
            None
        }
    }

    pub fn set_data(&mut self, input: Data<T>) -> Result<&T> {
        self.data = input;
        if let Data::MyData(v) = self.data.MyData {
            Ok(&v)
        }
    }

    pub fn add_node(&mut self, new_node: Box<LLNode<T>>) -> Result<()> {
        self.next = Some(new_node);
        Ok(())
    }
    
    pub fn get_next_node(&self) -> Result<&Box<LLNode>> {
        if let Some(val) = &self.next {
            Ok(&val)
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
        let n: LLNode<i32> = LLNode::new(42_i32);
        assert_eq!(n.data, Data::MyData(42_i32));
    }
    /*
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
    */
}
