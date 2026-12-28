//! Extract candidate attacks for scripts/formations.py. The teacher uses the
//! original search and a separate, full-width solver. A hint never scores a move.
use super::{key, notation, play};
use quiltfall::{
    analysis::{search_unassisted, winning_action},
    game::{Action, GameState, Phase},
};
use std::collections::{BTreeSet, HashSet};

#[derive(Default)]
struct Examples {
    seen: HashSet<(String, u8, u8)>,
    hints: BTreeSet<(String, u8, String)>,
}

impl Examples {
    fn record(&mut self, s: &GameState, limit: u8, action: &Action) {
        if limit >= 5 && matches!(action, Action::Place { .. }) {
            self.hints.insert((key(s), limit, notation(action)));
        }
    }

    fn follow(&mut self, s: &GameState, winner: u8, left: u8) {
        if left < 5
            || matches!(s.phase, Phase::Finished { .. })
            || !self.seen.insert((key(s), winner, left))
        {
            return;
        }
        let cost = u8::from(matches!(s.phase, Phase::Placement));
        let actor = s.actor();
        if actor == winner {
            let (a, d) = winning_action(s, left).expect("unverified attack");
            self.record(s, d, &a);
            self.follow(&s.apply(actor, a).unwrap().state, winner, d - cost);
        } else {
            for a in s.choices() {
                self.follow(&s.apply(actor, a).unwrap().state, winner, left - cost);
            }
        }
    }

    fn study(&mut self, game: &str) {
        let mut s = GameState::new(0);
        for code in game.split_whitespace() {
            for c in search_unassisted(&s, 10_000) {
                let (Some(winner), Some(d)) = (c.forced, c.plies) else {
                    continue;
                };
                if d < 7 {
                    continue;
                }
                if s.actor() == winner {
                    self.record(&s, d, &c.action);
                }
                let mut left = d - u8::from(matches!(s.phase, Phase::Placement));
                let mut next = c.result.state;
                if let Some(a) = c.reply {
                    assert_eq!(next.actor(), winner);
                    self.record(&next, left, &a);
                    left -= u8::from(matches!(next.phase, Phase::Placement));
                    next = next.apply(winner, a).unwrap().state;
                }
                self.follow(&next, winner, left);
            }
            s = play(s, code);
        }
        assert!(matches!(s.phase, Phase::Finished { .. }));
    }
}

pub fn sample() {
    let mut output = BTreeSet::new();
    std::thread::scope(|scope| {
        let jobs = (0..12)
            .map(|i| {
                scope.spawn(move || {
                    let mut examples = Examples::default();
                    for game in include_str!("games.txt").lines().skip(i).step_by(12) {
                        examples.study(game);
                    }
                    examples.hints
                })
            })
            .collect::<Vec<_>>();
        for job in jobs {
            output.extend(job.join().unwrap());
        }
    });
    for (position, limit, action) in output {
        println!("{position} {limit} {action}");
    }
}
