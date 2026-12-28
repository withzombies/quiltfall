//! Short paired continuations of the published Prevention replay.
use super::{
    Board, Random, convert,
    defense::can_win,
    styles::{STYLES, Style, WEIGHTS, choose_style},
};
use quiltfall::game::{Action, GameState, Kind, Phase};
use std::collections::HashSet;

const CASES: [(usize, &str); 6] = [
    (34, "kE3 kD3 cD3 kC4"),
    (41, "kC5 cC5 cD3 cD5"),
    (42, "cC4 cD3 cB6 cB2"),
    (45, "cC4 cD4"),
    (51, "kE3 kF4 kC6"),
    (53, "cD4 kD4 cD3 cE5"),
];

pub(super) fn place(code: &str) -> Action {
    let [k, x, y] = *code.as_bytes() else {
        panic!("invalid code")
    };
    Action::Place {
        kind: match k {
            b'c' => Kind::Cat,
            b'k' => Kind::Kitten,
            _ => panic!("invalid kind"),
        },
        x: (x - b'A') as i8,
        y: (y - b'1') as i8,
    }
}

pub(super) fn before(n: usize) -> GameState {
    // Move 53 is a conditional branch. The recorded 51–52 were kE3 cA3,
    // where D4 is occupied. The proposed line is kF4 cC4.
    let (count, branch) = if n == 53 {
        (50, "kF4 cC4")
    } else {
        (n - 1, "")
    };
    include_str!("../../tests/fixtures/prevention.game")
        .split_whitespace()
        .take(count)
        .chain(branch.split_whitespace())
        .fold(GameState::new(0), |s, k| {
            s.apply(s.actor(), place(k)).unwrap().state
        })
}

// Account for every manual selection, and verify the simulator's choice
// against the authoritative rules before following this continuation.
pub(super) fn resolve(s: GameState, b: Board, won: bool) -> Option<GameState> {
    if matches!(s.phase, Phase::Graduation { .. }) {
        return s
            .choices()
            .into_iter()
            .find_map(|a| resolve(s.apply(s.actor(), a).unwrap().state, b, won));
    }
    (convert(&s) == b && matches!(s.phase, Phase::Finished { .. }) == won).then_some(s)
}

#[derive(Default)]
struct Counts {
    unique: HashSet<[u8; 8]>,
    enemy_grew: [usize; 3],
    us_grew: usize,
    enemy_threat: usize,
    us_threat: usize,
    kept: usize,
    wins: [usize; 2],
    kept_pair: [usize; 4],
    kept_individual: [usize; 2],
    no_cat: [usize; 3],
    pool_next: usize,
}

fn trial(mut s: GameState, styles: [Style; 2], seed: u64, c: &mut Counts, keep_cats: bool) {
    // In both move 45 branches these are Sage's original C5 and D5 cats.
    let track = s.move_count == 45;
    let [left, right] = [8, 12];
    let them = s.turn as usize;
    let us = 1 - them;
    let initial = convert(&s);
    // Track original adults continuously. An ejected and later replayed
    // cat no longer counts as being kept out of its owner's pool.
    let mut held = std::array::from_fn::<_, 16, _>(|i| {
        let p = &s.pieces[i];
        p.owner as usize == them && p.kind == Kind::Cat && p.pos.is_some()
    });
    if track {
        assert!(held[left] && held[right]);
    }
    let mut line = [0; 8];
    let mut board = initial;
    let mut finished = false;
    let mut threat = [false; 2];
    let mut empty = false;
    for (j, slot) in line.iter_mut().enumerate() {
        if !finished {
            let actor = s.turn as usize;
            // Fresh streams per ply prevent a different number of legal
            // actions in one branch from shifting the later random draws.
            let mut rng = Random(seed + 1_000_000 * j as u64);
            let (code, next, won) = choose_style(
                board,
                actor,
                styles[j % 2],
                &mut rng,
                &WEIGHTS,
                keep_cats && actor == us,
            );
            let a = Action::Place {
                kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
                x: (code % 8) as i8 - 1,
                y: ((code & 63) / 8) as i8 - 1,
            };
            s = resolve(s.apply(s.actor(), a).unwrap().state, next, won).unwrap();
            for (keep, p) in held.iter_mut().zip(&s.pieces) {
                *keep &= p.pos.is_some();
            }
            *slot = code;
            board = next;
            if won {
                finished = true;
                c.wins[j % 2] += 1;
            } else if j < 4 {
                threat[j % 2] |= can_win(board, actor);
            }
        }
        // Count actual turns that start with no playable adult. An early
        // end can never create extra empty turns in a short continuation.
        if j % 2 == 0 && !finished {
            empty |= !board.0[us].adult();
            if j == 0 {
                c.pool_next += board.0[us].grown as usize - board.0[us].cats.count_ones() as usize;
            }
        }
        if let Some(k) = [0, 3, 7].iter().position(|&i| i == j) {
            c.no_cat[k] += usize::from(empty);
        }
        if track && let Some(k) = [0, 1, 3, 7].iter().position(|&i| i == j) {
            c.kept_pair[k] += usize::from(held[left] && held[right]);
        }
        if let Some(k) = [0, 3, 7].iter().position(|&i| i == j) {
            c.enemy_grew[k] += usize::from(board.0[them].grown > initial.0[them].grown);
        }
    }
    if track {
        c.kept_individual[0] += usize::from(held[left]);
        c.kept_individual[1] += usize::from(held[right]);
    }
    c.unique.insert(line);
    c.us_grew += usize::from(board.0[us].grown > initial.0[us].grown);
    c.enemy_threat += usize::from(threat[0]);
    c.us_threat += usize::from(threat[1]);
    c.kept += held.iter().filter(|v| **v).count();
}

// Each style pairing gets exactly the same number of tie-breaking seeds.
// The sample weights policies equally, not individual continuations.
pub fn run(count: usize, keep_cats: bool) {
    assert!(count > 0 && count < 1_000_000);
    let mut cases = Vec::new();
    for (n, alternatives) in CASES {
        if keep_cats && n != 45 {
            continue;
        }
        let s = before(n);
        if n == 45 {
            for (i, x) in [(8, 2), (12, 3)] {
                assert_eq!(s.pieces[i].pos, Some(quiltfall::game::Pos { x, y: 4 }));
            }
        }
        for key in alternatives.split_whitespace() {
            let next = s.apply(s.actor(), place(key)).unwrap().state;
            assert!(matches!(next.phase, Phase::Placement));
            cases.push((n, key, next));
        }
    }
    println!(
        "move,choice,responder,mover,n,lines,grow1,grow4,grow8,own_grow8,threat4,own_threat4,kept8,responder_win8,mover_win8,pair1,pair2,pair4,pair8,c5_kept8,d5_kept8,no_cat_next,no_cat4,no_cat8,pool_next"
    );
    std::thread::scope(|scope| {
        let jobs = STYLES.map(|reply| {
            let cases = &cases;
            scope.spawn(move || {
                let mut report = String::new();
                for (n, key, s) in cases {
                    for style in STYLES {
                        let mut c = Counts::default();
                        for seed in 0..count {
                            trial(s.clone(), [reply, style], 86753090 + seed as u64, &mut c, keep_cats);
                        }
                        let [a, b, d] = c.enemy_grew;
                        let [r, w] = c.wins;
                        let [u, v, t] = c.no_cat;
                        let pair = if *n == 45 {
                            let [p1, p2, p4, p8] = c.kept_pair;
                            let [l, h] = c.kept_individual;
                            format!("{p1},{p2},{p4},{p8},{l},{h}")
                        } else {
                            ",,,,,".into()
                        };
                        report.push_str(&format!(
                            "{n},{key},{reply:?},{style:?},{count},{},{a},{b},{d},{},{},{},{},{r},{w},{pair},{u},{v},{t},{}\n",
                            c.unique.len(), c.us_grew, c.enemy_threat, c.us_threat, c.kept, c.pool_next
                        ));
                    }
                }
                report
            })
        });
        for job in jobs {
            print!("{}", job.join().unwrap())
        }
    });
}
