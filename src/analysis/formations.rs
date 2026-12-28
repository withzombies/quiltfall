//! Candidate attacks learned from the geometry of a player's adult cats.
//! Neither the opponent nor the reserves are part of the lookup. A suggestion
//! may be illegal, or refuted on the very next turn. Only the solver can score it.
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
static ATTACKS: LazyLock<Attacks> = LazyLock::new(|| {
    let mut table = Attacks::new();
    let mut data = include_bytes!("formations.bin").as_slice();
    while !data.is_empty() {
        let (header, rest) = data.split_at(8);
        let pieces = u64::from_le_bytes(header.try_into().unwrap()) & 0x00ff_ffff_ffff_ffff;
        let (moves, tail) = rest.split_at(2 * usize::from(header[7]));
        data = tail;
        for symmetry in 0..8 {
            let mut bits = pieces;
            let mut cats = 0;
            while bits != 0 {
                cats |= 1 << transform(bits.trailing_zeros() as u8, symmetry);
                bits &= bits - 1;
            }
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
});

pub(super) fn suggestions(cats: u64) -> &'static [(u8, u8)] {
    ATTACKS.get(&cats).map_or(&[], Vec::as_slice)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::tactics::QUILT;

    #[test]
    fn every_orientation_proposes_only_empty_squares_for_this_formation() {
        assert!(!ATTACKS.is_empty());
        for (&cats, moves) in ATTACKS.iter() {
            assert_eq!(cats & !QUILT, 0);
            assert!(!moves.is_empty());
            for &(code, limit) in moves {
                let at = 1u64 << (code & 63);
                assert!(code < 128 && at & QUILT != 0 && cats & at == 0);
                assert!(matches!(limit, 5 | 7 | 9 | 11 | 13 | 15));
            }
        }
    }
}
