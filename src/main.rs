mod mylist_v1;
use crate::mylist_v1::*;
mod mylist_v2;
use crate::mylist_v2::*;
mod mylist_v3;
use crate::mylist_v3::*;
mod mylist_v4;
use crate::mylist_v4::*;
mod mylist_v5;
use crate::mylist_v5::*;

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
    let mut n = mylist_v2::LLNode::new(mylist_v2::Data::MyInteger(1));
    let mut head: Box<mylist_v2::LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = mylist_v2::LLNode::new(mylist_v2::Data::MyInteger(2));
    let mut tail: Box<mylist_v2::LLNode> = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        println!("Node value {} added.", head.get_next_node().expect("Error: Could not find next node, we may be on the last one.").get_data());
    } else {
        println!("New node could not be added.");
    }
}

fn calling_v3() {
    let mut n = mylist_v2::LLNode::new(mylist_v2::Data::MyInteger(1));
    let mut head: Box<mylist_v2::LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = mylist_v2::LLNode::new(mylist_v2::Data::MyInteger(2));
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

fn calling_v4() {
    let mut n: mylist_v3::LLNode<i32> = mylist_v3::LLNode::new(mylist_v3::Data::<i32>::MyData(1_i32));
    let mut head = Box::new(n);
    println!("{}", head.get_data().unwrap());
    // Uncomment the next line, and comment the line after to see the error when 
    // heterogenous data types are added to the list. The data type of the list
    // is bound to the data type used in LLNode.
    //let mut m = mylist_v3::LLNode::new(mylist_v3::Data::MyData(2.01_f32));
    let mut m = mylist_v3::LLNode::new(mylist_v3::Data::MyData(201_i32));
    let mut tail = Box::new(m);
    if let Ok(return_value) = head.add_node(tail.data) {
        if return_value == () {
            println!("Node value 2.01 was added.");
        }
    } else {
        println!("New node could not be added.");
    }
}
    /*
fn calling_v5() {
    let mut n: mylist_v4::LLNode = mylist_v4::LLNode::new(mylist_v4::Data::<i32>::MyData(1_i32));
    let mut head = Box::new(n);
    println!("{}", head.get_data().unwrap());
    let mut m = mylist_v3::LLNode::new(mylist_v3::Data::MyData(2.01_f32));
    let mut tail = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        if return_value == () {
            println!("Node value 2.01 was added.");
        }
    } else {
        println!("New node could not be added.");
    }
}
    */

fn calling_v6() {
    let (num1, num2, num3) = (42_i32, 1024.667_f32, 8_u8);
    let mut l = SinglyLinkedList::new();
    if l.push(num1).unwrap() == () {
        println!("New node successfully created with data type i32.");
    }
    if l.push(num2).unwrap() == () {
        println!("New node successfully created with data type f32.");
    }
    if l.push(num3).unwrap() == () {
        println!("New node successfully created with data type u8.");
    }
    println!("Number from list : {}", l.pull().unwrap().data.downcast_ref::<i32>().unwrap());
    println!("Number from list : {}", l.pull().unwrap().data.downcast_ref::<f32>().unwrap());
    println!("Number from list : {}", l.pull().unwrap().data.downcast_ref::<u8>().unwrap());
}

fn main() {
    calling_v1();
    calling_v2();
    calling_v3();
    calling_v4();
 //   calling_v5();
    calling_v6();
}
