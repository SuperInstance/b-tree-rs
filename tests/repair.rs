use b_tree_rs::BTree;
use std::cell::Cell;
use std::collections::BTreeSet;

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

#[test]
fn delete_of_absent_keys_leaves_tree_usable() {
    let mut t = BTree::new(2);
    for k in [3, 8, 2, 11, 5, 6, 4, 4, 3] {
        t.insert(k);
    }
    for k in [0, 9, 5] {
        t.delete(&k);
    }
    assert_eq!(t.inorder(), [&2, &3, &4, &6, &8, &11]);
}

#[test]
fn height_ignores_emptied_root() {
    let mut t = BTree::new(2);
    for k in 1..=4 {
        t.insert(k);
    }
    t.delete(&4);
    t.delete(&99);
    assert_eq!(t.height(), 1);
    for k in 1..=3 {
        t.delete(&k);
    }
    assert_eq!(t.height(), 0);
}

#[test]
fn random_operations_match_std_btreeset() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    for _ in 0..3000 {
        let degree = 2 + r.next(3) as usize;
        let span = 1 + r.next(60);
        let mut t = BTree::new(degree);
        let mut s = BTreeSet::new();
        for _ in 0..200 {
            let k = r.next(span);
            if r.next(2) == 0 {
                assert_eq!(t.insert(k), s.insert(k));
            } else {
                assert_eq!(t.delete(&k), s.remove(&k));
            }
            assert_eq!(t.len(), s.len());
            assert_eq!(t.search(&k), s.contains(&k));
        }
        assert!(t.inorder().into_iter().eq(s.iter()));
        let (a, b) = (r.next(span), r.next(span));
        let want: Vec<&u64> = s.iter().filter(|k| **k >= a && **k <= b).collect();
        assert_eq!(t.range_query(&a, &b), want);
    }
}

thread_local!(static CMPS: Cell<usize> = const { Cell::new(0) });
#[derive(PartialEq, Eq)]
struct Counted(u32);
impl Ord for Counted {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        CMPS.with(|c| c.set(c.get() + 1));
        self.0.cmp(&o.0)
    }
}
impl PartialOrd for Counted {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

#[test]
fn narrow_range_does_not_walk_the_whole_tree() {
    let mut t = BTree::new(3);
    for k in 0..20_000 {
        t.insert(Counted(k));
    }
    CMPS.with(|c| c.set(0));
    assert_eq!(t.range_query(&Counted(5), &Counted(9)).len(), 5);
    let n = CMPS.with(Cell::get);
    assert!(n < 400, "{n} comparisons");
}

#[test]
fn huge_degree_does_not_overflow() {
    let mut t = BTree::new(usize::MAX);
    assert!(t.insert(1));
    assert!(t.insert(2));
}
