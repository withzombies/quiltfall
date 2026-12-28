//! Match two pushes of the same opposing piece, keeping every other piece put.
//! A2 and C2 are the reference frame. Reflect and rotate into all four corners.
use super::{
    Board, Random, Weights, choose,
    defense::can_win,
    styles::{STYLES, Style, WEIGHTS, personality},
};
use quiltfall::analysis::layout;

fn pattern(n: usize) -> [u8; 6] {
    [(0, 1), (2, 1), (3, 2), (1, 0), (3, 1), (1, 1)].map(|(mut x, mut y)| {
        if n & 1 != 0 {
            std::mem::swap(&mut x, &mut y);
        }
        if n & 2 != 0 {
            x = 5 - x;
        }
        if n & 4 != 0 {
            y = 5 - y;
        }
        x + 8 * y + 9
    })
}
fn compare(b: Board, us: usize, p: [u8; 6]) -> Option<(usize, [Board; 2])> {
    let [anchor, source, corner, dead, row, live] = p;
    let foe = b.0[1 - us];
    let pair = (1 << anchor) | (1 << source);
    if foe.all & pair != pair {
        return None;
    }
    let kind = (foe.cats & pair).count_ones() as usize;
    let cat = b.0[us].adult();
    if !cat && foe.cats & (1 << source) != 0 {
        return None;
    }
    let free = (1 << corner) | (1 << row) | (1 << dead) | (1 << live);
    if b.empty() & free != free {
        return None;
    }
    let mut boards = [b; 2];
    for (i, (place, to)) in [(corner, dead), (row, live)].into_iter().enumerate() {
        let (next, won) = b.place(us, place + if cat { 64 } else { 0 });
        let mut expected = b;
        expected.0[us].all |= 1 << place;
        if cat {
            expected.0[us].cats |= 1 << place;
        }
        expected.0[1 - us].all ^= (1 << source) | (1 << to);
        if foe.cats & (1 << source) != 0 {
            expected.0[1 - us].cats ^= (1 << source) | (1 << to);
        }
        if won || expected != next {
            return None;
        }
        boards[i] = next;
    }
    Some((kind, boards))
}

fn count(b: Board, us: usize, w: &Weights, seed: u64) -> [usize; 5] {
    let foe = 1 - us;
    let values = layout::inputs(
        b.features(foe),
        b.0.map(|a| (a.all, a.cats, [a.kitten(), a.adult()])),
    );
    let mut sums = [
        usize::from(values[14] != 0),
        usize::from(values[12] != 0),
        0,
        0,
        0,
    ];
    for style in STYLES {
        let mut state = b;
        for (j, policy) in [style, Style::Prevention, style, Style::Prevention]
            .into_iter()
            .enumerate()
        {
            let side = foe ^ (j % 2);
            let mut rng = Random(seed + j as u64 * 1_000_000_000);
            let (_, next, win) = personality(state, side, policy, &mut rng, w);
            state = next;
            if j == 0 {
                sums[2] += usize::from(next.0[foe].grown > b.0[foe].grown);
            }
            if win {
                sums[4] += usize::from(side == foe);
                break;
            }
        }
        sums[3] += usize::from(state.0[foe].grown > b.0[foe].grown);
    }
    sums
}

pub fn run(per_worker: usize) {
    let w = WEIGHTS;
    let patterns: [_; 8] = std::array::from_fn(pattern);
    let mut jobs = Vec::new();
    for worker in 0..16 {
        jobs.push(std::thread::spawn(move || {
            let mut tally = [[0usize; 11]; 3];
            for i in 0..200_000 {
                if tally.iter().all(|row| row[0] >= per_worker) {
                    break;
                }
                let seed = 960_001_000 + worker + 16 * i;
                let mut rng = Random(seed);
                let mut board = Board::default();
                'game: for step in 0..80 {
                    let us = step % 2;
                    for p in patterns {
                        if let Some((kind, boards)) = compare(board, us, p)
                            && tally[kind][0] < per_worker
                            && !can_win(board, us)
                        {
                            tally[kind][0] += 1;
                            for (k, b) in boards.into_iter().enumerate() {
                                for (j, value) in count(b, us, &w, seed).into_iter().enumerate() {
                                    tally[kind][1 + 5 * k + j] += value;
                                }
                            }
                            break 'game;
                        }
                    }
                    let (_, b, won) = choose(board, us, &mut rng, 0, Some(&w));
                    if won {
                        break;
                    }
                    board = b;
                }
            }
            tally
        }));
    }
    let mut all = [[0usize; 11]; 3];
    for job in jobs {
        for (total, n) in all
            .iter_mut()
            .flatten()
            .zip(job.join().unwrap().into_iter().flatten())
        {
            *total += n;
        }
    }
    println!(
        "adults,positions,corner_win,corner_gain,corner_grew1,corner_grew4,corner_won4,row_win,row_gain,row_grew1,row_grew4,row_won4"
    );
    for (kind, row) in all.iter().enumerate() {
        println!(
            "{kind},{}",
            row.iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        );
    }
}
