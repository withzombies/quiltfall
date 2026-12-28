//! Paired counter-strategy experiments against the strongest sampled agent.
use super::{Board, Random, Weights, choose};
use std::{collections::BTreeMap, fs};

pub fn cycles(folder: &str) {
    let mut tally = BTreeMap::new();
    for worker in 0..16 {
        let data = fs::read(format!("{folder}/{worker:02}.games")).unwrap();
        let mut start = 0;
        for (end, &v) in data.iter().enumerate() {
            if v < 128 {
                continue;
            }
            if v == 130 {
                let mut board = Board::default();
                let mut positions = vec![board];
                for (i, &code) in data[start..end].iter().enumerate() {
                    let actor = (worker + i) % 2;
                    let (next, won) = board.place(actor, code);
                    assert!(!won);
                    board = next;
                    positions.push(board);
                }
                // Require three identical cycles at the end, including whose turn it is.
                let n = positions.len();
                let period = (2..=n / 3)
                    .step_by(2)
                    .find(|&p| positions[n - 3 * p..n - p] == positions[n - 2 * p..])
                    .unwrap_or(0);
                *tally.entry(period).or_insert(0) += 1;
            }
            start = end + 1;
        }
    }
    println!("{folder} final repeating period in placements (0 = undetected) {tally:?}");
}

pub(super) fn placements(b: Board, actor: usize) -> impl Iterator<Item = u8> {
    let empty = b.empty() as u128;
    let mut mask = if b.0[actor].kitten() { empty } else { 0 };
    if b.0[actor].adult() {
        mask |= empty << 64;
    }
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let code = mask.trailing_zeros() as u8;
        mask &= mask - 1;
        Some(code)
    })
}

pub(super) fn can_win(b: Board, actor: usize) -> bool {
    let us = b.0[actor];
    if us.grown < 3 || us.cats.count_ones() < 2 {
        return false;
    }
    us.threats(b.empty()) != 0 || placements(b, actor).any(|a| b.place(actor, a).1)
}

pub(super) fn defend(
    board: Board,
    actor: usize,
    rng: &mut Random,
    w: &Weights,
    mode: usize,
) -> (Board, bool) {
    if mode == 0 {
        let (_, b, won) = choose(board, actor, rng, 0, Some(w));
        return (b, won);
    }
    let mut actions = placements(board, actor).collect::<Vec<_>>();
    let mut best = None;
    let mut high = i32::MIN;
    let n = if mode <= 2 { 6 } else { actions.len() };
    if mode <= 2 {
        let spots = board.0[actor].threats(board.empty());
        if spots != 0 {
            return board.place(actor, 64 + spots.trailing_zeros() as u8);
        }
    }
    for _ in 0..n {
        let i = rng.pick(actions.len());
        let action = actions.swap_remove(i);
        let (b, win) = board.place(actor, action);
        if win {
            return (b, true);
        }
        let f = b.features(1 - actor).map(i32::from);
        let mut score = (1 - 2 * actor as i32) * f.iter().zip(w).map(|(a, b)| a * b).sum::<i32>();
        if mode == 5 {
            score += 1200 * b.0[actor].threats(b.empty()).count_ones() as i32;
        }
        // Only examine replies for candidates that can still improve our choice.
        if score <= high {
            continue;
        }
        let danger = match mode {
            1 => false,
            2 | 3 => b.0[1 - actor].threats(b.empty()) != 0,
            _ => can_win(b, 1 - actor),
        };
        if danger {
            score -= 50000;
        }
        if score > high {
            high = score;
            best = Some(b);
        }
    }
    (best.unwrap(), false)
}

pub fn run(pairs: usize, weights: Weights) {
    let jobs = (0..6)
        .map(|mode| {
            std::thread::spawn(move || {
                let mut wins = [0; 2];
                let mut lengths = Vec::new();
                let mut caps = 0;
                for seed in 0..pairs as u64 {
                    for (seat, win_count) in wins.iter_mut().enumerate() {
                        let mut b = Board::default();
                        let mut opening = Random(seed + 73000000);
                        let mut players = [Random(seed + 74000000), Random(seed + 75000000)];
                        for i in 0..300 {
                            let actor = i % 2;
                            let (next, won) = if i < 6 {
                                let (_, b, w) = choose(b, actor, &mut opening, 0, None);
                                (b, w)
                            } else if actor == seat {
                                defend(b, actor, &mut players[0], &weights, mode)
                            } else {
                                defend(b, actor, &mut players[1], &weights, 0)
                            };
                            b = next;
                            if won {
                                *win_count += usize::from(actor == seat);
                                lengths.push(i + 1);
                                break;
                            }
                            if i == 299 {
                                caps += 1;
                            }
                        }
                    }
                }
                lengths.sort_unstable();
                println!(
                    "mode {mode}: wins by seat {wins:?}, capped {caps}, median/p95/max {}/{}/{}",
                    lengths[lengths.len() / 2],
                    lengths[lengths.len() * 95 / 100],
                    lengths.last().unwrap()
                );
            })
        })
        .collect::<Vec<_>>();
    for job in jobs {
        job.join().unwrap();
    }
}

// Independent late-stage test set. Match the same six random opening moves
// and both seats for each variant. No forced opening beyond the first six.
pub fn full_board(pairs: usize, enrich: bool) {
    let weights: Weights =
        serde_json::from_str(&fs::read_to_string("target/improved-100000000/champ.json").unwrap())
            .unwrap();
    let output = format!("target/exhaustive-{pairs}");
    if !enrich {
        fs::create_dir_all(&output).unwrap();
        fs::write(format!("{output}/features.txt"), super::FEATURES.join(" ")).unwrap();
    }
    let jobs = (0..16)
        .map(|worker| {
            let output = output.clone();
            std::thread::spawn(move || {
                let mut rows = super::rescore::Rows::new(&output, worker, enrich);
                let mut counts = [[0usize; 301]; 4];
                let mut wins = [[0usize; 2]; 4];
                let mut repeated = [0usize; 4];
                for i in (worker..pairs).step_by(16) {
                    let mode = i % 4;
                    let opponent = [3, 4, 4, 5][mode];
                    let challenger = [3, 4, 5, 5][mode];
                    for (seat, win_count) in wins[mode].iter_mut().enumerate() {
                        let mut history = [Board::default(); 300];
                        let mut board = Board::default();
                        let mut opening = Random(87123456 + i as u64);
                        let mut rng = [Random(89345677 + i as u64), Random(90556676 + i as u64)];
                        for n in 0..300 {
                            history[n] = board;
                            let actor = n % 2;
                            let (next, win) = if n < 6 {
                                let (_, b, w) = choose(board, actor, &mut opening, 0, None);
                                (b, w)
                            } else {
                                let other = usize::from(actor != seat);
                                defend(
                                    board,
                                    actor,
                                    &mut rng[other],
                                    &weights,
                                    if other == 0 { challenger } else { opponent },
                                )
                            };
                            board = next;
                            if win {
                                counts[mode][n + 1] += 1;
                                *win_count += usize::from(actor == seat);
                                let stage = i / 40 % 4;
                                let begin = stage * (n + 1) / 4;
                                let j = begin + opening.pick((stage + 1) * (n + 1) / 4 - begin);
                                rows.write(
                                    [(i / 4 % 10) as u8, mode as u8, stage as u8, 1 - actor as u8],
                                    history[j],
                                    j % 2,
                                );
                                break;
                            }
                            if n == 299 {
                                counts[mode][0] += 1;
                                if history[294..298] == history[296..300] {
                                    repeated[mode] += 1;
                                }
                            }
                        }
                    }
                }
                rows.finish();
                (counts, wins, repeated)
            })
        })
        .collect::<Vec<_>>();
    let mut counts = [[0usize; 301]; 4];
    let mut wins = [[0usize; 2]; 4];
    let mut repeated = [0usize; 4];
    for job in jobs {
        let (c, w, r) = job.join().unwrap();
        for mode in 0..4 {
            for (dst, src) in counts[mode].iter_mut().zip(c[mode]) {
                *dst += src;
            }
            for seat in 0..2 {
                wins[mode][seat] += w[mode][seat];
            }
            repeated[mode] += r[mode];
        }
    }
    for (mode, lengths) in counts.iter().enumerate() {
        let total = lengths[1..].iter().sum::<usize>();
        let start = lengths.iter().skip(1).step_by(2).sum::<usize>();
        let q = |percent: usize| {
            let mut sum = 0;
            (1..=300)
                .find(|&i| {
                    sum += lengths[i];
                    sum * 100 >= total * percent
                })
                .unwrap()
        };
        println!(
            "mode {mode} completed {total} starter {start} challenger {:?} cap {} period2 {} median {} p95 {} p99 {} max {} over60 {}",
            wins[mode],
            lengths[0],
            repeated[mode],
            q(50),
            q(95),
            q(99),
            q(100),
            lengths[61..].iter().sum::<usize>()
        );
    }
}
