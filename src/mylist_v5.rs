use anyhow::Result;
use std::fmt;
use std::any::Any;

#[derive(Debug)]
pub struct Node {
    pub data: Box<dyn Any>,
    next: Option<Box<Node>>,
}

impl Node {
    pub fn new<T: Any>(input: T) -> Self {
        Self { data: Box::new(input), next: None }
    }
}

#[derive(Debug)]
pub struct SinglyLinkedList {
    head: Option<Box<Node>>,
}

impl SinglyLinkedList {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push<T: Any>(&mut self, input: T) -> Result<()> {
        if self.head.is_some() {
            let mut nd = &mut self.head;
            if nd.as_ref().unwrap().next.is_none() {
                nd.as_mut().unwrap().next = Some(Box::new(Node::new(input)));
            } else {
                while nd.as_ref().unwrap().next.is_some() {
                    nd = &mut nd.as_mut().unwrap().next;
                }
                nd.as_mut().unwrap().next = Some(Box::new(Node::new(input)));
            }
        } else {
            self.head = Some(Box::new(Node::new(input)));
        }
        Ok(())
    }

    pub fn pull(&mut self) -> Option<Box<Node>> {
        if self.head.is_none() {
            None
        } else {
            let mut nd = self.head.take();
            self.head = nd.as_mut().unwrap().next.take();
            nd
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_creation_push_works() {
        let testnum = 42_i32;
        let mut l = SinglyLinkedList::new();
        assert_eq!(l.push(testnum).unwrap(), ());
    }
    #[test]
    fn test_pull_works() {
        let testnum = 42_i32;
        let mut l = SinglyLinkedList::new();
        if l.push(testnum).unwrap() == () {
            println!("New node successfully created with data type i32.");
        }
        let pulled_value = l.pull().unwrap();
        assert_eq!(pulled_value.data.downcast_ref::<i32>(), Some(&testnum));
    }
    #[test]
    fn test_heterogeneity_works() {
        let (testnum1, testnum2, testnum3) = (42_i32, 1024.667_f32, 8_u8);
        let mut l = SinglyLinkedList::new();
        if l.push(testnum1).unwrap() == () {
            println!("New node successfully created with data type i32.");
        }
        if l.push(testnum2).unwrap() == () {
            println!("New node successfully created with data type f32.");
        }
        if l.push(testnum3).unwrap() == () {
            println!("New node successfully created with data type u8.");
        }
        assert_eq!(l.pull().unwrap().data.downcast_ref::<i32>(), Some(&testnum1));
        assert_eq!(l.pull().unwrap().data.downcast_ref::<f32>(), Some(&testnum2));
        assert_eq!(l.pull().unwrap().data.downcast_ref::<u8>(), Some(&testnum3));
    }
}
