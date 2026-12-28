//! Extract candidate attacks for scripts/formations.py. The teacher uses the
//! original search and a separate, full-width solver. A hint never scores a move.
use super::{can_force, key, notation, play};
use quiltfall::{
    analysis::{AttackStudy, search_unassisted, winning_action},
    game::{Action, GameState, Phase},
};
use std::collections::{BTreeSet, HashSet};

const WORKERS: usize = 12;

#[derive(Default)]
struct Examples {
    study: Option<AttackStudy>,
    seen: HashSet<(String, u8, u8)>,
    hints: BTreeSet<(String, u8, String)>,
}

impl Examples {
    fn record(&mut self, s: &GameState, limit: u8, action: &Action) {
        if limit >= 5 && matches!(action, Action::Place { .. }) {
            self.hints.insert((key(s), limit, notation(action)));
        }
    }

    fn attack(&mut self, s: &GameState, left: u8) -> bool {
        let won = match &mut self.study {
            Some(study) => study.attack(s, left),
            None => winning_action(s, left),
        };
        let Some((a, d)) = won else {
            return false;
        };
        let cost = u8::from(matches!(s.phase, Phase::Placement));
        self.record(s, d, &a);
        self.follow(&s.apply(s.actor(), a).unwrap().state, s.actor(), d - cost);
        true
    }

    fn follow(&mut self, s: &GameState, winner: u8, left: u8) {
        if let Phase::Finished { winner: actual, .. } = s.phase {
            assert_eq!(actual, winner, "attack loses to a legal reply");
            return;
        }
        if left < 5 || !self.seen.insert((key(s), winner, left)) {
            return;
        }
        let cost = u8::from(matches!(s.phase, Phase::Placement));
        let actor = s.actor();
        if actor == winner {
            assert!(self.attack(s, left), "unverified attack");
        } else {
            for a in s.choices() {
                self.follow(&s.apply(actor, a).unwrap().state, winner, left - cost);
            }
        }
    }

    // Each row is a placement limit followed by the actions that reached
    // this position. No particular defense or winning reply is supplied.
    fn study_defenses(&mut self, row: &str, worker: usize) {
        let mut parts = row.split_whitespace();
        let limit: u8 = parts.next().unwrap().parse().unwrap();
        assert!((2..=20).contains(&limit));
        let s = parts.fold(GameState::new(0), play);
        assert!(matches!(s.phase, Phase::Placement));
        let winner = 1 - s.actor();
        // A single difficult board can account for most of the work.
        // Spread its legal defenses across workers, then merge the hints.
        for a in s.choices().into_iter().skip(worker).step_by(WORKERS) {
            let child = s.apply(s.actor(), a).unwrap().state;
            if child.actor() == winner {
                self.attack(&child, limit - 1);
            } else if can_force(&child, winner, limit - 1) {
                // The defender still has a graduation to resolve. The attack
                // must work against every legal choice of group or piece.
                self.follow(&child, winner, limit - 1);
            }
        }
    }

    // Each training line proposes a single placement at the end of a
    // replay. The other side still chooses its own defenses throughout.
    fn study_attack(&mut self, row: &str) {
        let mut parts = row.split_whitespace();
        let limit: u8 = parts.next().unwrap().parse().unwrap();
        assert!((7..=19).contains(&limit) && limit % 2 == 1);
        let action = parts.next_back().unwrap();
        let s = parts.fold(GameState::new(0), play);
        assert!(matches!(s.phase, Phase::Placement));
        let child = play(s.clone(), action);
        self.seen.clear();
        // At the largest bound a single defense can lead to millions
        // of unnecessary branches. Search for the shortest continuation
        // under each defense there, as in --defenses. For shorter studies
        // one shared table saves repeating the shallower searches.
        self.study = (limit < 19).then(AttackStudy::default);
        self.follow(&child, s.actor(), limit - 1);
        self.hints.insert((key(&s), limit, action.to_string()));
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

pub fn sample(defenses: bool, attacks: Option<&str>) {
    let mut output = BTreeSet::new();
    std::thread::scope(|scope| {
        let jobs = (0..WORKERS)
            .map(|i| {
                scope.spawn(move || {
                    let mut examples = Examples::default();
                    if let Some(lines) = attacks {
                        for row in lines.lines().skip(i).step_by(WORKERS) {
                            examples.study_attack(row);
                        }
                    } else if defenses {
                        for row in include_str!("defenses.txt").lines() {
                            examples.study_defenses(row, i);
                        }
                    } else {
                        for row in include_str!("games.txt").lines().skip(i).step_by(WORKERS) {
                            examples.study(row);
                        }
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
