use crate::union_find::UnionFind;
use index_type::IndexType;
use std::borrow::Borrow;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(IndexType, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ENodeId(usize);

#[derive(Clone, Eq, Hash, PartialEq, Debug)]
pub struct ENode<V> {
    value: V,
    children: Vec<ENodeId>,
}

impl<V: Clone> ENode<V> {
    pub fn new<Q: ?Sized>(value: &Q, children: &[ENodeId]) -> Self
    where
        V: Borrow<Q>,
        Q: ToOwned<Owned = V>,
    {
        Self {
            value: value.to_owned(),
            children: children.to_vec(),
        }
    }

    // Map each child e-node ID to its canonical ID (root ID in the union-find)
    pub fn canonicalize(&self, uf: &UnionFind<ENodeId>) -> Self {
        Self {
            value: self.value.clone(),
            children: self.children.iter().map(|&c| uf.find(c).unwrap()).collect(),
        }
    }
}

struct EClass<V> {
    enodes: Vec<ENode<V>>,
    parent_ids: HashSet<ENodeId>,
}

impl<V: Clone + Eq + Hash> EClass<V> {
    fn new(enode: ENode<V>) -> Self {
        Self {
            enodes: vec![enode],
            parent_ids: HashSet::new(),
        }
    }

    fn merge(&mut self, other: &Self) {
        self.enodes.extend(other.enodes.iter().cloned());
        self.parent_ids.extend(other.parent_ids.iter().cloned());
    }
}

// Congruence closure over e-nodes
pub struct CongRel<V> {
    // Assign a unique ID for each *canonical* e-node
    ids: HashMap<ENode<V>, ENodeId>, // typically known as the "hashcons"
    // Store equivalent e-node IDs via a union-find
    uf: UnionFind<ENodeId>,
    // Store the e-nodes in each e-class, identified by the root ID of its e-nodes
    classes: HashMap<ENodeId, EClass<V>>,
}

impl<V: Clone + Eq + Hash> CongRel<V> {
    pub fn new() -> Self {
        Self {
            uf: UnionFind::new(),
            ids: HashMap::new(),
            classes: HashMap::new(),
        }
    }

    pub fn find_or_add(&mut self, enode: &ENode<V>) -> ENodeId {
        let canonicalized_enode = enode.canonicalize(&self.uf);
        match self.ids.get(&canonicalized_enode) {
            Some(&id) => id,
            None => {
                let id = self.uf.add();
                self.ids.insert(canonicalized_enode.clone(), id);
                self.classes
                    .insert(id, EClass::new(canonicalized_enode.clone()));
                for child in canonicalized_enode.children.iter() {
                    let child_class = self.classes.get_mut(child).unwrap();
                    child_class.parent_ids.insert(id);
                }
                id
            }
        }
    }

    pub fn declare_equiv(&mut self, i1: ENodeId, i2: ENodeId) {
        let mut to_union = vec![(i1, i2)];
        while let Some((i, j)) = to_union.pop() {
            let i = self.uf.find(i).unwrap();
            let j = self.uf.find(j).unwrap();

            // Merge e-class j into e-class i
            self.uf.union(i, j);
            let eclass_j = self.classes.remove(&j).unwrap();
            let eclass_i = self.classes.get_mut(&i).unwrap();
            eclass_i.merge(&eclass_j);

            // Now we need to re-canonicalize (replace all pointers to j with pointers to i)

            // Re-canonicalize e-nodes (upward merging)
            for p in eclass_j.parent_ids {
                let eclass_p = self.classes.get_mut(&p).unwrap();
                let mut canonicalized_enodes: Vec<ENode<V>> = vec![];
                for enode in eclass_p.enodes.iter() {
                    let canonicalized_enode = enode.canonicalize(&self.uf);
                    match self.ids.get(&canonicalized_enode) {
                        Some(&e) => {
                            // The e-node has become identical to an existing e-node,
                            // so we need to recursively merge two e-classes
                            to_union.push((p, e));
                            self.ids.remove(enode);
                        }
                        None => canonicalized_enodes.push(canonicalized_enode),
                    }
                }
                eclass_p.enodes = canonicalized_enodes;
            }

            // Re-canonicalize parent IDs
            for enode in eclass_j.enodes {
                for c in enode.children {
                    let eclass_c = self.classes.get_mut(&c).unwrap();
                    eclass_c.parent_ids = eclass_c
                        .parent_ids
                        .iter()
                        .map(|&p| self.uf.find(p).unwrap())
                        .collect();
                }
            }
        }
    }

    pub fn equiv(&self, i1: ENodeId, i2: ENodeId) -> bool {
        self.uf.find(i1) == self.uf.find(i2)
    }

    pub fn find_equiv(&self, i: ENodeId) -> Vec<ENode<V>> {
        let eclass_id = self.uf.find(i).unwrap();
        self.classes[&eclass_id].enodes.clone()
    }

    pub fn num_classes(&self) -> usize {
        self.classes.len()
    }
}

#[cfg(test)]
mod tests {
    use crate::congruence::{CongRel, ENode};

    #[test]
    fn test_cong_rel_with_unary_fun() {
        let mut rel: CongRel<String> = CongRel::new();

        let a = rel.find_or_add(&ENode::new("a", &[]));
        let b = rel.find_or_add(&ENode::new("b", &[]));
        let fa = rel.find_or_add(&ENode::new("f", &[a]));
        let fb = rel.find_or_add(&ENode::new("f", &[b]));
        let gfa = rel.find_or_add(&ENode::new("g", &[fa]));
        let gfb = rel.find_or_add(&ENode::new("g", &[fb]));

        assert!(!rel.equiv(a, b));
        assert!(!rel.equiv(fa, fb));
        assert!(!rel.equiv(gfa, gfb));
        assert_eq!(rel.num_classes(), 6);

        rel.declare_equiv(a, b);

        assert!(rel.equiv(a, b));
        assert!(rel.equiv(fa, fb));
        assert!(rel.equiv(gfa, gfb));
        assert_eq!(rel.num_classes(), 3);

        assert_eq!(rel.find_equiv(a), rel.find_equiv(b));
        assert_eq!(rel.find_equiv(a).len(), 2);

        assert_eq!(rel.find_equiv(fa), rel.find_equiv(fb));
        assert_eq!(rel.find_equiv(fa).len(), 1);

        assert_eq!(rel.find_equiv(gfa), rel.find_equiv(gfb));
        assert_eq!(rel.find_equiv(gfa).len(), 1);
    }

    #[test]
    fn test_cong_rel_with_binary_fun() {
        let mut rel: CongRel<String> = CongRel::new();

        let a = rel.find_or_add(&ENode::new("a", &[]));
        let b = rel.find_or_add(&ENode::new("b", &[]));
        let c = rel.find_or_add(&ENode::new("c", &[]));

        let faa = rel.find_or_add(&ENode::new("a", &[a, a]));
        let fab = rel.find_or_add(&ENode::new("a", &[a, b]));
        let fca = rel.find_or_add(&ENode::new("a", &[c, a]));

        assert_eq!(rel.num_classes(), 6);

        rel.declare_equiv(a, b);

        assert!(rel.equiv(a, b));
        assert!(rel.equiv(faa, fab));
        assert!(!rel.equiv(faa, fca));
        assert_eq!(rel.num_classes(), 4);

        rel.declare_equiv(b, c);
        assert_eq!(rel.num_classes(), 2);
    }
}
