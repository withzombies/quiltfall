//! Matched alternatives from sampled, reachable positions. Hold the starting
//! board fixed, compare the top scoring action satisfying each condition.
use super::{
    Board, Random, Weights, choose,
    defense::{can_win, defend, placements},
    styles::{WEIGHTS, growth, score},
};

fn alternatives(
    b: Board,
    actor: usize,
    w: &Weights,
    cat_test: bool,
) -> [Option<(Board, Board)>; 2] {
    let enemy = 1 - actor;
    let foe = b.0[enemy];
    let mut best = [None; 3];
    let mut scores = [i32::MIN; 3];
    for a in placements(b, actor) {
        let (next, win) = b.place(actor, a);
        if win {
            return [None; 2];
        }
        let us = next.0[actor];
        let them = next.0[enemy];
        let class = if cat_test {
            // Hold piece kind, own material and both kitten layouts fixed.
            if a < 64
                || us.grown != b.0[actor].grown
                || them.grown != 4
                || us.all ^ us.cats != b.0[actor].all ^ b.0[actor].cats
                || them.all ^ them.cats != foe.all ^ foe.cats
                || us.cats != b.0[actor].cats | (1u64 << (a & 63))
            {
                continue;
            }
            match (them.cats.count_ones(), them.fields(next.empty())[8]) {
                (4, 0) => 0,
                (3, 0) => 1,
                (4, _) => 2,
                _ => continue,
            }
        } else {
            let ours = us.grown > b.0[actor].grown;
            let theirs = them.grown > foe.grown;
            if theirs && !ours {
                continue;
            }
            if can_win(next, enemy) {
                continue;
            }
            if theirs {
                2
            } else if growth(next, enemy) {
                if !ours {
                    continue;
                }
                1
            } else {
                if ours {
                    return [None; 2];
                }
                0
            }
        };
        let value = score(next, actor, w);
        if value > scores[class] && (!cat_test || !can_win(next, enemy)) {
            scores[class] = value;
            best[class] = Some(next);
        }
    }
    [best[0].zip(best[1]), best[0].zip(best[2])]
}

fn finish(mut b: Board, us: usize, seed: u64, w: &Weights, mode: usize) -> usize {
    let mut rng = Random(seed);
    for turn in 1..=160 {
        let actor = us ^ (turn % 2);
        let (next, won) = defend(b, actor, &mut rng, w, mode);
        if won {
            return usize::from(actor == us);
        }
        b = next;
    }
    2
}

pub fn run(count: usize) {
    let w = WEIGHTS;
    let jobs = (0..16)
        .map(|worker| {
            std::thread::spawn(move || {
                let mut samples = [0; 4];
                let mut results = [[[0usize; 4]; 2]; 4];
                for i in 0..30000 {
                    if samples.iter().all(|&n| n >= count) {
                        break;
                    }
                    let seed = 135612300 + (worker + i * 16) as u64;
                    let mut rng = Random(seed);
                    let mut b = Board::default();
                    let mut done = [false; 4];
                    for n in 0..70 {
                        let actor = n % 2;
                        let enemy = b.0[1 - actor];
                        let us = b.0[actor];
                        let cat_test = enemy.grown == 4 && !enemy.adult() && us.adult();
                        let fork_test = us.grown < 8
                            && enemy.grown < 8
                            && us.all.count_ones() >= 2
                            && enemy.all.count_ones() >= 2
                            && rng.pick(5) == 0;
                        if cat_test || fork_test {
                            let start = if cat_test { 0 } else { 2 };
                            if (start..start + 2).any(|j| !done[j] && samples[j] < count) {
                                for (k, pair) in
                                    alternatives(b, actor, &w, cat_test).into_iter().enumerate()
                                {
                                    let j = start + k;
                                    if done[j] || samples[j] >= count {
                                        continue;
                                    }
                                    let Some((a, b)) = pair else { continue };
                                    done[j] = true;
                                    samples[j] += 1;
                                    for (m, mode) in [0, 4].into_iter().enumerate() {
                                        for trial in 0..if mode == 0 { 8 } else { 2 } {
                                            let stream = seed * 100 + trial;
                                            let x = finish(a, actor, stream, &w, mode);
                                            let y = finish(b, actor, stream, &w, mode);
                                            let r = &mut results[j][m];
                                            if x == 2 || y == 2 {
                                                r[3] += 1;
                                                continue;
                                            }
                                            r[0] += 1;
                                            r[1] += x;
                                            r[2] += y;
                                        }
                                    }
                                }
                            }
                        }
                        let (_, next, won) = choose(b, actor, &mut rng, 0, Some(&w));
                        if won {
                            break;
                        }
                        b = next;
                    }
                }
                (results, samples)
            })
        })
        .collect::<Vec<_>>();
    let mut results = [[[0usize; 4]; 2]; 4];
    let mut samples = [0usize; 4];
    for job in jobs {
        let (r, s) = job.join().unwrap();
        for i in 0..4 {
            samples[i] += s[i];
            for (total, v) in results[i].iter_mut().flatten().zip(r[i].iter().flatten()) {
                *total += v;
            }
        }
    }
    for i in 0..4 {
        println!(
            "comparison {i} boards {} [paired finishes, A wins, B wins, excluded] sampled / full {:?}",
            samples[i], results[i]
        );
    }
}
