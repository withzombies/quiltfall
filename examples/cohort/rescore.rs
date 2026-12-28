//! Reproduce only the training subset, retaining the original game splits,
//! winners and sampled positions. Verify every old row before enriching it.
use super::{Board, Weights, defense, simulate};
use quiltfall::analysis::layout;
use std::{
    fs,
    io::{BufWriter, Write},
};

pub fn run() {
    fs::create_dir_all("target/layout").unwrap();
    fs::write("target/layout/features.txt", layout::INPUTS.join(" ")).unwrap();
    let base: [f64; 12] = serde_json::from_str(
        &fs::read_to_string("target/baseline-100000000/logistic.json").unwrap(),
    )
    .unwrap();
    let weights = base.map(|x| (x * 1000.).round() as i32);
    for name in ["baseline", "improved", "round1", "round2", "round3"] {
        let dir = format!("target/{name}-100000000");
        let round = name.strip_prefix("round").map_or(0, |s| s.parse().unwrap());
        let team: Option<[Weights; 4]> = (round > 0).then(|| {
            serde_json::from_str(&fs::read_to_string(format!("{dir}/population.json")).unwrap())
                .unwrap()
        });
        simulate(
            100_000_000,
            dir,
            (name != "baseline").then_some(weights),
            round,
            team,
            true,
        );
    }
    defense::full_board(500_000, true);
}

pub(super) struct Rows {
    output: BufWriter<fs::File>,
    sample: Option<std::vec::IntoIter<u8>>,
}

impl Rows {
    pub fn new(dir: &str, worker: usize, enrich: bool) -> Self {
        let file = format!("{dir}/{worker:02}.bin");
        let name = format!("{}-{worker:02}.bin", dir.strip_prefix("target/").unwrap());
        let sample = enrich.then(|| {
            fs::read(format!("target/mixed/{name}"))
                .unwrap()
                .into_iter()
        });
        let path = if enrich {
            format!("target/layout/{name}")
        } else {
            file
        };
        Self {
            output: BufWriter::new(fs::File::create(path).unwrap()),
            sample,
        }
    }
    pub fn complete(&self) -> bool {
        self.sample.as_ref().is_some_and(|a| a.len() == 0)
    }
    pub fn write(&mut self, meta: [u8; 4], b: Board, actor: usize) {
        let original = b.features(actor);
        self.output.write_all(&meta).unwrap();
        if let Some(sample) = &mut self.sample {
            for n in meta.into_iter().chain(original.map(|v| v as u8)) {
                assert_eq!(sample.next(), Some(n));
            }
            let data = b.0.map(|a| (a.all, a.cats, [a.kitten(), a.adult()]));
            let adjusted = layout::inputs(original, data);
            self.output.write_all(&adjusted.map(|v| v as u8)).unwrap();
        } else {
            self.output.write_all(&original.map(|v| v as u8)).unwrap();
        }
    }
    pub fn finish(mut self) {
        assert!(self.sample.is_none() || self.complete());
        self.output.flush().unwrap();
    }
}
