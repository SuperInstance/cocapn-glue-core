use cocapn_glue_core::provenance::MerkleTree;
use cocapn_glue_core::wire::*;
use sha2::{Digest, Sha256};

/// The written rule, recursively: split at the largest power of two below n.
fn slow_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    let mut h = Sha256::new();
    match leaves {
        [] => return [0; 32],
        [leaf] => {
            h.update([0]);
            h.update(leaf);
        }
        _ => {
            let k = leaves.len().next_power_of_two() / 2;
            h.update([1]);
            h.update(slow_root(&leaves[..k]));
            h.update(slow_root(&leaves[k..]));
        }
    }
    h.finalize().into()
}

#[test]
fn merkle_root_matches_the_rule_and_repeating_the_last_leaf_changes_it() {
    let mut leaves: Vec<[u8; 32]> = Vec::new();
    for n in 0..40u8 {
        let root = *MerkleTree::from_hashes(leaves.clone()).root();
        assert_eq!(root, slow_root(&leaves), "{n} leaves");
        if let Some(last) = leaves.last() {
            let mut longer = leaves.clone();
            longer.push(*last);
            assert_ne!(*MerkleTree::from_hashes(longer).root(), root, "{n} leaves");
        }
        leaves.push([n.wrapping_mul(97); 32]);
    }
}

#[test]
fn trailing_bytes_are_an_error() {
    let msg = WireMessage::Error(WireError::UnknownTier);
    let mut bytes = serialize_message(&msg).unwrap();
    bytes.push(0);
    assert!(deserialize_message(&bytes).is_err());
}

#[cfg(feature = "std")]
#[test]
fn a_cache_of_size_zero_stays_empty() {
    use cocapn_glue_core::plato::{SyncGeneration, TileCache};
    let mut cache = TileCache::new(0);
    cache.insert(vec![1], SyncGeneration(1), vec![2]);
    assert!(cache.is_empty());
}
