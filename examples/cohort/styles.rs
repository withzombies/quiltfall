//! Personality cross-play. Every agent sees all placements and gives terminal
//! tactics precedence. Secondary priorities differ, with the same tie-breaker.
use super::{
    Board, Random, Weights, choose,
    defense::{can_win, placements},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    Balanced,
    Defensive,
    Offensive,
    Center,
    Isolate,
    Graduate,
    Fork,
    CenterLean,
    Reserve,
    Prevention,
    Initiative,
    Adaptive,
}
pub(super) const STYLES: [Style; 12] = [
    Style::Balanced,
    Style::Defensive,
    Style::Offensive,
    Style::Center,
    Style::Isolate,
    Style::Graduate,
    Style::Fork,
    Style::CenterLean,
    Style::Reserve,
    Style::Prevention,
    Style::Initiative,
    Style::Adaptive,
];

pub(super) fn growth(b: Board, actor: usize) -> bool {
    let side = b.0[actor];
    if side.grown == 8 || side.all.count_ones() < 2 {
        return false;
    }
    placements(b, actor).any(|a| {
        let (next, _) = b.place(actor, a);
        next.0[actor].grown > side.grown
    })
}

pub(super) fn score(b: Board, actor: usize, w: &Weights) -> i32 {
    let f = b.features(1 - actor).map(i32::from);
    (1 - 2 * actor as i32) * f.iter().zip(w).map(|(a, b)| a * b).sum::<i32>()
}

// The preference breaks ties only after taking a win or avoiding a winning reply.
pub(super) fn personality(
    b: Board,
    actor: usize,
    style: Style,
    rng: &mut Random,
    w: &Weights,
) -> (u8, Board, bool) {
    choose_style(b, actor, style, rng, w, false)
}

// In the move 45 experiment, one player tries to leave the opponent's
// adult cats on the board. Winning and stopping a win still come first.
pub(super) fn choose_style(
    b: Board,
    actor: usize,
    style: Style,
    rng: &mut Random,
    w: &Weights,
    keep_cats: bool,
) -> (u8, Board, bool) {
    let mut high = (false, 0, i32::MIN, 0);
    let mut best = None;
    let enemy = 1 - actor;
    let ahead = score(b, actor, w) > 0;
    for a in placements(b, actor) {
        let (next, win) = b.place(actor, a);
        if win {
            return (a, next, true);
        }
        let us = next.0[actor];
        let them = next.0[enemy];
        let empty = next.empty();
        let own = us.fields(empty).map(i32::from);
        let foe = them.fields(empty).map(i32::from);
        let gained = (us.grown - b.0[actor].grown) as i32;
        let conceded = (them.grown - b.0[enemy].grown) as i32;
        let preference = match style {
            Style::Reserve
            | Style::Prevention
            | Style::Initiative
            | Style::Adaptive
            | Style::Balanced
            | Style::CenterLean => 0,
            Style::Defensive => {
                -100 * conceded - 30 * i32::from(growth(next, enemy)) - 3 * foe[8] - foe[7]
            }
            Style::Offensive => 20 * own[9] + 6 * own[8] + 3 * gained + own[7],
            Style::Center => 10 * (own[5] - foe[5]) - own[6] + foe[6],
            Style::Isolate => -6 * foe[8] - 4 * foe[3] - foe[1].abs_diff(foe[0]) as i32,
            Style::Graduate => gained,
            Style::Fork => {
                let mut targets = us.threats(empty);
                if targets.count_ones() < 2 && us.all.count_ones() >= 2 && us.grown < 8 {
                    for reply in placements(next, actor) {
                        let (future, _) = next.place(actor, reply);
                        if future.0[actor].grown > us.grown {
                            targets |= 1u64 << (reply & 63);
                            if targets.count_ones() >= 2 {
                                break;
                            }
                        }
                    }
                }
                targets.count_ones().min(2) as i32
            }
        };
        let pressure = 1200 * us.threats(empty).count_ones() as i32;
        let prevention = -250 * foe[7] - 450 * foe[8] - 400 * conceded;
        let bonus = match style {
            Style::CenterLean => 150 * (own[5] - foe[5]),
            Style::Reserve => 500 * own[3],
            Style::Prevention => prevention,
            Style::Initiative => pressure,
            Style::Adaptive => {
                if ahead {
                    prevention
                } else {
                    pressure + 250 * gained
                }
            }
            _ => 0,
        };
        let tie = (score(next, actor, w) + bonus) * 256 + (rng.next() >> 56) as i32;
        let kept = if keep_cats { them.cats.count_ones() } else { 0 };
        if best.is_some() && (true, kept, preference, tie) <= high {
            continue;
        }
        let rank = (!can_win(next, enemy), kept, preference, tie);
        if rank > high {
            best = Some((a, next));
            high = rank;
        }
    }
    let (code, b) = best.unwrap();
    (code, b, false)
}

pub fn league(pairs: usize, w: Weights) {
    let mut jobs = vec![];
    for (i, &a) in STYLES.iter().enumerate() {
        for &b in &STYLES[i + 1..] {
            jobs.push(std::thread::spawn(move || {
                let mut wins = [0; 2];
                let mut caps = [0; 2];
                let mut lengths = Vec::new();
                for seed in 0..pairs as u64 {
                    for seat in 0..2 {
                        let mut rng = Random(91231443 + seed);
                        let mut streams = [Random(93123450 + seed), Random(95234596 + seed)];
                        let mut board = Board::default();
                        for n in 0..300 {
                            let actor = n % 2;
                            let (_, next, win) = if n < 6 {
                                choose(board, actor, &mut rng, 0, None)
                            } else {
                                personality(
                                    board,
                                    actor,
                                    if actor == seat { a } else { b },
                                    &mut streams[actor],
                                    &w,
                                )
                            };
                            board = next;
                            if win {
                                wins[seat] += usize::from(actor == seat);
                                lengths.push(n + 1);
                                break;
                            }
                            if n == 299 {
                                caps[seat] += 1;
                            }
                        }
                    }
                }
                lengths.sort_unstable();
                (
                    a,
                    b,
                    wins,
                    caps,
                    lengths[lengths.len() / 2],
                    lengths.iter().filter(|&&n| n > 60).count(),
                )
            }));
        }
    }
    println!("a,b,a_first,a_second,cap_first,cap_second,median,over60");
    for job in jobs {
        let (a, b, [x, y], [f, s], median, long) = job.join().unwrap();
        println!("{a:?},{b:?},{x},{y},{f},{s},{median},{long}");
    }
}

// Fixed policy from the first 100-million-game fit with its development
// bonus. Replay studies and benchmarks can run without training artifacts.
pub(super) const WEIGHTS: Weights = [811, 373, 401, 9, -174, 98, -190, 48, 169, 238, 573, 239];

struct Outcome {
    winner: Option<u8>,
    moves: u32,
    period: u32,
}

fn review_game(seed: u64, seat: u8, style: Option<Style>, keep_strategy: bool) -> Outcome {
    use super::strategy::{Pick, Strategy};
    use quiltfall::game::{Action, GameState, Kind, Phase};
    let mut s = GameState::new(0);
    let mut rng = Random(119_519_900 + seed);
    let mut seen = std::collections::HashMap::new();
    let mut strategy = Strategy::default();
    loop {
        if let Phase::Finished { winner, .. } = s.phase {
            return Outcome {
                winner: Some(winner),
                moves: s.move_count,
                period: 0,
            };
        }
        // Once the random opening ends the engine is deterministic. The
        // layout includes piece IDs, reserve kinds and the current chooser.
        // A previously proved strategy can break a loop on the same board.
        // Personality bots can break ties differently on a later visit.
        if !keep_strategy {
            strategy = Strategy::default();
        }
        if style.is_none() && s.move_count >= 6 && !strategy.active() {
            let key = serde_json::to_vec(&(s.turn, &s.phase, &s.pieces)).unwrap();
            if let Some(first) = seen.insert(key, s.move_count) {
                return Outcome {
                    winner: None,
                    moves: s.move_count,
                    period: s.move_count - first,
                };
            }
        }
        if s.move_count >= 200 {
            return Outcome {
                winner: None,
                moves: s.move_count,
                period: 0,
            };
        }
        let actor = s.actor();
        if s.move_count >= 6 && (actor == seat || style.is_none()) {
            let action = strategy.choose(&s, &Pick::search(&s));
            s = s.apply(actor, action).unwrap().state;
            continue;
        }
        strategy.opponent_moves(&s);
        let action = if matches!(s.phase, Phase::Graduation { .. }) {
            s.choices().swap_remove(0)
        } else {
            let board = super::convert(&s);
            let code = if s.move_count < 6 {
                choose(board, actor as usize, &mut rng, 0, None).0
            } else {
                personality(board, actor as usize, style.unwrap(), &mut rng, &WEIGHTS).0
            };
            Action::Place {
                kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
                x: (code % 8) as i8 - 1,
                y: ((code & 63) / 8) as i8 - 1,
            }
        };
        s = s.apply(actor, action).unwrap().state;
    }
}

// Measure the first seat and length distribution on independent openings.
pub fn engine_mirror(games: usize, keep_strategy: bool) {
    const JOBS: usize = 8;
    println!("opening,winner,placements,period");
    std::thread::scope(|scope| {
        for worker in 0..JOBS {
            scope.spawn(move || {
                for i in (worker..games).step_by(JOBS) {
                    let result = review_game(i as u64, 0, None, keep_strategy);
                    let winner = match result.winner {
                        Some(0) => "first",
                        Some(_) => "second",
                        None if result.period > 0 => "cycle",
                        None => "cap",
                    };
                    println!("{i},{winner},{},{}", result.moves, result.period);
                }
            });
        }
    });
}

// Use authoritative positions, including each player's graduation decisions,
// to test the exact production search against all personalities.
pub fn review(pairs: usize) {
    let jobs = STYLES
        .into_iter()
        .map(Some)
        .chain([None])
        .map(|style| {
            std::thread::spawn(move || {
                let mut wins = [0; 2];
                let mut caps = [0; 2];
                let mut lengths = vec![];
                for seed in 0..pairs as u64 {
                    for (seat, won) in wins.iter_mut().enumerate() {
                        if style.is_none() && seat == 1 {
                            break;
                        }
                        let result = review_game(seed, seat as u8, style, true);
                        if let Some(winner) = result.winner {
                            *won += usize::from(winner as usize == seat);
                            lengths.push(result.moves);
                        } else {
                            caps[seat] += 1;
                        }
                    }
                }
                lengths.sort_unstable();
                let name = style
                    .map(|s| format!("{s:?}"))
                    .unwrap_or_else(|| "Engine".into());
                println!(
                    "{} {} {} {} {} {} {}",
                    name,
                    wins[0],
                    wins[1],
                    caps[0],
                    caps[1],
                    lengths[lengths.len() / 2],
                    lengths.iter().filter(|&&n| n > 60).count()
                );
            })
        })
        .collect::<Vec<_>>();
    for job in jobs {
        job.join().unwrap();
    }
}

pub fn mirrors(count: usize) {
    for style in STYLES {
        mirror(count, style);
    }
}

fn mirror(count: usize, style: Style) {
    let w = WEIGHTS;
    let jobs = (0..16)
        .map(|worker| {
            std::thread::spawn(move || {
                let mut lengths = [[0usize; 301]; 2];
                let mut repeats = [0usize; 2];
                for i in (worker..count).step_by(16) {
                    for opening in 0..2 {
                        let mut rng = Random(100007845 + i as u64);
                        let mut board = Board::default();
                        let mut history = [Board::default(); 300];
                        for n in 0..300 {
                            history[n] = board;
                            let actor = n % 2;
                            let (_, next, won) = if n < opening * 6 {
                                choose(board, actor, &mut rng, 0, None)
                            } else {
                                personality(board, actor, style, &mut rng, &w)
                            };
                            board = next;
                            if won {
                                lengths[opening][n + 1] += 1;
                                break;
                            }
                            if n == 299 {
                                lengths[opening][0] += 1;
                                if (2..=100).step_by(2).any(|p| {
                                    history[300 - p * 3..300 - p] == history[300 - p * 2..]
                                }) {
                                    repeats[opening] += 1;
                                }
                            }
                        }
                    }
                }
                (lengths, repeats)
            })
        })
        .collect::<Vec<_>>();
    let mut totals = [[0usize; 301]; 2];
    let mut repeated = [0; 2];
    for job in jobs {
        let (l, r) = job.join().unwrap();
        for i in 0..2 {
            repeated[i] += r[i];
            for (total, x) in totals[i].iter_mut().zip(l[i]) {
                *total += x;
            }
        }
    }
    for i in 0..2 {
        let l = totals[i];
        let played = count - l[0];
        let first = l[1..].iter().step_by(2).sum::<usize>();
        let percentile = |p: usize| {
            let mut sum = 0;
            (1..=300)
                .find(|&j| {
                    sum += l[j];
                    sum * 100 >= played * p
                })
                .unwrap_or(0)
        };
        let mean = l.iter().enumerate().map(|(j, n)| j * n).sum::<usize>() as f64 / played as f64;
        println!(
            "{style:?} random moves {} played {} first {} second {} caps {} repeating {} mean {:.2} median {} p95 {} p99 {} longest {} over60 {}",
            i * 6,
            played,
            first,
            played - first,
            l[0],
            repeated[i],
            mean,
            percentile(50),
            percentile(95),
            percentile(99),
            percentile(100),
            l[61..].iter().sum::<usize>()
        );
    }
}
