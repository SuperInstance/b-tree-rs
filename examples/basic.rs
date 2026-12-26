//! Basic usage example for b-tree-rs
//!
//! Run with: cargo run --example basic

use b_tree_rs::BTree;

fn main() {
    let mut tree = BTree::new(3);
    for k in [10, 20, 5, 15] {
        tree.insert(k);
    }
    println!("keys:    {:?}", tree.inorder());
    println!("8..=18:  {:?}", tree.range_query(&8, &18));
}
