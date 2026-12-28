//! Full-width search for offline training. Use one table per line of input so
//! samples are reproducible regardless of the number or scheduling of workers.
use super::{Board, CENTER, INTERIOR, Mode, QUILT, Side, Solver, Turn, decode, next, take};
use crate::game::{Action, GameState, Phase};

fn activity(side: Side) -> i32 {
    75 * i32::from(side.adults)
        + 45 * side.cats.count_ones() as i32
        + 17 * (side.cats & INTERIOR).count_ones() as i32
        + 12 * (side.cats & CENTER).count_ones() as i32
}

impl Solver<'_> {
    // Try counter-threats before passive defenses. These weights affect
    // order only. Every legal placement remains in the search.
    pub(super) fn ordered(&mut self, board: Board, actor: usize, left: u8) -> Option<bool> {
        let last = self.last[usize::from(left)];
        let mut choices = Vec::with_capacity(72);
        let side = board.0[actor];
        for (cat, available) in [(true, side.can_play_cat()), (false, side.can_play_kitten())] {
            if !available {
                continue;
            }
            let mut empty = QUILT & !board.occupied();
            while empty != 0 {
                let at = take(&mut empty);
                let code = at.trailing_zeros() as u8 + 64 * u8::from(cat);
                let turn = board.place(actor, at, cat);
                let priority = match &turn {
                    Turn::Won => {
                        self.last[usize::from(left)] = code;
                        return Some(actor == 0);
                    }
                    Turn::Next(b) if b.wins_now(1 - actor) => -100_000,
                    Turn::Next(b) => {
                        2_000 * i32::from(b.wins_now(actor)) + activity(b.0[actor])
                            - activity(b.0[1 - actor])
                    }
                    Turn::Choose(_, who, _) => {
                        if *who == actor {
                            70
                        } else {
                            -70
                        }
                    }
                };
                let score = priority
                    + 64 * i32::from(code == last)
                    + 10 * i32::from(at & CENTER != 0)
                    + 7 * i32::from(at & INTERIOR != 0);
                choices.push((-score, code, turn));
            }
        }
        choices.sort_unstable_by_key(|&(priority, code, _)| (priority, code));
        for (_, code, turn) in choices {
            self.spend()?;
            if self.finish(turn, actor, left - 1)? == (actor == 0) {
                self.last[usize::from(left)] = code;
                return Some(actor == 0);
            }
        }
        Some(actor != 0)
    }
}

/// An offline search for a winning move within a fixed horizon. Unlike
/// winning_action, this can return a longer strategy to avoid repeating
/// expensive unsuccessful searches at every shorter horizon.
pub struct AttackStudy(Solver<'static>);

impl Default for AttackStudy {
    fn default() -> Self {
        Self(Solver {
            mode: Mode::Study,
            remaining: usize::MAX,
            ..Default::default()
        })
    }
}

impl AttackStudy {
    /// Test a single side, including when the other side is to move.
    /// False rules out a win only through the requested placement bound.
    /// None means the parameters exceed the offline solver's limits.
    pub fn can_force(&mut self, s: &GameState, winner: u8, bound: u8) -> Option<bool> {
        if winner > 1 || bound > super::PROOF_DEPTH {
            return None;
        }
        if let Phase::Finished { winner: actual, .. } = s.phase {
            return Some(actual == winner);
        }
        // Only the placer can win. Ignore a final opponent placement
        // without charging a pending graduation against the horizon.
        let last_is_ours = (next(s) == winner) == (bound % 2 == 1);
        let left = bound.saturating_sub(u8::from(!last_is_ours));
        self.0.forces(s, winner, left)
    }

    /// Prefer a short finish if available. Manual choices cost no placements.
    pub fn attack(&mut self, s: &GameState, bound: u8) -> Option<(Action, u8)> {
        if matches!(s.phase, Phase::Finished { .. }) || bound > super::PROOF_DEPTH {
            return None;
        }
        let actor = s.actor();
        let placing = matches!(s.phase, Phase::Placement);
        let limit = bound.checked_sub(u8::from((next(s) == actor) != (bound % 2 == 1)))?;
        if placing
            && limit > 0
            && let Some(a) = super::super::tactics::winning_move(s)
        {
            return Some((a, 1));
        }
        for left in [3, 5].into_iter().filter(|&d| d < limit).chain([limit]) {
            if (next(s) == actor) != (left % 2 == 1) {
                continue;
            }
            self.0.graduation = None;
            if self.0.forces(s, actor, left)? {
                let a = if placing {
                    decode(self.0.last[usize::from(left)])
                } else {
                    self.0.graduation.take()?
                };
                return Some((a, left));
            }
        }
        None
    }
}
