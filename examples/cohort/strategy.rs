//! Keep a strategy through an offline game. A proof is conditional on the
//! winner following it. Every legal action by the defender is covered.
use quiltfall::{
    analysis::{search, winning_action},
    game::{Action, GameState, Phase},
};

/// An independent search can be shared by games that reach the same layout.
/// The proof being followed belongs to one game, never to this shared cache.
pub(super) struct Pick {
    action: Action,
    proof: Option<Proof>,
}

impl Pick {
    pub(super) fn search(s: &GameState) -> Self {
        let best = search(s, 10_000).swap_remove(0);
        Self {
            action: best.action,
            proof: best.forced.map(|winner| Proof {
                winner,
                left: best.plies.unwrap(),
                reply: best.reply,
            }),
        }
    }
}

#[derive(Clone)]
struct Proof {
    winner: u8,
    left: u8,
    reply: Option<Action>,
}

#[derive(Default)]
pub(super) struct Strategy(Option<Proof>);

impl Strategy {
    pub(super) fn active(&self) -> bool {
        self.0.is_some()
    }

    pub(super) fn choose(&mut self, s: &GameState, pick: &Pick) -> Action {
        let mut action = pick.action.clone();
        let mut next = pick.proof.clone();
        if let Some(mut prior) = self.0.take() {
            if let Some(fresh) = &next {
                assert_eq!(fresh.winner, prior.winner);
            }
            if next.as_ref().is_none_or(|new| new.left > prior.left) {
                // A fresh search may have spent its budget on other moves.
                // Prefer a known reply. With several intervening decisions,
                // reconstruct a finish within the *remaining* bound. This
                // full-width fallback runs only in offline simulations.
                let reply = prior.reply.take();
                if s.actor() == prior.winner {
                    action = if let Some(a) = reply {
                        a
                    } else {
                        let (a, d) = winning_action(s, prior.left).expect("lost a proven line");
                        prior.left = d;
                        a
                    };
                }
                next = Some(prior);
            }
        }
        self.0 = next;
        self.advance(s);
        action
    }

    pub(super) fn opponent_moves(&mut self, s: &GameState) {
        if let Some(plan) = &mut self.0 {
            // A personality may deviate from a winning line. Never force
            // that player to take the reply the engine had in mind.
            if s.actor() == plan.winner {
                self.0 = None;
            } else {
                plan.reply = None;
                self.advance(s);
            }
        }
    }

    fn advance(&mut self, s: &GameState) {
        if let Some(plan) = &mut self.0
            && matches!(s.phase, Phase::Placement)
        {
            plan.left = plan.left.checked_sub(1).expect("expired win proof");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::positions::place;

    #[test]
    fn retain_the_winning_reply_through_a_new_search() {
        // Self-play opening 54. Starting a completely independent search on
        // every turn repeated the same four placements from this position.
        let mut s = "kC4 kE5 kF6 kD3 kB6 kF3 kE4 kD4 kB3 kE5 kB4 kD3
                     cD5 cC3 kE4 kD3 kC4 cE4 cD3 kC4 cE2 cD2 kD5 kA2
                     kE4 cB5 cC5 cE1 cB6 cD3 cE5 cD4 cE3 cA3 cC4 kE5"
            .split_whitespace()
            .fold(GameState::new(0), |s, a| {
                s.apply(s.actor(), place(a)).unwrap().state
            });
        let mut line = Strategy::default();
        let block = line.choose(&s, &Pick::search(&s));
        assert_eq!(block, place("kF4"));
        s = s.apply(0, block).unwrap().state;
        let reply = line.choose(&s, &Pick::search(&s));
        assert_eq!(reply, place("kD4"));
        s = s.apply(1, reply).unwrap().state;
        while !matches!(s.phase, Phase::Finished { .. }) {
            assert!(s.move_count < 46 || matches!(s.phase, Phase::Graduation { .. }));
            let a = line.choose(&s, &Pick::search(&s));
            s = s.apply(s.actor(), a).unwrap().state;
        }
        assert!(matches!(s.phase, Phase::Finished { winner: 1, .. }));
    }

    #[test]
    fn a_personality_is_free_to_miss_a_win() {
        let s = crate::positions::before(51)
            .apply(0, place("kE3"))
            .unwrap()
            .state;
        let mut line = Strategy(Some(Proof {
            winner: s.actor(),
            left: 3,
            reply: Some(place("cC4")),
        }));
        line.opponent_moves(&s);
        assert!(!line.active());
    }
}
