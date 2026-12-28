//! Play out the recorded move and both unrefuted alternatives at move 51.
//! Keep each pair of policies and its tie-breaking seeds together. Many
//! seeds give identical games, so report the number of distinct lines too.
use super::{
    Random, convert,
    positions::{before, place},
    strategy::{Pick, Strategy},
    styles::{STYLES, Style, WEIGHTS, personality},
};
use quiltfall::game::{Action, GameState, Kind, Phase};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex, OnceLock},
};

type Memo = Mutex<HashMap<Vec<u8>, Arc<OnceLock<Pick>>>>;

fn name(style: Option<Style>) -> String {
    style.map_or_else(|| "Engine".to_owned(), |s| format!("{s:?}"))
}

fn run_line(
    mut s: GameState,
    sides: [Option<Style>; 2],
    seed: u64,
    memo: &Memo,
) -> (Option<u8>, Vec<u8>) {
    let mut line = Vec::new();
    let mut seen = HashSet::new();
    let mut strategy = Strategy::default();
    loop {
        if let Phase::Finished { winner, .. } = s.phase {
            return (Some(winner), line);
        }
        if s.move_count >= 200 {
            return (None, line);
        }
        let actor = s.actor();
        let side = usize::from(actor);
        let action = if let Some(style) = sides[side] {
            strategy.opponent_moves(&s);
            if matches!(s.phase, Phase::Graduation { .. }) {
                s.choices().swap_remove(0)
            } else {
                // Keep random streams aligned even when the two continuations
                // offer different numbers of legal moves and graduations.
                let mut rng = Random(86_753_090 + seed + 1_000_000 * u64::from(s.move_count - 51));
                let code = personality(convert(&s), side, style, &mut rng, &WEIGHTS).0;
                Action::Place {
                    kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
                    x: (code % 8) as i8 - 1,
                    y: ((code & 63) / 8) as i8 - 1,
                }
            }
        } else {
            // The engine is deterministic. Share identical searches, including
            // the identities of all pieces and any pending manual choices.
            let key = serde_json::to_vec(&(s.turn, &s.phase, &s.pieces)).unwrap();
            if sides == [None, None] && !strategy.active() && !seen.insert(key.clone()) {
                return (None, line);
            }
            let entry = memo.lock().unwrap().entry(key).or_default().clone();
            strategy.choose(&s, entry.get_or_init(|| Pick::search(&s)))
        };
        serde_json::to_writer(&mut line, &action).unwrap();
        s = s.apply(actor, action).unwrap().state;
    }
}

pub fn run(n: usize) {
    assert!(n > 0 && n < 1_000_000);
    let memo = Memo::default();
    let root = before(51);
    println!("choice,peach,sage,trials,peach_wins,sage_wins,unfinished,unique_lines");
    let players = STYLES.map(Some);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = players
            .into_iter()
            .chain([None])
            .map(|peach| {
                let memo = &memo;
                let root = &root;
                scope.spawn(move || {
                    let mut rows = String::new();
                    for sage in players.into_iter().chain([None]) {
                        let count = if peach.is_none() && sage.is_none() {
                            1
                        } else {
                            n
                        };
                        for code in ["kE3", "kF4", "kC6"] {
                            let start = root.apply(0, place(code)).unwrap().state;
                            let mut outcomes = [0; 3];
                            let mut lines = HashSet::new();
                            for seed in 0..count {
                                let (winner, line) =
                                    run_line(start.clone(), [peach, sage], seed as u64, memo);
                                outcomes[usize::from(winner.unwrap_or(2))] += 1;
                                lines.insert(line);
                            }
                            let [won, lost, cap] = outcomes;
                            rows.push_str(&format!(
                                "{code},{},{},{count},{won},{lost},{cap},{}\n",
                                name(peach),
                                name(sage),
                                lines.len()
                            ));
                        }
                    }
                    rows
                })
            })
            .collect();
        for job in jobs {
            print!("{}", job.join().unwrap());
        }
    });
}
