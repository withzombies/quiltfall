//! Sample one played decision per game. Check the search estimates against
//! the subsequent result on fresh games outside all the training cohorts.
use super::{
    Board, Random, choose,
    positions::resolve,
    styles::{STYLES, Style, WEIGHTS, personality},
};
use quiltfall::{
    analysis::search,
    game::{Action, GameState, Kind},
};
use std::fmt::Write;

fn sample(seed: u64, a: Style, b: Style) -> Option<(usize, bool, Option<u8>, f64)> {
    let mut rng = Random(seed);
    let mut state = GameState::new(0);
    let mut board = Board::default();
    let mut history = Vec::new();
    for j in 0..200 {
        let actor = j % 2;
        let (code, next, won) = if j < 6 {
            choose(board, actor, &mut rng, 0, None)
        } else {
            personality(board, actor, [a, b][actor], &mut rng, &WEIGHTS)
        };
        let action = Action::Place {
            kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
            x: (code % 8) as i8 - 1,
            y: ((code & 63) / 8) as i8 - 1,
        };
        let transition = state.apply(actor as u8, action.clone()).unwrap();
        if j >= 6 {
            history.push((state, action));
        }
        state = resolve(transition.state, next, won).unwrap();
        board = next;
        if won {
            let picked = Random(seed ^ 0xa7b6d18f).pick(history.len());
            let (s, action) = &history[picked];
            let played = search(s, 10000)
                .into_iter()
                .find(|item| item.action == *action)
                .unwrap();
            return Some((picked + 7, actor == 0, played.forced, played.value));
        }
    }
    None
}

// Continuing the index also continues the seed, mirror/mixed split and
// opponent rotation. Disjoint index ranges use disjoint seeds.
pub fn run(games: usize, start: usize) {
    let jobs = STYLES
        .into_iter()
        .enumerate()
        .map(|(i, a)| {
            std::thread::spawn(move || {
                let mut out = String::new();
                for j in start..start + games {
                    let b = if j % 2 == 0 {
                        a
                    } else {
                        STYLES[(i + 1 + (j / 2) % 11) % 12]
                    };
                    let seed = 412_000_000 + (j * 12 + i) as u64;
                    if let Some((n, win, forced, value)) = sample(seed, a, b) {
                        writeln!(
                            out,
                            "{j},{a:?},{b:?},{n},{},{},{value}",
                            u8::from(win),
                            u8::from(forced.is_some())
                        )
                        .unwrap();
                    }
                }
                out
            })
        })
        .collect::<Vec<_>>();
    println!("game,peach,sage,placement,peach_won,proven,estimate");
    for job in jobs {
        print!("{}", job.join().unwrap());
    }
}
