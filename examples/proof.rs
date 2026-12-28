//! Check a claimed win from the Prevention replay using the real rules.
//! Example: cargo run --profile study --example proof -- 50 11 kF4 cC4 cD4
//! Pass --replay PATH first to use a different recording. The first number
//! counts recorded decisions, including manual choices. The bound includes
//! the last supplied placement. A JSON strategy is written to standard output.
//! With --check, play the entire supplied line first, then check both sides
//! for a forced win within the requested number of *further* placements.
//! With --check-side COUNT LIMIT Peach|Sage [MOVES], search only that side
//! using full-width, threat-ordered search at the requested horizon.
//! With --defenses, check every response to the supplied line. Write the
//! verified attacks to stdout and a row for each defense to stderr.
//! Use --sample-attacks LINES to train on proposed placements, then
//! --audit-attacks LINES SAMPLES to verify the resulting attacks.
//! --join-defenses SAMPLES derives parent attacks after all replies are covered.
use quiltfall::{
    analysis::{AttackStudy, winning_action},
    game::{Action, GameState, Kind, Phase, Pos},
};
use std::{collections::BTreeMap, env, io};

#[path = "proof/audit.rs"]
mod audit;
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
    // Recorded triples can be in board order. Piece order has no effect on
    // the choice, but the policy files use sorted IDs as a stable key.
    let group = code.strip_prefix('g').map(|ids| {
        notation(&Action::Graduate {
            pieces: ids
                .split('.')
                .map(|id| id.parse().expect("piece ID"))
                .collect(),
        })
    });
    let code = group.as_deref().unwrap_or(code);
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

// A single escape defeats an entire proof, but the other lines are useful
// for training. Never include the unproved parent in the returned strategy.
fn defenses(s: &GameState, limit: u8, mut report: impl io::Write) -> Policy {
    assert!(matches!(s.phase, Phase::Placement) && limit > 0);
    let attacker = 1 - s.actor();
    let mut policy = Policy::new();
    writeln!(
        report,
        "defense,answer,placements_after_defense,winning_paths"
    )
    .unwrap();
    for a in s.choices() {
        let code = notation(&a);
        let child = s.apply(s.actor(), a).unwrap().state;
        if !can_force(&child, attacker, limit - 1) {
            writeln!(report, "{code},,,").unwrap();
            continue;
        }
        let (d, leaves) = verify(&child, attacker, limit - 1, &mut policy);
        let answer = policy[&key(&child)].2.as_deref().unwrap_or_default();
        writeln!(report, "{code},{answer},{d},{leaves}").unwrap();
    }
    policy
}

fn main() {
    let mut args = env::args().skip(1).peekable();
    let recording = if args.peek().is_some_and(|s| s == "--replay") {
        args.next();
        let path = args.next().expect("recording path");
        Some(std::fs::read_to_string(path).expect("cannot read recording"))
    } else {
        None
    };
    let first = args.next().expect(
        "recorded count, --sample, --sample-defenses, --sample-attacks, --audit-attacks, --join-defenses, --check, --check-side or --defenses",
    );
    if first == "--sample" || first == "--sample-defenses" {
        return formations::sample(first == "--sample-defenses", None);
    }
    if first == "--join-defenses" {
        let path = args.next().expect("path to combined training samples");
        return audit::join(&std::fs::read_to_string(path).expect("cannot read samples"));
    }
    if first == "--sample-attacks" || first == "--audit-attacks" {
        let path = args.next().expect("path to training lines");
        let rows = std::fs::read_to_string(path).expect("cannot read training lines");
        if first == "--audit-attacks" {
            let path = args.next().expect("path to training samples");
            let samples = std::fs::read_to_string(path).expect("cannot read samples");
            return audit::run(&rows, &samples);
        }
        return formations::sample(false, Some(&rows));
    }
    let one_side = first == "--check-side";
    let check = first == "--check" || one_side;
    let replies = first == "--defenses";
    let number: usize = if check || replies {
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
    // A defense consumes the first placement before the solver takes over.
    assert!((1..=21 + u8::from(replies)).contains(&limit));
    let mut moves = recording
        .as_deref()
        .unwrap_or(include_str!("../tests/fixtures/prevention.game"))
        .split_whitespace();
    let mut s = GameState::new(0);
    for _ in 0..number {
        s = play(s, moves.next().expect("beyond the replay"));
    }
    if check || replies {
        let side = if one_side {
            Some(match args.next().as_deref() {
                Some("Peach") => (0, "Peach"),
                Some("Sage") => (1, "Sage"),
                _ => panic!("expected Peach or Sage"),
            })
        } else {
            None
        };
        for code in args {
            s = play(s, &code);
        }
        if let Some((side, name)) = side {
            let wins = AttackStudy::default()
                .can_force(&s, side, limit)
                .expect("search did not complete");
            println!("{name} can force a win within {limit} further placements: {wins}");
            return;
        }
        if replies {
            let policy = defenses(&s, limit, io::stderr().lock());
            serde_json::to_writer(io::stdout().lock(), &policy).unwrap();
            return;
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
    fn recorded_graduations_accept_board_order() {
        let s = "kD5 kE3 kD2 kA4 kC2 kC4 kB5 kC4 kD4 kA5 kB4 kC4 kD4 kD3 kC3 kD2 kC4"
            .split_whitespace()
            .fold(GameState::new(0), play);
        assert_eq!(play(s.clone(), "g7.5.0"), play(s, "g0.5.7"));
    }

    #[test]
    fn partial_proofs_credit_only_refuted_defenses() {
        let before = include_str!("../tests/fixtures/prevention.game")
            .split_whitespace()
            .take(50)
            .fold(GameState::new(0), play);
        let root = ["kF4", "cC3", "cD2"].into_iter().fold(before, play);
        let mut report = vec![];
        let policy = defenses(&root, 6, &mut report);
        let csv = String::from_utf8(report).unwrap();
        assert_eq!(csv.lines().skip(1).count(), root.choices().len());
        assert!(!policy.contains_key(&key(&root)));
        assert!(!policy.contains_key(&key(&play(root.clone(), "cB5"))));
        assert!(csv.lines().any(|r| r == "cB5,,,"));
        let answer = &policy[&key(&play(root, "cE1"))];
        assert_eq!((answer.0, answer.1), (0, 5));
        assert!(answer.2.is_some());
    }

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
        let mut study = AttackStudy::default();
        for limit in [4, 3, 2, 1, 0] {
            for side in [0, 1] {
                assert_eq!(
                    study.can_force(&defense, side, limit),
                    Some(can_force(&defense, side, limit))
                );
            }
        }
        assert_eq!(study.can_force(&defense, 1, 22), None);
        assert_eq!(study.can_force(&defense, 2, 3), None);
    }
}
