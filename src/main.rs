mod mylist_v1;
use crate::mylist_v1::LLNode;

fn main() {
    let mut n = LLNode::new(1);
    let mut head: Box<LLNode> = Box::new(n);
    println!("{}", head.get_data());
    let mut m = LLNode::new(2);
    let mut tail: Box<LLNode> = Box::new(m);
    if let Ok(return_value) = head.add_node(tail) {
        println!("Node value {} added.", head.get_next_node().expect("Error: Could not find next node, we may be on the last one.").get_data());
    } else {
        println!("New node could not be added.");
    }
}
