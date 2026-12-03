use anyhow::{Result, anyhow};
use std::fmt;

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Data<T> {
    MyData(T),
}

#[derive(PartialEq)]
pub struct LLNode<T> {
    pub data: Data<T>,
    next: Option<Box<LLNode<T>>>,
}

impl<T: std::fmt::Display> fmt::Display for Data<T> {
    fn fmt(&self, buff: &mut fmt::Formatter) -> fmt::Result {
        let Data::MyData(v) = self;
        write!(buff, "{}", v)
    }
}

impl<T> LLNode<T> {
    pub fn new(input: Data<T>) -> Self {
        Self { data: input, next: None }
    }

    pub fn get_data(&self) -> Result<&T> {
        let Data::MyData(v) = &self.data;
        Ok(&v)
    }

    pub fn set_data(&mut self, input: Data<T>) -> Result<&T> {
        self.data = input;
        let Data::MyData(v) = &self.data;
        Ok(&v)
    }

    pub fn add_node(&mut self, new_node: Data<T>) -> Result<()> {
        self.next = Some(Box::new(LLNode::new(new_node)));
        Ok(())
    }
    
    pub fn get_next_node(&self) -> Result<&Box<LLNode<T>>> {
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
        let n: LLNode<i32> = LLNode::new(Data::MyData(42_i32));
        assert_eq!(n.data, Data::MyData(42_i32));
    }
    #[test]
    fn test_get_data_works() {
        let n: LLNode<f32> = LLNode::new(Data::MyData(42_f32));
        let number = 42_f32;
        assert_eq!(n.get_data().expect("Error: Could not get data from node."), &number);
    }
    #[test]
    fn test_set_data_works() {
        let number = 42_f32;
        let mut n: LLNode<f32> = LLNode::new(Data::MyData(number));
        if let Ok(return_value) = n.set_data(Data::MyData(number)) {
            assert_eq!(n.get_data().expect("Error: Could not get data from node."), &number);
        } else {
            panic!("The method set_data() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_add_node_works() {
        let number = 42_i32;
        let mut n = LLNode::new(Data::MyData(number));
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(Data::MyData(24_i32)))) {
            assert_eq!(return_value, ());
        } else {
            panic!("The method add_node() for the struct LLNode fails.");
        }
    }
    #[test]
    fn test_get_next_node_works() {
        let number = 24_i32;
        let mut n = LLNode::new(Data::MyData(42_i32));
        if let Ok(return_value) = n.add_node(Box::new(LLNode::new(Data::MyData(number)))) {
            if return_value == () {
                assert_eq!(n.get_next_node().unwrap().get_data().expect("Error: Could not get data from node."), &number);
            }
        } else {
            panic!("The method get_next_node() for the struct LLNode fails.");
        }
    }
}
