use index_type::IndexType;
use index_type::vec::TypedVec;

enum UnionFindEntry<I> {
    Root,
    Child { parent: I },
}

// Equivalence closure over dense indices (0, 1, ..., n as usize)
// implemented as a forest of parent pointer trees
pub struct UnionFind<I: IndexType> {
    entries: TypedVec<I, UnionFindEntry<I>>,
}

impl<I: IndexType> UnionFind<I> {
    pub fn new() -> Self {
        Self {
            entries: TypedVec::new(),
        }
    }

    pub fn add(&mut self) -> I {
        self.entries.push(UnionFindEntry::Root)
    }

    pub fn union(&mut self, i1: I, i2: I) {
        let root1 = self.find(i1).unwrap();
        let root2 = self.find(i2).unwrap();
        if root1 != root2 {
            self.entries[root2] = UnionFindEntry::Child { parent: root1 };
        }
    }

    pub fn find(&self, i: I) -> Option<I> {
        match self.entries.get(i)? {
            UnionFindEntry::Root => Some(i),
            UnionFindEntry::Child { parent } => self.find(*parent),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::union_find::UnionFind;
    use index_type::IndexType;

    #[derive(IndexType, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
    struct ValueId(usize);

    #[test]
    fn test_union_find() {
        let mut uf: UnionFind<ValueId> = UnionFind::new();

        let i1 = uf.add();
        let i2 = uf.add();
        let i3 = uf.add();

        assert_ne!(i1, i2);
        assert_ne!(i2, i3);
        assert_ne!(i1, i3);

        assert_eq!(uf.find(i1), Some(i1));
        assert_eq!(uf.find(i2), Some(i2));
        assert_eq!(uf.find(i3), Some(i3));

        uf.union(i1, i2);

        assert_eq!(uf.find(i1), Some(i1));
        assert_eq!(uf.find(i2), Some(i1));
        assert_eq!(uf.find(i3), Some(i3));

        uf.union(i3, i1);

        assert_eq!(uf.find(i1), Some(i3));
        assert_eq!(uf.find(i2), Some(i3));
        assert_eq!(uf.find(i3), Some(i3));
    }
}
