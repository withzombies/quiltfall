//! Check short forcing lines separately from the statistical search.
//! An incomplete check can never establish a win.
use super::proof;
use crate::game::{Action, GameState, Kind, Phase};

// A one-cell border catches pieces moved off the six-by-six quilt.
pub(super) const QUILT: u64 = 0x007e_7e7e_7e7e_7e00;
pub(super) const AXES: [u32; 4] = [1, 7, 8, 9];

pub(super) fn line(cats: u64) -> bool {
    AXES.into_iter()
        .any(|d| cats & (cats >> d) & (cats >> (2 * d)) != 0)
}

// At the last placement, only the moving player's adult cats can win.
// Filter out squares which cannot give three aligned cats or eight on the
// board. Every proposed finish is still verified by the full rules below.
fn finishes(s: &GameState) -> impl Iterator<Item = Action> {
    let mut occupied = 0u64;
    let mut cats = 0u64;
    let mut cat = false;
    let mut kitten = false;
    for p in &s.pieces {
        if let Some(pos) = p.pos {
            let bit = 1u64 << (pos.x + 8 * pos.y + 9);
            occupied |= bit;
            if p.owner == s.turn && p.kind == Kind::Cat {
                cats |= bit;
            }
        } else if p.owner == s.turn {
            match p.kind {
                Kind::Kitten => kitten = true,
                Kind::Cat => cat = true,
            }
        }
    }
    let empty = QUILT & !occupied;
    let place = |kind, i: u32| Action::Place {
        kind,
        x: (i % 8) as i8 - 1,
        y: (i / 8) as i8 - 1,
    };
    // A nudge by the other player can leave an adult line intact. A kitten
    // never moves adults, so testing one legal kitten suffices in this case.
    let keep_line =
        (kitten && empty != 0 && line(cats)).then(|| place(Kind::Kitten, empty.trailing_zeros()));
    let mut targets = if cat && cats.count_ones() >= 2 {
        empty
    } else {
        0
    };
    keep_line.into_iter().chain(std::iter::from_fn(move || {
        while targets != 0 {
            let i = targets.trailing_zeros();
            let at = 1u64 << i;
            targets &= targets - 1;
            let mut result = cats | at;
            for d in AXES {
                for (neighbor, dest) in [(at << d, at << (2 * d)), (at >> d, at >> (2 * d))] {
                    if neighbor & cats != 0 && dest & occupied == 0 {
                        result ^= neighbor | (dest & QUILT);
                    }
                }
            }
            if result.count_ones() == 8 || line(result) {
                return Some(place(Kind::Cat, i));
            }
        }
        None
    }))
}

pub(super) fn winning_move(s: &GameState) -> Option<Action> {
    finishes(s).find(|a| {
        let after = s.apply(s.turn, a.clone()).unwrap().state;
        proof(&after, 0, &mut 12_000) == Some(s.turn)
    })
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct Replies {
    pub legal: usize,
    pub wins: usize,
    pub threats: usize,
    pub graduations: usize,
    pub most_cats_gained: usize,
    pub graduation_move: Option<Action>,
}

fn cats(s: &GameState, side: u8) -> usize {
    s.pieces
        .iter()
        .filter(|p| p.owner == side && p.kind == Kind::Cat)
        .count()
}

// Resolve separate choices in the same placement. The responder can choose
// the best path for each objective, but cannot count on a partner's help.
fn consequences(mut state: GameState, side: u8, budget: &mut usize) -> Option<(usize, bool, bool)> {
    match state.phase {
        Phase::Graduation { .. } => {
            let actor = state.actor();
            let mut result = if actor == side {
                (0, false, false)
            } else {
                (8, true, true)
            };
            for a in state.choices() {
                *budget = budget.checked_sub(1)?;
                let (count, win, threat) =
                    consequences(state.apply(actor, a).unwrap().state, side, budget)?;
                result = if actor == side {
                    (result.0.max(count), result.1 || win, result.2 || threat)
                } else {
                    (result.0.min(count), result.1 && win, result.2 && threat)
                };
            }
            Some(result)
        }
        Phase::Finished { winner, .. } => Some((cats(&state, side), winner == side, false)),
        Phase::Placement => {
            // A threat is a win on the following turn if left undisturbed.
            // It can still be stopped. A forced win requires a separate proof.
            state.turn = side;
            let threat = winning_move(&state).is_some();
            (*budget > 0).then_some((cats(&state, side), false, threat))
        }
    }
}

/// Count distinct legal replies, excluding resignation. Omit the comparison
/// when an unresolved choice precedes the next placement or work runs out.
pub fn replies(s: &GameState) -> Option<Replies> {
    if !matches!(s.phase, Phase::Placement) {
        return None;
    }
    let side = s.turn;
    let initial = cats(s, side);
    let actions = s.choices();
    let mut stats = Replies {
        legal: actions.len(),
        wins: 0,
        threats: 0,
        graduations: 0,
        most_cats_gained: 0,
        graduation_move: None,
    };
    let mut budget = 12_000;
    for a in actions {
        let after = s.apply(side, a.clone()).unwrap().state;
        let (count, win, threat) = consequences(after, side, &mut budget)?;
        stats.wins += usize::from(win);
        stats.threats += usize::from(threat);
        stats.graduations += usize::from(count > initial);
        if count - initial > stats.most_cats_gained {
            stats.most_cats_gained = count - initial;
            stats.graduation_move = Some(a);
        }
    }
    Some(stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finishing_filter_agrees_with_the_rules() {
        let mut seed = 777_u64;
        for first in 0..40 {
            let mut s = GameState::new(first % 2);
            for _ in 0..100 {
                if matches!(s.phase, Phase::Finished { .. }) {
                    break;
                }
                let actor = s.actor();
                let mut choices = s.choices();
                if matches!(s.phase, Phase::Placement) && s.move_count >= 10 {
                    let expected = choices.iter().any(|a| {
                        proof(&s.apply(actor, a.clone()).unwrap().state, 0, &mut 24_000)
                            == Some(actor)
                    });
                    assert_eq!(winning_move(&s).is_some(), expected);
                }
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let a = choices.swap_remove((seed >> 32) as usize % choices.len());
                s = s.apply(actor, a).unwrap().state;
            }
        }
    }
}
