//! Bitboard self-play for large offline cohorts. No dependency on a game DB.
//! Positions occupy the interior of an 8x8 word. The border catches ejections.
#[path = "cohort/calibration.rs"]
mod calibration;
#[path = "cohort/choices.rs"]
mod choices;
#[path = "cohort/corners.rs"]
mod corners;
#[path = "cohort/defense.rs"]
mod defense;
#[path = "cohort/positions.rs"]
mod positions;
#[path = "cohort/rescore.rs"]
mod rescore;
#[path = "cohort/reserves.rs"]
mod reserves;
#[path = "cohort/strategy.rs"]
mod strategy;
#[path = "cohort/styles.rs"]
mod styles;
use quiltfall::analysis::FEATURES;
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    time::Instant,
};
const BED: u64 = 0x007e7e7e7e7e7e00;
const CENTER: u64 = 0x1818000000;
const EDGE: u64 = BED ^ 0x003c3c3c3c0000;
const DIR: [u32; 4] = [1, 8, 9, 7];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct Side {
    all: u64,
    cats: u64,
    grown: u8,
}
impl Side {
    fn adult(self) -> bool {
        self.grown > self.cats.count_ones() as u8
    }
    fn kitten(self) -> bool {
        self.grown + ((self.all ^ self.cats).count_ones() as u8) < 8
    }
    fn threats(self, empty: u64) -> u64 {
        if !self.adult() {
            return 0;
        }
        let mut spots = 0;
        for d in DIR {
            let pair = self.cats & (self.cats >> d);
            spots |= (pair >> d) | (pair << (2 * d));
        }
        spots & empty
    }
    fn graduate(&mut self, group: u64) {
        self.grown += (group & !self.cats).count_ones() as u8;
        self.all ^= group;
        self.cats &= !group;
    }
    fn resolve(&mut self, active: bool) -> bool {
        if self.all.count_ones() < 3 {
            return false;
        }
        if active
            && DIR
                .iter()
                .any(|d| self.cats & (self.cats >> d) & (self.cats >> (2 * d)) != 0)
        {
            return true;
        }
        // Choose the first eligible triple in directional, then square order.
        for d in DIR {
            let starts = self.all & (self.all >> d) & (self.all >> (2 * d));
            let mut choices = starts & !(self.cats & (self.cats >> d) & (self.cats >> (2 * d)));
            while choices != 0 {
                let x = choices & choices.wrapping_neg();
                self.graduate(x | (x << d) | (x << (2 * d)));
                choices &= self.all & (self.all >> d) & (self.all >> (2 * d));
            }
        }
        false
    }
    fn fields(self, empty: u64) -> [i8; 11] {
        let mut adjacent = 0;
        let mut pairs = 0;
        let mut open = 0;
        for d in DIR {
            adjacent += (self.all & (self.all >> d)).count_ones();
            let pair = self.cats & (self.cats >> d);
            pairs += pair.count_ones();
            open += ((pair >> d) & empty).count_ones() + ((pair << (2 * d)) & empty).count_ones();
        }
        [
            self.grown as i8,
            self.cats.count_ones() as i8,
            (self.all ^ self.cats).count_ones() as i8,
            self.adult() as i8,
            (self.adult() && self.kitten()) as i8,
            (self.all & CENTER).count_ones() as i8,
            (self.all & EDGE).count_ones() as i8,
            adjacent as i8,
            pairs as i8,
            if self.adult() { open as i8 } else { 0 },
            (self.cats.count_ones() == 7) as i8,
        ]
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Board([Side; 2]);
impl Board {
    fn empty(self) -> u64 {
        BED & !(self.0[0].all | self.0[1].all)
    }
    fn features(self, actor: usize) -> [i8; 12] {
        let a = self.0[0].fields(self.empty());
        let b = self.0[1].fields(self.empty());
        let mut f = [0; 12];
        for i in 0..11 {
            f[i] = a[i] - b[i];
        }
        f[11] = 1 - 2 * actor as i8;
        f
    }
    fn place(mut self, actor: usize, code: u8) -> (Self, bool) {
        let x = 1u64 << (code & 63);
        let adult = code >= 64;
        let all = self.0[0].all | self.0[1].all;
        let movable = if adult {
            all
        } else {
            all & !(self.0[0].cats | self.0[1].cats)
        };
        let mut neighbors = 0;
        for d in DIR {
            neighbors |= (x << d) | (x >> d);
        }
        neighbors &= movable;
        while neighbors != 0 {
            let p = neighbors & neighbors.wrapping_neg();
            neighbors ^= p;
            let target = p.rotate_left(p.trailing_zeros().wrapping_sub(x.trailing_zeros())) & BED;
            if target & all == 0 {
                let side = &mut self.0[(self.0[1].all & p != 0) as usize];
                side.all ^= p | target;
                if side.cats & p != 0 {
                    side.cats ^= p | target;
                }
            }
        }
        self.0[actor].all |= x;
        if adult {
            self.0[actor].cats |= x;
        }
        if self.0[actor].resolve(true) {
            return (self, true);
        }
        self.0[1 - actor].resolve(false);
        let active = &mut self.0[actor];
        if active.all.count_ones() == 8 {
            let kittens = active.all ^ active.cats;
            if kittens == 0 {
                return (self, true);
            }
            active.graduate(kittens & kittens.wrapping_neg());
        }
        (self, false)
    }
}

struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }
}
fn square(rng: &mut Random, empty: u64) -> u8 {
    loop {
        let i = rng.pick(36) as u8;
        let x = i + i / 6 * 2 + 9;
        if empty & (1 << x) != 0 {
            return x;
        }
    }
}

fn choose(
    board: Board,
    actor: usize,
    rng: &mut Random,
    policy: usize,
    weights: Option<&[i32; 12]>,
) -> (u8, Board, bool) {
    let us = board.0[actor];
    let empty = board.empty();
    let strong = weights.is_some();
    let mut block = 0;
    if strong {
        let win = us.threats(empty);
        if win != 0 {
            let code = win.trailing_zeros() as u8 + 64;
            let (b, w) = board.place(actor, code);
            return (code, b, w);
        }
        block = board.0[1 - actor].threats(empty);
    }
    let n = if (!strong && policy == 0) || rng.pick(if strong { 12 } else { 6 }) == 0 {
        1
    } else if strong {
        6
    } else {
        5
    };
    let mut best = (0, board, false);
    let mut high = i32::MIN;
    let mut seen = 0u128;
    for r in 0..n {
        let code = loop {
            let pos = if r == 0 && block != 0 {
                block.trailing_zeros() as u8
            } else {
                square(rng, empty)
            };
            let cat = us.adult() && (!us.kitten() || rng.next() >> 63 != 0);
            let code = pos + 64 * cat as u8;
            if seen & (1u128 << code) == 0 {
                seen |= 1u128 << code;
                break code;
            }
        };
        let (b, win) = board.place(actor, code);
        if win || n == 1 {
            return (code, b, win);
        }
        let f = b.features(1 - actor).map(i32::from);
        let mut score = (1 - 2 * actor as i32)
            * match weights {
                None => match policy {
                    1 => 10 * f[0] + f[1] + f[2],
                    2 => 3 * f[0] + 3 * f[1] + f[2] + 2 * f[5] - f[6] + f[7] + 3 * f[9],
                    _ => 6 * f[0] + 2 * f[1] + f[2] + f[7] + 4 * f[9] + f[3],
                },
                Some(w) => {
                    f.iter().zip(w).map(|(a, b)| a * b).sum::<i32>()
                        + match policy {
                            1 => 200 * f[0],
                            2 => 200 * (f[5] - f[6]),
                            3 => 350 * f[9],
                            _ => 0,
                        }
                }
            };
        if strong && b.0[1 - actor].threats(b.empty()) != 0 {
            score -= 50000;
        }
        if score >= high {
            high = score;
            best = (code, b, win);
        }
    }
    best
}

// Cross-play is essential here. Self-play wins alone cannot rank strategies.
// Use the same six-move opening twice, swapping the seats on the second game.
fn tournament(pairs: usize, weights: [i32; 12]) {
    let mut jobs = Vec::new();
    for a in 0..8 {
        for b in a + 1..8 {
            jobs.push(std::thread::spawn(move || {
                let mut result = [0; 3];
                for seed in 0..pairs {
                    for seats in [[a, b], [b, a]] {
                        let mut rng = Random(7823439 + seed as u64);
                        let mut board = Board::default();
                        let mut winner = 2;
                        for step in 0..300 {
                            let actor = step % 2;
                            let agent = if step < 6 { 0 } else { seats[actor] };
                            let (_, next, w) = choose(
                                board,
                                actor,
                                &mut rng,
                                agent % 4,
                                (agent >= 4).then_some(&weights),
                            );
                            board = next;
                            if w {
                                winner = usize::from(seats[actor] == b);
                                break;
                            }
                        }
                        result[winner] += 1;
                    }
                }
                (a, b, result)
            }));
        }
    }
    for job in jobs {
        let (a, b, [x, y, capped]) = job.join().unwrap();
        println!("{a} {b} {x} {y} {capped}");
    }
}

type Weights = [i32; 12];

fn duel(pairs: usize, seed: u64, challenger: &Weights, incumbent: &Weights) -> [usize; 3] {
    let mut counts = [0; 3];
    for i in 0..pairs {
        for seat in 0..2 {
            let mut opening = Random(seed + i as u64);
            let mut players = [
                Random(seed + i as u64 + 1000000),
                Random(seed + i as u64 + 2000000),
            ];
            let mut b = Board::default();
            let mut result = 2;
            for step in 0..300 {
                let actor = step % 2;
                let us = actor == seat;
                let (_, next, win) = if step < 6 {
                    choose(b, actor, &mut opening, 0, None)
                } else {
                    choose(
                        b,
                        actor,
                        &mut players[usize::from(!us)],
                        0,
                        Some(if us { challenger } else { incumbent }),
                    )
                };
                b = next;
                if win {
                    result = usize::from(!us);
                    break;
                }
            }
            if result == 0 {
                counts[seat] += 1;
            }
            if result == 2 {
                counts[2] += 1;
            }
        }
    }
    counts
}

// Learn from the last generation, then test targeted changes against the
// current champion. Only a fresh paired test can promote a challenger.
fn league(round: usize, fit: Weights, champ: Weights) -> [Weights; 4] {
    let seed = round as u64 * 10000000 + 31000000;
    let blend: Weights = std::array::from_fn(|i| (champ[i] + fit[i]) / 2);
    let adjust = |changes: &[(usize, i32)]| {
        let mut v = blend;
        for &(i, d) in changes {
            v[i] += d;
        }
        v
    };
    let mut agents = vec![
        ("refit", fit),
        ("blend", blend),
        ("development", adjust(&[(0, 400)])),
        ("deny-pairs", adjust(&[(7, 200), (8, 350)])),
        ("open-threats", adjust(&[(9, 600)])),
        ("preserve-reserve", adjust(&[(3, 350)])),
        ("expel", adjust(&[(1, 350), (2, 350)])),
        ("edge-control", adjust(&[(6, -200), (5, 100)])),
        (
            "balanced",
            adjust(&[(0, 250), (3, 150), (7, 100), (9, 400)]),
        ),
        ("adult-pressure", adjust(&[(1, 250), (8, 250), (9, 500)])),
    ];
    let jobs = agents
        .iter()
        .map(|&(_, w)| std::thread::spawn(move || duel(5000, seed, &w, &champ)))
        .collect::<Vec<_>>();
    let mut results = Vec::new();
    for ((name, w), job) in agents.drain(..).zip(jobs) {
        let [first, second, caps] = job.join().unwrap();
        println!("{name}: {first} {second} {caps}");
        results.push((first + second, name, w));
    }
    results.sort_by_key(|r| std::cmp::Reverse(r.0));
    let (_, name, top) = results[0];
    let [first, second, caps] = duel(10000, seed + 500000, &top, &champ);
    let promote = first + second >= 10200;
    println!("fresh {name}: {first} {second} {caps} promote={promote}");
    [
        if promote { top } else { champ },
        results[1].2,
        results[2].2,
        if promote { champ } else { top },
    ]
}

fn main() {
    let args = std::env::args().collect::<Vec<_>>();
    if args[1] == "calibration" {
        let start = args
            .get(3)
            .map_or(0, |s| s.parse().expect("starting index"));
        return calibration::run(args[2].parse().unwrap(), start);
    }
    if args[1] == "corners" {
        return corners::run(args[2].parse().unwrap());
    }
    if args[1] == "rescore" {
        return rescore::run();
    }
    if args[1] == "positions" {
        let keep = match args.get(3).map(String::as_str) {
            Some("keep") => true,
            None => false,
            _ => panic!("usage: cohort positions SEEDS [keep]"),
        };
        return positions::run(args[2].parse().unwrap(), keep);
    }
    if args[1] == "reserves" {
        return reserves::run(args[2].parse().unwrap());
    }
    if args[1] == "mirror" {
        return styles::mirrors(args[2].parse().unwrap());
    }
    if args[1] == "engine-mirror" {
        let keep_strategy = match args.get(3).map(String::as_str) {
            None => true,
            Some("reset") => false,
            _ => panic!("usage: cohort engine-mirror GAMES [reset]"),
        };
        return styles::engine_mirror(args[2].parse().unwrap(), keep_strategy);
    }
    if args[1] == "review" {
        return styles::review(args[2].parse().unwrap());
    }
    if args[1] == "choices" {
        return choices::run(args[2].parse().unwrap());
    }
    if args[1] == "styles" {
        return styles::league(args[2].parse().unwrap(), styles::WEIGHTS);
    }
    if args[1] == "full" {
        return defense::full_board(args[2].parse().unwrap(), false);
    }
    if args[1] == "cycles" {
        for dir in &args[2..] {
            defense::cycles(dir);
        }
        return;
    }
    if args.get(3).is_some_and(|s| s == "defend") {
        return defense::run(
            args[1].parse().unwrap(),
            serde_json::from_str(&fs::read_to_string(&args[2]).unwrap()).unwrap(),
        );
    }
    let games = args[1].parse::<usize>().unwrap();
    let weights = args.get(2).map(|path| {
        let v: [f64; 12] = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        v.map(|x| (x * 1000.).round() as i32)
    });
    if args.get(3).is_some_and(|s| s == "rank") {
        return tournament(games, weights.unwrap());
    }
    let round = args
        .get(3)
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap_or(0);
    let round_name = format!("round{round}");
    let dir = format!(
        "target/{}-{games}",
        if round != 0 {
            &round_name
        } else if weights.is_some() {
            "improved"
        } else {
            "baseline"
        }
    );
    fs::create_dir_all(&dir).unwrap();
    fs::write(format!("{dir}/features.txt"), FEATURES.join(" ")).unwrap();
    let population = if round != 0 {
        let champ: Weights = serde_json::from_str(&fs::read_to_string(&args[4]).unwrap()).unwrap();
        let team = league(round, weights.unwrap(), champ);
        fs::write(
            format!("{dir}/champ.json"),
            serde_json::to_string(&team[0]).unwrap(),
        )
        .unwrap();
        fs::write(
            format!("{dir}/population.json"),
            serde_json::to_string(&team).unwrap(),
        )
        .unwrap();
        Some(team)
    } else {
        None
    };
    simulate(games, dir, weights, round, population, false);
}

fn simulate(
    games: usize,
    dir: String,
    weights: Option<Weights>,
    round: usize,
    population: Option<[Weights; 4]>,
    enrich: bool,
) {
    let start = Instant::now();
    let workers = (0..16)
        .map(|worker| {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let file = |ext: &str| {
                    BufWriter::with_capacity(
                        262144,
                        File::create(format!("{dir}/{worker:02}.{ext}")).unwrap(),
                    )
                };
                let mut rows = rescore::Rows::new(&dir, worker, enrich);
                let mut traces = (!enrich).then(|| file("games"));
                let mut counts = [[0u64; 6]; 4];
                let mut history = [Board::default(); 300];
                let mut trace = [0u8; 301];
                for i in (worker..games).step_by(16) {
                    if rows.complete() {
                        break;
                    }
                    let policy = i / 2 % 4;
                    let agent = population
                        .as_ref()
                        .map(|team| &team[policy])
                        .or(weights.as_ref());
                    let first = i % 2;
                    let mut rng = Random(
                        (i as u64 + 7259).wrapping_mul(0xd1342543de82ef95)
                            ^ if weights.is_some() { 0xac31ba79 } else { 0 }
                            ^ ((round as u64) << 48),
                    );
                    let mut board = Board::default();
                    let mut winner = 2;
                    let mut n = 0;
                    while n < 300 {
                        let actor = first ^ (n % 2);
                        history[n] = board;
                        let (code, b, w) = choose(
                            board,
                            actor,
                            &mut rng,
                            if round == 0 { policy } else { 0 },
                            agent,
                        );
                        trace[n] = code;
                        board = b;
                        n += 1;
                        if w {
                            winner = actor;
                            break;
                        }
                    }
                    trace[n] = 128 + winner as u8;
                    if let Some(out) = &mut traces {
                        out.write_all(&trace[..=n]).unwrap();
                    }
                    if winner != 2 {
                        let stage = i / 80 % 4;
                        let begin = stage * n / 4;
                        let j = begin + rng.pick((stage + 1) * n / 4 - begin);
                        rows.write(
                            [
                                (i / 8 % 10) as u8,
                                policy as u8,
                                stage as u8,
                                1 - winner as u8,
                            ],
                            history[j],
                            first ^ (j % 2),
                        );
                    }
                    for (dest, x) in counts[policy].iter_mut().zip([
                        1,
                        n,
                        (first == winner) as usize,
                        (winner != 2
                            && board.0[winner].cats.count_ones() == 8
                            && !DIR.iter().any(|d| {
                                let c = board.0[winner].cats;
                                c & (c >> d) & (c >> (2 * d)) != 0
                            })) as usize,
                        (winner == 2) as usize,
                        (winner == 0) as usize,
                    ]) {
                        *dest += x as u64;
                    }
                    if worker == 0 && i > 0 && i % 5000000 == 0 {
                        println!("worker 0 reached seed {i} in {:?}", start.elapsed());
                    }
                }
                rows.finish();
                if let Some(mut out) = traces {
                    out.flush().unwrap();
                }
                counts
            })
        })
        .collect::<Vec<_>>();
    let mut total = [[0u64; 6]; 4];
    for w in workers {
        for (sum, n) in total
            .iter_mut()
            .flatten()
            .zip(w.join().unwrap().into_iter().flatten())
        {
            *sum += n;
        }
    }
    if enrich {
        println!("Rescored {dir} in {:?}", start.elapsed());
        return;
    }
    println!("games placements starter_wins eight_cats capped peach_wins");
    for row in total {
        println!("{row:?}");
    }
    println!("{games} games in {:?}", start.elapsed());
}

fn convert(s: &quiltfall::game::GameState) -> Board {
    let mut b = Board::default();
    for p in &s.pieces {
        let side = &mut b.0[p.owner as usize];
        let bit = p.pos.map_or(0, |pos| 1 << (pos.x + 8 * pos.y + 9));
        side.all |= bit;
        if p.kind == quiltfall::game::Kind::Cat {
            side.cats |= bit;
            side.grown += 1;
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;
    use quiltfall::{
        analysis::features,
        game::{Action, GameState, Kind, Phase},
    };
    fn matches_state(s: GameState, b: Board, win: bool) -> Option<GameState> {
        if matches!(s.phase, Phase::Graduation { .. }) {
            for a in s.choices() {
                if let Some(next) = matches_state(s.apply(s.actor(), a).unwrap().state, b, win) {
                    return Some(next);
                }
            }
            return None;
        }
        (convert(&s) == b && matches!(s.phase, Phase::Finished { .. }) == win).then_some(s)
    }
    #[test]
    fn agrees_with_authoritative_rules() {
        let games = if cfg!(debug_assertions) { 100 } else { 10000 };
        for seed in 0..games {
            let mut rng = Random(seed + 7);
            let mut s = GameState::new((seed % 2) as u8);
            let mut board = Board::default();
            for _ in 0..300 {
                assert_eq!(features(&s), board.features(s.turn as usize));
                let (code, b, win) = choose(
                    board,
                    s.turn as usize,
                    &mut rng,
                    seed as usize % 4,
                    if seed % 8 < 4 { None } else { Some(&[100; 12]) },
                );
                let a = Action::Place {
                    kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
                    x: (code % 8) as i8 - 1,
                    y: ((code & 63) / 8) as i8 - 1,
                };
                let t = s.apply(s.turn, a).unwrap();
                s = matches_state(t.state, b, win).unwrap();
                board = b;
                if win {
                    break;
                }
            }
        }
    }
}
