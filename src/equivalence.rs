use crate::union_find::UnionFind;
use index_type::IndexType;
use std::borrow::Borrow;
use std::collections::HashMap;
use std::hash::Hash;

#[derive(IndexType, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct ValueId(usize);

// Equivalence closure over arbitrary values
pub struct EquivRel<V> {
    // Assign a unique ID to each distinct value
    ids: HashMap<V, ValueId>,
    // Store equivalent value IDs via a union-find
    uf: UnionFind<ValueId>,
    // Store the values in each equivalence class, identified by the root ID of its values
    classes: HashMap<ValueId, Vec<V>>,
}

impl<V: Clone + Eq + Hash> EquivRel<V> {
    pub fn new() -> Self {
        Self {
            ids: HashMap::new(),
            uf: UnionFind::new(),
            classes: HashMap::new(),
        }
    }

    fn find_or_add<Q: ?Sized>(&mut self, value: &Q) -> ValueId
    where
        V: Borrow<Q>,
        Q: ToOwned<Owned = V> + Eq + Hash,
    {
        match self.ids.get(value) {
            Some(&id) => self.uf.find(id).unwrap(),
            None => {
                let id = self.uf.add();
                self.ids.insert(value.to_owned(), id);
                self.classes.insert(id, vec![value.to_owned()]);
                id
            }
        }
    }

    pub fn declare_equiv<Q: ?Sized>(&mut self, v1: &Q, v2: &Q)
    where
        V: Borrow<Q>,
        Q: ToOwned<Owned = V> + Eq + Hash,
    {
        let i1 = self.find_or_add(v1);
        let i2 = self.find_or_add(v2);
        self.uf.union(i1, i2);
        let e2 = self.classes.remove(&i2).unwrap();
        let e1 = self.classes.get_mut(&i1).unwrap();
        e1.extend(e2);
    }

    pub fn equiv<Q: ?Sized>(&mut self, v1: &Q, v2: &Q) -> bool
    where
        V: Borrow<Q>,
        Q: ToOwned<Owned = V> + Eq + Hash,
    {
        self.find_or_add(v1) == self.find_or_add(v2)
    }

    pub fn find_equiv<Q: ?Sized>(&mut self, v: &Q) -> Vec<V>
    where
        V: Borrow<Q>,
        Q: ToOwned<Owned = V> + Eq + Hash,
    {
        let i = self.find_or_add(v);
        self.classes[&i].clone()
    }

    pub fn num_classes(&self) -> usize {
        self.classes.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::equivalence::EquivRel;

    #[test]
    fn test_equiv_rel() {
        let mut rel: EquivRel<String> = EquivRel::new();

        // Start with singleton sets: {{a}, {b}, {c}}
        assert!(!rel.equiv("a", "b"));
        assert!(!rel.equiv("b", "c"));
        assert!(!rel.equiv("a", "c"));
        assert_eq!(rel.num_classes(), 3);
        assert_eq!(rel.find_equiv("a"), vec!["a"]);
        assert_eq!(rel.find_equiv("b"), vec!["b"]);
        assert_eq!(rel.find_equiv("c"), vec!["c"]);

        // a = b => {{a, b}, {c}}
        rel.declare_equiv("a", "b");
        assert!(rel.equiv("a", "b"));
        assert!(!rel.equiv("b", "c"));
        assert!(!rel.equiv("a", "c"));
        assert_eq!(rel.num_classes(), 2);
        assert_eq!(rel.find_equiv("a"), vec!["a", "b"]);
        assert_eq!(rel.find_equiv("b"), vec!["a", "b"]);
        assert_eq!(rel.find_equiv("c"), vec!["c"]);

        // c = a => {{c, a, b}}
        rel.declare_equiv("c", "a");
        assert!(rel.equiv("a", "b"));
        assert!(rel.equiv("b", "c"));
        assert!(rel.equiv("a", "c"));
        assert_eq!(rel.num_classes(), 1);
        assert_eq!(rel.find_equiv("a"), vec!["c", "a", "b"]);
        assert_eq!(rel.find_equiv("b"), vec!["c", "a", "b"]);
        assert_eq!(rel.find_equiv("c"), vec!["c", "a", "b"]);
    }
}
