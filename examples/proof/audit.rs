//! Replay the attacks proposed by --sample-attacks through GameState. Only
//! the attacker can use a hint. Every leaf must be a win in the full rules.
use super::{key, play};
use quiltfall::{
    analysis::AttackStudy,
    game::{GameState, Kind, Phase},
};
use std::collections::HashMap;

type Hints<'a> = HashMap<&'a str, Vec<(u8, &'a str)>>;
type Result = (u8, u64);

// Reuse completed subtrees only between placement decisions, retaining
// the turn, identities, reserves and squares. A graduation needs its own
// list of eligible pieces and is always replayed.
fn placement(s: &GameState) -> [u8; 17] {
    let mut index = [0; 17];
    index[0] = s.turn;
    for (n, p) in index[1..].iter_mut().zip(&s.pieces) {
        *n = p.pos.map_or(0, |at| (1 + at.x + 6 * at.y) as u8) + 37 * u8::from(p.kind == Kind::Cat);
    }
    index
}

struct Replay<'a> {
    hints: &'a Hints<'a>,
    winner: u8,
    short: AttackStudy,
    verified: HashMap<[u8; 17], Result>,
}

impl Replay<'_> {
    fn check(&mut self, s: &GameState, left: u8) -> Option<Result> {
        match s.phase {
            Phase::Finished { winner, .. } => return (winner == self.winner).then_some((0, 1)),
            Phase::Graduation { .. } => return self.choices(s, left, 0),
            Phase::Placement if left == 0 => return None,
            Phase::Placement => {}
        }
        let board = placement(s);
        if let Some(&result) = self.verified.get(&board)
            && result.0 <= left
        {
            return Some(result);
        }
        let result = if s.actor() != self.winner {
            self.choices(s, left, 1)?
        } else if let Some((a, n)) = self.short.attack(s, left.min(3)) {
            // Short finishes aren't stored in the sample. Check the
            // proposed move against every reply in the same way.
            let t = s.apply(s.actor(), a).unwrap();
            let (d, paths) = self.check(&t.state, n - 1)?;
            (d + 1, paths)
        } else {
            let suggestions = self.hints.get(key(s).as_str())?;
            suggestions.iter().find_map(|&(n, a)| {
                let t = play(s.clone(), a);
                let (d, paths) = self.check(&t, left.min(n) - 1)?;
                Some((d + 1, paths))
            })?
        };
        self.verified.insert(board, result);
        Some(result)
    }

    fn choices(&mut self, s: &GameState, left: u8, cost: u8) -> Option<Result> {
        let mut longest = 0;
        let mut paths = 0;
        for action in s.choices() {
            let t = s.apply(s.actor(), action).unwrap();
            let proof = self.check(&t.state, left - cost);
            if s.actor() == self.winner {
                // The attacker may select a single winning graduation.
                if proof.is_some() {
                    return proof;
                }
            } else {
                let (n, k) = proof?;
                longest = longest.max(n + cost);
                paths += k;
            }
        }
        (paths > 0).then_some((longest, paths))
    }
}

fn parse(samples: &str) -> Hints<'_> {
    let mut hints = Hints::new();
    for row in samples.lines() {
        let mut parts = row.split_whitespace();
        let k = parts.next().unwrap();
        let n = parts.next().unwrap().parse().unwrap();
        let a = parts.next().unwrap();
        assert!((5..=21).contains(&n) && n % 2 == 1 && (a.starts_with('k') || a.starts_with('c')));
        hints.entry(k).or_default().push((n, a));
    }
    hints
}

// A defense study deliberately omits the parent. Other studies may have
// supplied the missing replies since then. Only propose the parent once a
// fresh replay has covered all the defender's placements and graduations.
pub fn join(samples: &str) {
    let hints = parse(samples);
    for row in include_str!("defenses.txt").lines() {
        let mut fields = row.split_whitespace();
        fields.next().unwrap();
        let attack = fields.next_back().unwrap();
        let s = fields.fold(GameState::new(0), play);
        assert!(matches!(s.phase, Phase::Placement));
        let child = play(s.clone(), attack);
        let mut replay = Replay {
            winner: s.actor(),
            hints: &hints,
            short: AttackStudy::default(),
            verified: HashMap::new(),
        };
        if let Some((d, _)) = replay.check(&child, 20)
            && d >= 4
        {
            println!("{} {} {attack}", key(&s), d + 1);
        }
    }
}

pub fn run(lines: &str, samples: &str) {
    let hints = parse(samples);
    println!("setup,defense,answer,placements_after_defense,legal_replies,winning_paths");
    for row in lines.lines() {
        let mut fields = row.split_whitespace();
        let limit: u8 = fields.next().unwrap().parse().unwrap();
        // A parent may have one attack and one defense before we
        // reach the longest stored continuation. Replay both explicitly.
        assert!((7..=21).contains(&limit));
        let attack = fields.next_back().unwrap();
        let defense = fields.next_back().unwrap();
        let root = fields.fold(GameState::new(0), play);
        let s = play(root.clone(), defense);
        assert!(matches!(s.phase, Phase::Placement));
        let child = play(s.clone(), attack);
        let mut replay = Replay {
            winner: s.actor(),
            hints: &hints,
            short: AttackStudy::default(),
            verified: HashMap::new(),
        };
        let (d, paths) = replay
            .check(&child, limit - 1)
            .unwrap_or_else(|| panic!("Unverified attack: {row}"));
        println!(
            "{},{defense},{attack},{},{},{paths}",
            root.move_count,
            d + 1,
            child.choices().len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_hints_do_not_certify_a_long_win() {
        let s = include_str!("../../tests/fixtures/replies.game")
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .take(24)
            .fold(GameState::new(0), play);
        let mut replay = Replay {
            winner: 1,
            hints: &Hints::new(),
            short: AttackStudy::default(),
            verified: HashMap::new(),
        };
        assert_eq!(replay.check(&s, 14), None);
    }
}
