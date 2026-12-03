use anyhow::{Result, anyhow};
use std::fmt;

// Using a trait
trait Node {
    type Item;
    fn data(&self) -> &Self::Item;
}

#[derive(Debug, Copy, Clone)]
pub struct Data<T>(T);

impl<T> Node for Data<T> {
    type Item = T;
    fn data(&self) -> &T {
        &self.0
    }
}

impl<T: std::fmt::Display> fmt::Display for Data<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

pub struct LLNode<T,U> {
    data: Box<dyn Node<Item = T>>,
    next: Option<Box<LLNode<U, U>>>,
}

impl<T: Node<Item = T> + 'static, U: Node<Item = U> + 'static> LLNode<T, U>{
    pub fn new(input: T) -> Self {
        Self { data: Box::new(input), next: None }
    }

    pub fn get_data(&self) -> Result<&dyn Node<Item = T>> {
        Ok(&*self.data)
    }

    pub fn set_data(&mut self, input: T) -> Result<()> {
        self.data = Box::new(input);
        Ok(())
    }

    pub fn add_node(&mut self, new_node: U) -> Result<()> {
        self.next = Some(Box::new(LLNode::new(new_node)));
        Ok(())
    }
    
    pub fn get_next_node(&self) -> Result<&Box<LLNode<U, U>>> {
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
        let testnum = 42_i32;
        let d = Data(42_i32);
        let n = LLNode::new(d);
        assert_eq!(n.get_data().unwrap().data(), &testnum);
    }
    /*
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
    */
}
