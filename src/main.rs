mod mylist_v1;
use crate::mylist_v1::*;
mod mylist_v2;
use crate::mylist_v2::*;

fn calling_v1() {
    let mut n = mylist_v1::LLNode::new(1);
    let mut head: Box<mylist_v1::LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = mylist_v1::LLNode::new(2);
    let mut tail: Box<mylist_v1::LLNode> = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        println!("Node value {} added.", head.get_next_node().expect("Error: Could not find next node, we may be on the last one.").get_data());
    } else {
        println!("New node could not be added.");
    }
}

fn calling_v2() {
    let mut n = mylist_v2::LLNode::new(Data::MyInteger(1));
    let mut head: Box<mylist_v2::LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = mylist_v2::LLNode::new(Data::MyInteger(2));
    let mut tail: Box<mylist_v2::LLNode> = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        println!("Node value {} added.", head.get_next_node().expect("Error: Could not find next node, we may be on the last one.").get_data());
    } else {
        println!("New node could not be added.");
    }
}

fn calling_v3() {
    let mut n = mylist_v2::LLNode::new(Data::MyInteger(1));
    let mut head: Box<mylist_v2::LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = mylist_v2::LLNode::new(Data::MyInteger(2));
    let mut tail: Box<mylist_v2::LLNode> = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        println!("Node value {} added.", head.get_next_node().expect("Error: Could not find next node, we may be on the last one.").get_data());
    } else {
        println!("New node could not be added.");
    }
    // First traversal
    println!("Starting first traversal...");
    let mut walker: &Box<mylist_v2::LLNode> = &head;
    println!("Node value {} found.", walker.get_data());
    walker = walker.get_next_node().expect("Error: End of list.");
    println!("Node value {} found.", walker.get_data());
    // Second traversal
    println!("Starting second traversal...");
    let mut walker: &Box<mylist_v2::LLNode> = &head;
    println!("Node value {} found.", walker.get_data());
    walker = walker.get_next_node().expect("Error: End of list.");
    println!("Node value {} found.", walker.get_data());
}

fn main() {
    calling_v1();
    calling_v2();
    calling_v3();
}
