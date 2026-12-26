//! Merkle tree over verification traces using SHA-256.

use crate::provenance::VerificationTrace;
use alloc::vec::Vec;
use sha2::{Digest, Sha256};

/// SHA-256 hash output.
pub type Hash = [u8; 32];

/// A simple binary Merkle tree over verification trace hashes.
#[derive(Clone, Debug)]
pub struct MerkleTree {
    leaves: Vec<Hash>,
    root: Hash,
}

impl MerkleTree {
    /// Build a Merkle tree from verification traces.
    pub fn from_traces(traces: &[VerificationTrace]) -> Self {
        let leaves: Vec<Hash> = traces.iter().map(|t| t.hash()).collect();
        let root = Self::compute_root(&leaves);
        MerkleTree { leaves, root }
    }

    /// Build from raw leaf hashes.
    pub fn from_hashes(hashes: Vec<Hash>) -> Self {
        let root = Self::compute_root(&hashes);
        MerkleTree {
            leaves: hashes,
            root,
        }
    }

    /// Empty tree with a zero root.
    pub fn empty() -> Self {
        MerkleTree {
            leaves: Vec::new(),
            root: [0u8; 32],
        }
    }

    /// Return the Merkle root.
    pub fn root(&self) -> &Hash {
        &self.root
    }

    /// Number of leaves.
    pub fn len(&self) -> usize {
        self.leaves.len()
    }

    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }

    /// Get a leaf hash by index.
    pub fn leaf(&self, index: usize) -> Option<&Hash> {
        self.leaves.get(index)
    }

    /// The rule (as in RFC 6962): a leaf node is `H(0x00 || leaf)`, an inner
    /// node is `H(0x01 || left || right)`, and a node without a partner moves
    /// up unchanged. No leaf is ever repeated.
    fn compute_root(leaves: &[Hash]) -> Hash {
        if leaves.is_empty() {
            return [0u8; 32];
        }
        let mut layer: Vec<Hash> = leaves.iter().map(hash_leaf).collect();
        while layer.len() > 1 {
            layer = layer
                .chunks(2)
                .map(|pair| match pair {
                    [left, right] => hash_pair(left, right),
                    _ => pair[0],
                })
                .collect();
        }
        layer[0]
    }
}

fn hash_leaf(leaf: &Hash) -> Hash {
    let mut hasher = Sha256::new();
    hasher.update([0u8]);
    hasher.update(leaf);
    hasher.finalize().into()
}

/// Hash a pair of nodes.
fn hash_pair(a: &Hash, b: &Hash) -> Hash {
    let mut hasher = Sha256::new();
    hasher.update([1u8]);
    hasher.update(a);
    hasher.update(b);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn empty_tree() {
        let tree = MerkleTree::empty();
        assert!(tree.is_empty());
        assert_eq!(*tree.root(), [0u8; 32]);
    }

    #[test]
    fn single_leaf() {
        let leaf = [0xAB; 32];
        let tree = MerkleTree::from_hashes(vec![leaf]);
        assert_eq!(tree.len(), 1);
        assert_eq!(*tree.root(), hash_leaf(&leaf));
    }

    #[test]
    fn two_leaves() {
        let a = [0xAA; 32];
        let b = [0xBB; 32];
        let tree = MerkleTree::from_hashes(vec![a, b]);
        assert_eq!(tree.len(), 2);
        assert_eq!(*tree.root(), hash_pair(&hash_leaf(&a), &hash_leaf(&b)));
    }

    #[test]
    fn three_leaves_deterministic() {
        let a = [0x01; 32];
        let b = [0x02; 32];
        let c = [0x03; 32];
        let tree1 = MerkleTree::from_hashes(vec![a, b, c]);
        let tree2 = MerkleTree::from_hashes(vec![a, b, c]);
        assert_eq!(tree1.root(), tree2.root());
    }
}
