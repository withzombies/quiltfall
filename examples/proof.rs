//! Check a claimed win from the Prevention replay using the real rules.
//! Example: cargo run --profile study --example proof -- 50 11 kF4 cC4 cD4
//! The first argument counts recorded placements. The second includes the
//! last supplied placement. A JSON strategy is written to standard output.
//! With --check, play the entire supplied line first, then check both sides
//! for a forced win within the requested number of *further* placements.
use quiltfall::{
    analysis::winning_action,
    game::{Action, GameState, Kind, Phase, Pos},
};
use std::{collections::BTreeMap, env, io};

#[path = "proof/formations.rs"]
mod formations;

type Policy = BTreeMap<String, (u8, u8, Option<String>)>;

fn piece(kind: Kind) -> char {
    match kind {
        Kind::Kitten => 'k',
        Kind::Cat => 'c',
    }
}
fn square(p: Pos) -> String {
    format!("{}{}", (b'A' + p.x as u8) as char, 1 + p.y)
}

fn notation(a: &Action) -> String {
    match a {
        Action::Place { kind, x, y } => format!("{}{}", piece(*kind), square(Pos { x: *x, y: *y })),
        Action::Graduate { pieces } => {
            let mut ids = pieces.clone();
            ids.sort_unstable();
            format!(
                "g{}",
                ids.iter().map(u8::to_string).collect::<Vec<_>>().join(".")
            )
        }
        Action::Resign => unreachable!(),
    }
}
fn play(s: GameState, code: &str) -> GameState {
    let a = s
        .choices()
        .into_iter()
        .find(|a| notation(a) == code)
        .unwrap_or_else(|| panic!("Illegal choice {code} after {} placements", s.move_count));
    s.apply(s.actor(), a).unwrap().state
}

// Piece IDs matter when choosing a graduation. With the ordinary rules the
// remaining options are determined by the layout, phase, placer and chooser.
fn key(s: &GameState) -> String {
    let phase = if matches!(s.phase, Phase::Placement) {
        'p'
    } else {
        'g'
    };
    let mut result = format!("{}{}{phase}", s.turn, s.actor());
    for p in &s.pieces {
        result.push(piece(p.kind));
        if let Some(pos) = p.pos {
            result.push_str(&square(pos));
        }
    }
    result
}

fn verify(s: &GameState, winner: u8, left: u8, policy: &mut Policy) -> (u8, u64) {
    if let Phase::Finished { winner: actual, .. } = s.phase {
        assert_eq!(actual, winner);
        return (0, 1);
    }
    let cost = u8::from(matches!(s.phase, Phase::Placement));
    assert!(left >= cost, "No finish within the claimed horizon");
    let actor = s.actor();
    let (d, leaves, choice) = if actor == winner {
        // The compact solver proposes a single action. The proof only
        // succeeds if replay through the full rules reaches a real win.
        let (choice, d) = winning_action(s, left).expect("No winning continuation");
        let t = s.apply(actor, choice.clone()).unwrap();
        let (n, count) = verify(&t.state, winner, d - cost, policy);
        (n + cost, count, Some(notation(&choice)))
    } else {
        let mut longest = 0;
        let mut leaves = 0;
        for a in s.choices() {
            let t = s.apply(actor, a).unwrap();
            let (n, count) = verify(&t.state, winner, left - cost, policy);
            longest = longest.max(n + cost);
            leaves += count;
        }
        assert_ne!(leaves, 0);
        (longest, leaves, None)
    };
    let k = key(s);
    if let Some((known, horizon, _)) = policy.get(&k) {
        assert_eq!(*known, winner);
        if *horizon <= d {
            return (d, leaves);
        }
    }
    policy.insert(k, (winner, d, choice));
    (d, leaves)
}

// At the attacker's next placement, the independent full-width solver can
// take over. Until then, the defender chooses the placement and each player
// chooses their own graduation. These decisions can have different owners.
fn can_force(s: &GameState, winner: u8, left: u8) -> bool {
    if let Phase::Finished { winner: actual, .. } = s.phase {
        return actual == winner;
    }
    let cost = u8::from(matches!(s.phase, Phase::Placement));
    if left < cost {
        return false;
    }
    let attack = winner == s.actor();
    if cost == 1 && attack {
        return winning_action(s, left).is_some();
    }
    for a in s.choices() {
        let next = s.apply(s.actor(), a).unwrap().state;
        if can_force(&next, winner, left - cost) == attack {
            return attack;
        }
    }
    !attack
}

fn main() {
    let mut args = env::args().skip(1);
    let first = args.next().expect("recorded count, --sample or --check");
    if first == "--sample" {
        return formations::sample();
    }
    let check = first == "--check";
    let number: usize = if check {
        args.next().expect("recorded move count")
    } else {
        first
    }
    .parse()
    .unwrap();
    let limit: u8 = args
        .next()
        .expect("claimed placement bound")
        .parse()
        .unwrap();
    assert!((1..=16).contains(&limit));
    let mut moves = include_str!("../tests/fixtures/prevention.game").split_whitespace();
    let mut s = GameState::new(0);
    for _ in 0..number {
        s = play(s, moves.next().expect("beyond the replay"));
    }
    if check {
        for code in args {
            s = play(s, &code);
        }
        for (side, name) in [(0, "Peach"), (1, "Sage")] {
            let wins = can_force(&s, side, limit);
            println!("{name} can force a win within {limit} further placements: {wins}");
        }
        return;
    }
    let mut line = args.collect::<Vec<_>>();
    let last = line.pop().expect("supply at least one placement");
    for code in line {
        s = play(s, &code);
    }
    assert!(matches!(s.phase, Phase::Placement));
    let actor = s.actor();
    let root = key(&s);
    let child = play(s, &last);
    let mut policy = Policy::new();
    let (d, leaves) = verify(&child, actor, limit - 1, &mut policy);
    policy.insert(root, (actor, d + 1, Some(last.clone())));
    eprintln!(
        "Verified {last} within {} placements, {} initial defenses, {leaves} endings, {} distinct positions",
        d + 1,
        child.choices().len(),
        policy.len()
    );
    serde_json::to_writer(io::stdout().lock(), &policy).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_counts_placements_and_changes_sides_after_the_reply() {
        let before = include_str!("../tests/fixtures/prevention.game")
            .split_whitespace()
            .take(50)
            .fold(GameState::new(0), play);
        let after = play(before, "kE3");
        assert!(!can_force(&after, 0, 3));
        assert!(!can_force(&after, 1, 2));
        assert!(can_force(&after, 1, 3));
        let defense = play(after, "cC4");
        assert!(!can_force(&defense, 1, 1));
        assert!(can_force(&defense, 1, 2));
    }
}
