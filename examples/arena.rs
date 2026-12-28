//! Play identical openings from each side against a baseline.
use quiltfall::{
    analysis::{estimate, features, search},
    game::{GameState, Phase},
};
use std::time::Instant;

fn game(seed: usize, seat: u8, budget: usize, baseline: usize) -> usize {
    let mut rng = seed as u64 + 42;
    let mut s = GameState::new(0);
    while s.move_count < 200 {
        if let Phase::Finished { winner, .. } = s.phase {
            return usize::from(winner == seat);
        }
        let actor = s.actor();
        s = if s.move_count < 6 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut actions = s.choices();
            let a = actions.swap_remove((rng >> 32) as usize % actions.len());
            s.apply(actor, a).unwrap().state
        } else if actor == seat {
            search(&s, budget).swap_remove(0).result.state
        } else {
            let score = |s: &GameState| {
                let f = features(s).map(f64::from);
                let value = if let Phase::Finished { winner, .. } = s.phase {
                    if winner == 0 { 1000. } else { -1000. }
                } else {
                    match baseline {
                        0 => f[0],
                        1 => 6. * f[0] + 2. * f[1] + f[2] + f[7] + 4. * f[9] + f[3],
                        _ => estimate(s),
                    }
                };
                if actor == 0 { value } else { -value }
            };
            s.choices()
                .into_iter()
                .map(|a| s.apply(actor, a).unwrap().state)
                .max_by(|a, b| score(a).total_cmp(&score(b)))
                .unwrap()
        };
    }
    2
}
fn main() {
    let pairs = std::env::args()
        .nth(1)
        .unwrap_or("100".into())
        .parse::<usize>()
        .unwrap();
    let budget = std::env::args()
        .nth(2)
        .unwrap_or("10000".into())
        .parse::<usize>()
        .unwrap();
    for baseline in 0..3 {
        let start = Instant::now();
        let threads = (0..16)
            .map(|worker| {
                std::thread::spawn(move || {
                    let mut counts = [0; 3];
                    for seed in (worker..pairs).step_by(16) {
                        for seat in 0..2 {
                            counts[game(seed, seat, budget, baseline)] += 1;
                        }
                    }
                    counts
                })
            })
            .collect::<Vec<_>>();
        let mut total = [0; 3];
        for t in threads {
            for (sum, n) in total.iter_mut().zip(t.join().unwrap()) {
                *sum += n;
            }
        }
        println!(
            "vs {baseline} (loss,win,cap) {total:?} in {:?}",
            start.elapsed()
        );
    }
}
