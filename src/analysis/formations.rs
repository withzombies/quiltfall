//! Candidate attacks learned from the geometry of a player's adult cats.
//! Some reply suggestions also account for nearby kittens and opposing cats.
//! Reserves and legality are always checked by the solver.
use std::{collections::HashMap, sync::LazyLock};

type Attacks = HashMap<u64, Vec<(u8, u8)>>;

fn transform(square: u8, symmetry: u8) -> u8 {
    let (mut x, mut y) = (square % 8, square / 8);
    if symmetry & 1 != 0 {
        std::mem::swap(&mut x, &mut y);
    }
    if symmetry & 2 != 0 {
        x = 7 - x;
    }
    if symmetry & 4 != 0 {
        y = 7 - y;
    }
    x + 8 * y
}

// scripts/formations.py stores one orientation of each pattern. Expand it
// once, so the hot loop only needs to look up the player's existing mask.
static ATTACKS: LazyLock<Attacks> = LazyLock::new(|| expand(include_bytes!("formations.bin")));

fn mask(header: &[u8]) -> u64 {
    u64::from_le_bytes(header[..8].try_into().unwrap()) & 0x00ff_ffff_ffff_ffff
}

fn orient(mut pieces: u64, symmetry: u8) -> u64 {
    let mut cats = 0;
    while pieces != 0 {
        cats |= 1 << transform(pieces.trailing_zeros() as u8, symmetry);
        pieces &= pieces - 1;
    }
    cats
}

fn expand(mut data: &[u8]) -> Attacks {
    let mut table = Attacks::new();
    while !data.is_empty() {
        let (header, rest) = data.split_at(8);
        let pieces = mask(header);
        let (moves, tail) = rest.split_at(2 * usize::from(header[7]));
        data = tail;
        for symmetry in 0..8 {
            let cats = orient(pieces, symmetry);
            table.entry(cats).or_insert_with(|| {
                moves
                    .chunks_exact(2)
                    .map(|pair| {
                        let code = pair[0];
                        (transform(code & 63, symmetry) | (code & 64), pair[1])
                    })
                    .collect()
            });
        }
    }
    table
}

pub(super) fn suggestions(cats: u64) -> &'static [(u8, u8)] {
    ATTACKS.get(&cats).map_or(&[], Vec::as_slice)
}

// For a given formation, the response trees ask which other pieces are
// present on a few squares. Keep a single copy of each tree. The transform
// maps both its questions and its answers to this orientation of the quilt.
type Guides = HashMap<u64, (u8, &'static [u8])>;
static RESPONSES: LazyLock<Guides> = LazyLock::new(|| {
    let mut data = &include_bytes!("responses.bin")[..];
    let mut roots = Guides::new();
    while !data.is_empty() {
        let (header, tail) = data.split_at(9);
        let shape = mask(header);
        let size = u16::from_le_bytes([header[7], header[8]]);
        let (tree, rest) = tail.split_at(usize::from(size));
        data = rest;
        for symmetry in 0..8 {
            roots
                .entry(orient(shape, symmetry))
                .or_insert((symmetry, tree));
        }
    }
    roots
});

fn leaf(tree: &[u8], symmetry: u8) -> impl Iterator<Item = (u8, u8)> {
    tree[2..2 + usize::from(tree[1]) * 2]
        .chunks_exact(2)
        .map(move |pair| {
            let code = pair[0];
            (transform(code & 63, symmetry) | (code & 64), pair[1])
        })
}

// Features are our kittens, opposing cats and opposing kittens, in order.
// Zero is a leaf marker. The padded board never uses square zero.
pub(super) fn responses(cats: u64, features: [u64; 3]) -> impl Iterator<Item = (u8, u8)> {
    let (symmetry, mut tree) = RESPONSES.get(&cats).copied().unwrap_or((0, &[0, 0]));
    while tree[0] != 0 {
        let square = transform(tree[0] & 63, symmetry);
        let pieces = features[usize::from(tree[0] >> 6)];
        let skip = u16::from_le_bytes([tree[1], tree[2]]);
        let offset = if pieces & (1 << square) != 0 {
            usize::from(skip)
        } else {
            0
        };
        tree = &tree[3 + offset..];
    }
    leaf(tree, symmetry)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::tactics::QUILT;

    fn check(cats: u64, moves: &[(u8, u8)]) {
        assert_eq!(cats & !QUILT, 0);
        assert!(!moves.is_empty());
        assert!(moves.windows(2).all(|pair| pair[0].1 >= pair[1].1));
        for &(code, limit) in moves {
            let at = 1u64 << (code & 63);
            assert!(code < 128 && at & QUILT != 0 && cats & at == 0);
            assert!((5..=crate::analysis::solver::PROOF_DEPTH).contains(&limit));
            assert_eq!(limit % 2, 1);
        }
    }

    fn check_tree(cats: u64, symmetry: u8, tree: &[u8]) {
        if tree[0] == 0 {
            assert_eq!(tree.len(), 2 + usize::from(tree[1]) * 2);
            check(cats, &leaf(tree, symmetry).collect::<Vec<_>>());
        } else {
            let bit = 1 << transform(tree[0] & 63, symmetry);
            assert!(tree[0] < 192 && bit & QUILT != 0 && bit & cats == 0);
            let skip = u16::from_le_bytes([tree[1], tree[2]]);
            let (no, yes) = tree[3..].split_at(usize::from(skip));
            check_tree(cats, symmetry, no);
            check_tree(cats, symmetry, yes);
        }
    }

    #[test]
    fn every_orientation_proposes_only_empty_squares_for_this_formation() {
        assert!(!ATTACKS.is_empty());
        assert!(!RESPONSES.is_empty());
        for (&cats, moves) in ATTACKS.iter() {
            check(cats, moves);
        }
        for (&cats, &(symmetry, tree)) in RESPONSES.iter() {
            check_tree(cats, symmetry, tree);
        }
    }
}
