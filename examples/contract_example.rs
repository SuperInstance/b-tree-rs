// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use b_tree_rs::BTree;
    let mut t = BTree::new(2);
    for k in [3, 1, 4, 1, 5] { t.insert(k); }
    assert!(t.search(&4) && !t.search(&2));
    assert_eq!(t.inorder(), vec![&1, &3, &4, &5]);
    assert_eq!(t.range_query(&3, &5), vec![&3, &4, &5]);
}
