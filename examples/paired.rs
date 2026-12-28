//! Isolate the formation and tactical passes by starting a fresh search on
//! every decision. Play each opening twice, exchanging seats, and emit one
//! row per game. The cohort mirror measures the effect of keeping a strategy.
use quiltfall::{
    analysis::{search, search_unassisted},
    game::{GameState, Phase},
};

fn opening(index: usize) -> GameState {
    let mut seed = (index as u64 + 322_678_901).wrapping_mul(0xd1342543de82ef95);
    let mut state = GameState::new(0);
    while state.move_count < 6 {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        let mut moves = state.choices();
        let action = moves.swap_remove((seed >> 32) as usize % moves.len());
        state = state.apply(state.actor(), action).unwrap().state;
    }
    state
}

fn play(mut state: GameState, seat: u8) -> (&'static str, u32) {
    loop {
        if let Phase::Finished { winner, .. } = state.phase {
            let result = if winner == seat { "win" } else { "loss" };
            return (result, state.move_count);
        }
        if state.move_count >= 200 {
            return ("cutoff", state.move_count);
        }
        let player = if state.actor() == seat {
            search
        } else {
            search_unassisted
        };
        state = player(&state, 10_000).swap_remove(0).result.state;
    }
}

fn main() {
    const WORKERS: usize = 8;
    let pairs: usize = std::env::args()
        .nth(1)
        .map_or(300, |s| s.parse().expect("number of opening pairs"));
    let jobs: Vec<_> = (0..WORKERS)
        .map(|worker| {
            std::thread::spawn(move || {
                let mut rows = Vec::new();
                for index in (worker..pairs).step_by(WORKERS) {
                    let state = opening(index);
                    for seat in 0..=1 {
                        let (result, n) = play(state.clone(), seat);
                        rows.push((index, seat, result, n));
                    }
                }
                rows
            })
        })
        .collect();
    let mut rows: Vec<_> = jobs
        .into_iter()
        .flat_map(|job| job.join().unwrap())
        .collect();
    rows.sort_unstable();
    println!("opening,new_engine_seat,new_engine_result,placements");
    for (index, seat, result, n) in rows {
        let side = if seat == 0 { "first" } else { "second" };
        println!("{index},{side},{result},{n}");
    }
}
