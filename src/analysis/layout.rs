//! Geometry and immediate opportunities for the settled-position model.
//! Positions use the interior six rows and columns of an 8 by 8 bitboard.
use super::tactics::{AXES, QUILT, line};

pub const INPUTS: [&str; 16] = [
    "cats",
    "cats_on",
    "kittens_on",
    "cat_available",
    "both_available",
    "center",
    "edge",
    "extendable_pairs",
    "extendable_adult_pairs",
    "open_adult_pairs",
    "seven_cats_on",
    "initiative",
    "gain_to_move",
    "gain_if_unanswered",
    "win_to_move",
    "win_if_unanswered",
];

// Overlapping triples offer a choice. Consider each one, then check for a
// second surviving graduation. A full quilt with kittens allows one upgrade.
fn gain(all: u64, cats: u64) -> i8 {
    if all == cats {
        return 0;
    }
    let mut best = 0;
    for d in AXES {
        let mut starts = all & (all >> d) & (all >> (2 * d));
        while starts != 0 {
            let first = starts & starts.wrapping_neg();
            starts &= starts - 1;
            let group = first | first << d | first << (2 * d);
            let n = (group & !cats).count_ones() as i8;
            if n > 0 {
                best = best.max(n + gain(all ^ group, cats & !group));
            }
        }
    }
    best.max(i8::from(all.count_ones() == 8))
}

// Evaluate a single placement from either side. Only this player's pieces
// can form its new lines. Both players' pieces still block nudge destinations.
fn opportunities(occupied: u64, own: u64, cats: u64, pool: [bool; 2]) -> (i8, bool) {
    if own.count_ones() < 2 {
        return (0, false);
    }
    let mut best = 0;
    let mut win = false;
    let mut empty = QUILT & !occupied;
    while empty != 0 {
        let i = empty.trailing_zeros();
        empty &= empty - 1;
        let at = 1u64 << i;
        let mut near = 0;
        for d in AXES {
            near |= at << d | at >> d;
        }
        let mut kittens = own ^ cats;
        let mut adults = cats;
        let mut nudged = own & near;
        while nudged != 0 {
            let piece = nudged & nudged.wrapping_neg();
            nudged &= nudged - 1;
            // The padded border makes a push off any edge land on a zero bit.
            let dst = piece.rotate_left(piece.trailing_zeros().wrapping_sub(i)) & QUILT;
            if dst & occupied == 0 {
                let group = if piece & cats != 0 {
                    &mut adults
                } else {
                    &mut kittens
                };
                *group ^= piece | dst;
            }
        }
        if pool[0] {
            if line(cats) {
                win = true;
            } else {
                best = best.max(gain(kittens | cats | at, cats));
            }
        }
        if pool[1] {
            let after = adults | at;
            if after.count_ones() == 8 || line(after) {
                win = true;
            } else {
                best = best.max(gain(kittens | after, after));
            }
        }
    }
    (best, win)
}

/// Convert the historical 12 inputs to the current model inputs. A pair
/// needs room for a third square somewhere along its axis, even if that
/// square is presently occupied. Count actual legal opportunities separately.
pub fn inputs(base: [i8; 12], pieces: [(u64, u64, [bool; 2]); 2]) -> [i8; 16] {
    let mut x = [0; 16];
    x[..12].copy_from_slice(&base);
    let occupied = pieces[0].0 | pieces[1].0;
    for (side, (all, cats, pool)) in pieces.into_iter().enumerate() {
        let sign = 1 - 2 * side as i8;
        for d in AXES {
            let dead = !(QUILT << d | QUILT >> (2 * d));
            x[7] -= sign * (all & (all >> d) & dead).count_ones() as i8;
            x[8] -= sign * (cats & (cats >> d) & dead).count_ones() as i8;
        }
        let (best, win) = opportunities(occupied, all, cats, pool);
        let other = usize::from(sign != base[11]);
        x[12 + other] = sign * best;
        x[14 + other] = sign * i8::from(win);
    }
    x
}

/// Training and inference use the same signed layout and opportunities.
pub fn features(s: &crate::game::GameState) -> [i8; 16] {
    let mut pieces = [(0, 0, [false; 2]); 2];
    for p in &s.pieces {
        let (all, cats, pool) = &mut pieces[p.owner as usize];
        let adult = p.kind == crate::game::Kind::Cat;
        if let Some(pos) = p.pos {
            let bit = 1u64 << (pos.x + 8 * pos.y + 9);
            *all |= bit;
            if adult {
                *cats |= bit;
            }
        } else {
            pool[usize::from(adult)] = true;
        }
    }
    inputs(super::features(s), pieces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{GameState, Kind, Phase, Pos};

    #[test]
    fn all_adjacent_pairs_match_their_legal_finishes() {
        // Leave only two pieces on the quilt. An extension cannot rely on
        // help from a third piece already on the board.
        let mut totals = [0usize; 3];
        for y in 0..6 {
            for x in 0..6 {
                for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                    let inside =
                        |n| (0..6).contains(&(x + n * dx)) && (0..6).contains(&(y + n * dy));
                    if !inside(1) {
                        continue;
                    }
                    let ends = usize::from(inside(-1)) + usize::from(inside(2));
                    totals[ends] += 1;
                    for first in [Kind::Kitten, Kind::Cat] {
                        for second in [Kind::Kitten, Kind::Cat] {
                            let mut g = GameState::new(0);
                            g.pieces[0].pos = Some(Pos { x, y });
                            g.pieces[1].pos = Some(Pos {
                                x: x + dx,
                                y: y + dy,
                            });
                            g.pieces[0].kind = first;
                            g.pieces[1].kind = second;
                            g.pieces[2].kind = Kind::Cat;
                            let feature = features(&g);
                            let adults = first == Kind::Cat && second == Kind::Cat;
                            let mut wins = 0;
                            let mut growth = 0;
                            for a in g.choices() {
                                let s = g.apply(0, a).unwrap().state;
                                wins += usize::from(matches!(
                                    s.phase,
                                    Phase::Finished { winner: 0, .. }
                                ));
                                growth += usize::from(super::super::features(&s)[0] > feature[0]);
                            }
                            assert_eq!(feature[7], i8::from(ends > 0));
                            assert_eq!(feature[8], i8::from(adults && ends > 0));
                            assert_eq!(feature[14], i8::from(wins > 0));
                            assert_eq!(wins, if adults { ends } else { 0 });
                            assert_eq!(growth, if adults { ends } else { 2 * ends });
                            assert_eq!(
                                feature[12],
                                if ends == 0 {
                                    0
                                } else {
                                    3 - i8::from(first == Kind::Cat) - i8::from(second == Kind::Cat)
                                }
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(totals, [4, 52, 54]);
    }

    #[test]
    fn projected_gains_and_wins_agree_with_every_legal_reply() {
        let mut seed = 89u64;
        for i in 0..if cfg!(debug_assertions) { 10 } else { 500 } {
            let mut s = GameState::new((i % 2) as u8);
            for _ in 0..100 {
                if let Phase::Finished { .. } = s.phase {
                    break;
                }
                if matches!(s.phase, Phase::Placement) {
                    let data = features(&s);
                    for j in 0..2 {
                        let mut after = s.clone();
                        after.turn ^= j as u8;
                        let stats = super::super::replies(&after).unwrap();
                        let sign = 1 - 2 * after.turn as i8;
                        assert_eq!(data[12 + j], sign * stats.most_cats_gained as i8);
                        assert_eq!(data[14 + j], sign * i8::from(stats.wins != 0));
                    }
                }
                let mut actions = s.choices();
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let a = actions.swap_remove((seed >> 32) as usize % actions.len());
                s = s.apply(s.actor(), a).unwrap().state;
            }
        }
    }
}
