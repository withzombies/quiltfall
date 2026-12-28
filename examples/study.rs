//! Reproducible self-play. Each trace records the index in GameState::choices,
//! so all boards, reserve counts and effects can be replayed with the rules.
use quiltfall::{
    analysis::{FEATURES, features},
    game::{GameState, Phase},
};
use std::{
    fs::{File, create_dir_all},
    io::{BufWriter, Write},
    time::Instant,
};

struct Random(u64);
impl Random {
    fn pick(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

fn play(seed: usize, rows: &mut impl Write, traces: &mut impl Write) -> [usize; 6] {
    let mut rng = Random(1271 + seed as u64);
    let first = (seed % 2) as u8;
    let strategy = (seed / 2) % 4;
    let mut s = GameState::new(first);
    let mut samples = Vec::new();
    let mut trace = Vec::new();
    while !matches!(s.phase, Phase::Finished { .. }) && s.move_count < 300 {
        if matches!(s.phase, Phase::Placement) {
            samples.push(features(&s));
        }
        let actor = s.actor();
        let mut actions = s.choices().into_iter().enumerate().collect::<Vec<_>>();
        let attempts = if strategy == 0 || rng.pick(6) == 0 {
            1
        } else {
            5.min(actions.len())
        };
        let (index, next) = (0..attempts)
            .map(|_| {
                let i = rng.pick(actions.len());
                let (index, a) = actions.swap_remove(i);
                (index, s.apply(actor, a).unwrap().state)
            })
            .max_by_key(|(_, next)| {
                if attempts == 1 {
                    return 0;
                }
                if let Phase::Finished { winner, .. } = next.phase {
                    return if winner == actor { 10000 } else { -10000 };
                }
                let f = features(next).map(i32::from);
                (1 - 2 * actor as i32)
                    * match strategy {
                        1 => 10 * f[0] + f[1] + f[2],
                        2 => 3 * f[0] + 3 * f[1] + f[2] + 2 * f[5] - f[6] + f[7] + 3 * f[9],
                        _ => 6 * f[0] + 2 * f[1] + f[2] + f[7] + 4 * f[9] + f[3],
                    }
            })
            .unwrap();
        trace.push(index as u8);
        s = next;
    }
    let (winner, eight) = match s.phase {
        Phase::Finished { winner, reason } => (winner, reason == "eight_cats"),
        _ => (2, false),
    };
    writeln!(
        traces,
        "{seed} {winner} {}",
        trace
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
    .unwrap();
    if winner != 2 {
        // Equal game weight, independent stratified samples across four stages.
        for stage in 0..4 {
            let start = stage * samples.len() / 4;
            let i = start + rng.pick((stage + 1) * samples.len() / 4 - start);
            rows.write_all(&[
                (seed / 8 % 10) as u8,
                strategy as u8,
                stage as u8,
                1 - winner,
            ])
            .unwrap();
            rows.write_all(&samples[i].map(|v| v as u8)).unwrap();
        }
    }
    [
        1,
        s.move_count as usize,
        (winner == first) as usize,
        eight as usize,
        (winner == 2) as usize,
        (winner == 0) as usize,
    ]
}

fn main() {
    let games: usize = std::env::args()
        .nth(1)
        .unwrap_or("10000".into())
        .parse()
        .unwrap();
    let start = Instant::now();
    let dir = format!("target/study-{games}");
    create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/features.txt"), FEATURES.join(" ")).unwrap();
    let workers = (0..16)
        .map(|worker| {
            let dir = dir.clone();
            std::thread::spawn(move || {
                let mut rows =
                    BufWriter::new(File::create(format!("{dir}/{worker:02}.bin")).unwrap());
                let mut traces =
                    BufWriter::new(File::create(format!("{dir}/{worker:02}.games")).unwrap());
                let mut counts = [[0; 6]; 4];
                for i in (worker..games).step_by(16) {
                    for (dest, x) in
                        counts[i / 2 % 4]
                            .iter_mut()
                            .zip(play(i, &mut rows, &mut traces))
                    {
                        *dest += x;
                    }
                }
                rows.flush().unwrap();
                traces.flush().unwrap();
                counts
            })
        })
        .collect::<Vec<_>>();
    let mut counts = [[0; 6]; 4];
    for w in workers {
        for (dst, v) in counts
            .iter_mut()
            .flatten()
            .zip(w.join().unwrap().into_iter().flatten())
        {
            *dst += v;
        }
    }
    println!("games placements starter_wins eight_cats capped peach_wins");
    for row in counts {
        println!("{row:?}");
    }
    println!(
        "{games} games in {:.3}s ({:.1}/s)",
        start.elapsed().as_secs_f64(),
        games as f64 / start.elapsed().as_secs_f64()
    );
}
