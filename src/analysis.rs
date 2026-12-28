//! Post-game search. See docs/analysis.md for training and score semantics.
use crate::game::{Action, GameState, Kind, Phase, Transition};
use std::sync::LazyLock;
mod formations;
pub mod layout;
mod solver;
mod tactics;
pub(crate) use solver::{confirm, recover};
pub use solver::{study::AttackStudy, winning_action};
pub use tactics::{Replies, replies};

pub const FEATURES: [&str; 12] = [
    "cats",
    "cats_on",
    "kittens_on",
    "cat_available",
    "both_available",
    "center",
    "edge",
    "pairs",
    "adult_pairs",
    "open_adult_pairs",
    "seven_cats_on",
    "initiative",
];

/// Signed Peach minus Sage features. An open pair is potential, not a proven win.
pub fn features(s: &GameState) -> [i8; 12] {
    let mut f = [0; 12];
    let mut board = [0i8; 64];
    let mut pools = [[false; 2]; 2];
    let mut on = [0; 2];
    for p in &s.pieces {
        let sign = 1 - 2 * p.owner as i8;
        let adult = p.kind == Kind::Cat;
        if adult {
            f[0] += sign;
        }
        if let Some(pos) = p.pos {
            let (x, y) = (pos.x, pos.y);
            board[(y as usize + 1) * 8 + x as usize + 1] = if adult { 2 * sign } else { sign };
            f[if adult { 1 } else { 2 }] += sign;
            if adult {
                on[p.owner as usize] += 1;
            }
            if (2..=3).contains(&x) && (2..=3).contains(&y) {
                f[5] += sign;
            }
            if x == 0 || y == 0 || x == 5 || y == 5 {
                f[6] += sign;
            }
        } else {
            pools[p.owner as usize][adult as usize] = true;
        }
    }
    for (i, [kitten, cat]) in pools.into_iter().enumerate() {
        let sign = 1 - 2 * i as i8;
        if cat {
            f[3] += sign;
        }
        if cat && kitten {
            f[4] += sign;
        }
        if on[i] == 7 {
            f[10] += sign;
        }
    }
    for p in &s.pieces {
        let Some(pos) = p.pos else { continue };
        let i = (pos.y as usize + 1) * 8 + pos.x as usize + 1;
        let sign = board[i].signum();
        for d in [1, 8, 9, 7] {
            if board[i + d].signum() == sign {
                f[7] += sign;
                if board[i].abs() == 2 && board[i + d] == board[i] {
                    f[8] += sign;
                    if pools[p.owner as usize][1] {
                        for j in [i - d, i + 2 * d] {
                            if j % 8 != 0 && j % 8 != 7 && (8..56).contains(&j) && board[j] == 0 {
                                f[9] += sign;
                            }
                        }
                    }
                }
            }
        }
    }
    let next = if matches!(s.phase, Phase::Graduation { .. }) {
        1 - s.turn
    } else {
        s.turn
    };
    f[11] = 1 - 2 * next as i8;
    f
}

type Network = ([[f64; 16]; 8], [f64; 8]);
static MODEL: LazyLock<Network> =
    LazyLock::new(|| serde_json::from_str(include_str!("value-v2.json")).unwrap());

// Implementations of tanh, exp and log can differ by a few ulps between
// native builds and Wasm. A numerical tie broken differently in UCT changes
// every subsequent visit. Retain far more precision than scoring requires.
fn stable(value: f64) -> f64 {
    // Binary fractions let complementary visits sum exactly in either seat.
    const SCALE: f64 = (1_u64 << 26) as f64;
    (value * SCALE).round_ties_even() / SCALE
}

/// All internal values use Peach's perspective, even on opponent graduations.
pub fn estimate(s: &GameState) -> f64 {
    if let Phase::Finished { winner, .. } = s.phase {
        return (1 - winner) as f64;
    }
    let x = layout::features(s).map(f64::from);
    let (layers, weights) = &*MODEL;
    let logit = layers
        .iter()
        .zip(weights)
        .map(|(row, w)| w * row.iter().zip(x).map(|(a, b)| a * b).sum::<f64>().tanh())
        .sum::<f64>();
    stable(1. / (1. + (-logit).exp()))
}

fn utility(peach: f64, actor: u8) -> f64 {
    if actor == 0 { peach } else { 1. - peach }
}

// A proof requires a winning continuation for the chooser, or a loss in
// every branch. A horizon or work cutoff always returns unknown.
fn proof(s: &GameState, left: u32, budget: &mut usize) -> Option<u8> {
    if let Phase::Finished { winner, .. } = s.phase {
        return Some(winner);
    }
    if left == 0 && matches!(s.phase, Phase::Placement) {
        return None;
    }
    let actor = s.actor();
    let choices = s.choices();
    let mut all_lost = !choices.is_empty();
    for action in choices {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let t = s.apply(actor, action).unwrap();
        match proof(&t.state, left - (t.state.move_count - s.move_count), budget) {
            Some(w) if w == actor => return Some(w),
            None => all_lost = false,
            _ => {}
        }
    }
    all_lost.then_some(1 - actor)
}

// Training rows are settled positions. At the frontier let the actual
// chooser resolve every pending graduation before asking the model.
fn leaf(state: &GameState) -> f64 {
    if !matches!(state.phase, Phase::Graduation { .. }) {
        return estimate(state);
    }
    let actor = state.actor();
    let mut best = 0.0_f64;
    for action in state.choices() {
        let next = state.apply(actor, action).unwrap().state;
        best = best.max(utility(leaf(&next), actor));
    }
    utility(best, actor)
}

struct Node {
    state: GameState,
    pending: Option<Vec<Action>>,
    children: Vec<Node>,
    initial: f64,
    visits: u32,
    total: f64,
}

impl Node {
    fn new(state: GameState) -> Self {
        Self {
            state,
            pending: None,
            children: vec![],
            initial: 0.,
            visits: 0,
            total: 0.,
        }
    }
    fn mean(&self) -> f64 {
        self.total / self.visits as f64
    }
    // Exploration averages include moves the next player would never choose.
    // After covering every reply, give most of the weight to the strongest
    // immediate position for the chooser. A child may have only two or three
    // visits, so use its settled evaluation rather than chasing a noisy maximum.
    fn reply_value(&self) -> f64 {
        if self.pending.as_ref().is_none_or(|a| !a.is_empty()) {
            return self.mean();
        }
        let actor = self.state.actor();
        let strongest = self
            .children
            .iter()
            .map(|child| child.initial)
            .max_by(|&a, &b| utility(a, actor).total_cmp(&utility(b, actor)))
            .unwrap_or_else(|| self.mean());
        (13. * strongest * self.visits as f64 + 7. * self.total) / (20. * self.visits as f64)
    }
    fn sample(&mut self, seed: &mut u64, depth: u8) -> f64 {
        let actor = self.state.actor();
        let value =
            if self.visits == 0 || depth == 0 || matches!(self.state.phase, Phase::Finished { .. })
            {
                leaf(&self.state)
            } else {
                let pending = self.pending.get_or_insert_with(|| self.state.choices());
                let child = if !pending.is_empty() {
                    // Fixed seed makes a repeated review reproducible.
                    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                    let a = pending.swap_remove((*seed >> 32) as usize % pending.len());
                    self.children
                        .push(Node::new(self.state.apply(actor, a).unwrap().state));
                    self.children.last_mut().unwrap()
                } else {
                    let exploration = stable(0.35 * (self.visits as f64).ln());
                    let score = |c: &Node| {
                        stable(utility(c.mean(), actor)) + (exploration / c.visits as f64).sqrt()
                    };
                    self.children
                        .iter_mut()
                        .max_by(|a, b| score(a).total_cmp(&score(b)))
                        .unwrap()
                };
                child.sample(seed, depth - 1)
            };
        if self.visits == 0 {
            self.initial = value;
        }
        self.total += value;
        self.visits += 1;
        value
    }
}

pub struct Candidate {
    pub action: Action,
    pub result: Transition,
    pub value: f64,
    pub forced: Option<u8>,
    pub plies: Option<u8>,
    pub reply: Option<Action>,
    // An unresolved reply is kept separate from a certified winning reply.
    sole_reply: Option<Action>,
}

// When only one choice has escaped a proven loss, the next turn can
// expose a win or show that the position is already lost. Follow a short
// exchange of such moves. Bound the extra work even in a repeated position.
const EXTRA_DECISIONS: u8 = 2;

pub fn search(s: &GameState, simulations: usize) -> Vec<Candidate> {
    review(s, simulations, None, EXTRA_DECISIONS)
}

fn review(
    s: &GameState,
    simulations: usize,
    trace: Option<&solver::Trace>,
    remaining: u8,
) -> Vec<Candidate> {
    let mut choices = ranked(s, simulations, true, trace);
    if remaining == 0
        || choices.len() < 2
        || choices[0].forced.is_some()
        || choices[1].forced != Some(1 - s.actor())
    {
        return choices;
    }
    let survivor = &mut choices[0];
    let child = &survivor.result.state;
    let replies = review(child, simulations, trace, remaining - 1);
    if let Some(reply) = replies.first() {
        // Values already use Peach's perspective, including when the next
        // chooser owns a graduation. A proof includes all the child's
        // choices if its actor loses, or a single winning reply otherwise.
        survivor.value = reply.value;
        if let Some(winner) = reply.forced {
            survivor.forced = Some(winner);
            let cost = u8::from(matches!(s.phase, Phase::Placement));
            survivor.plies = reply.plies.map(|d| d + cost);
            survivor.reply = (child.actor() == winner).then(|| reply.action.clone());
            if winner == s.actor() {
                if let Some(trace) = trace {
                    trace.record_move(s, survivor);
                }
            } else {
                order(&mut choices, s.actor());
            }
        } else if child.actor() != s.actor()
            && matches!(child.phase, Phase::Placement)
            && replies.get(1).is_some_and(|r| r.forced == Some(s.actor()))
        {
            survivor.sole_reply = Some(reply.action.clone());
        }
    }
    choices
}

/// Baseline for learning attack patterns and comparing search versions.
/// Training must not depend on previously learned moves.
pub fn search_unassisted(s: &GameState, simulations: usize) -> Vec<Candidate> {
    ranked(s, simulations, false, None)
}

fn ranked(
    s: &GameState,
    simulations: usize,
    assisted: bool,
    trace: Option<&solver::Trace>,
) -> Vec<Candidate> {
    let actor = s.actor();
    let actions = s.choices();
    if actions.is_empty() {
        return vec![];
    }
    let visits = simulations.div_ceil(actions.len());
    let mut candidates = actions
        .into_iter()
        .map(|action| Candidate {
            result: s.apply(actor, action.clone()).unwrap(),
            action,
            value: 0.5,
            forced: None,
            plies: None,
            reply: None,
            sole_reply: None,
        })
        .collect::<Vec<_>>();
    solver::solve(s, &mut candidates, false, trace);
    // Stratified root sampling gives every unproven choice equal work.
    for c in &mut candidates {
        if c.forced.is_some() {
            continue;
        }
        let mut root = Node::new(c.result.state.clone());
        let mut seed = 20261227;
        for _ in 0..visits.max(1) {
            root.sample(&mut seed, 16);
        }
        c.value = stable(root.reply_value()).clamp(0.001, 0.999);
    }
    solver::solve(s, &mut candidates, true, trace);
    order(&mut candidates, actor);
    if assisted {
        solver::review_formations(s, &mut candidates, trace);
        solver::review_tactics(s, &mut candidates, trace);
        solver::review_defenses(s, &mut candidates, trace);
        order(&mut candidates, actor);
        solver::review_replies(s, &mut candidates, trace);
        solver::review_reserves(s, &mut candidates, trace);
        solver::review_alternatives(s, &mut candidates, trace);
        solver::shorten(s, &mut candidates, trace);
    }
    candidates
}

fn order(candidates: &mut [Candidate], actor: u8) {
    // Take an available win now instead of repeatedly setting up another one.
    let finished = |m: &Candidate| matches!(m.result.state.phase, Phase::Finished { .. });
    candidates.sort_by(|a, b| {
        utility(b.value, actor)
            .total_cmp(&utility(a.value, actor))
            .then_with(|| match a.forced {
                Some(winner) if winner == actor => a.plies.cmp(&b.plies),
                Some(_) => b.plies.cmp(&a.plies),
                _ => std::cmp::Ordering::Equal,
            })
            .then_with(|| finished(b).cmp(&finished(a)))
    });
}

fn same_choice(a: &Action, b: &Action) -> bool {
    match (a, b) {
        (Action::Graduate { pieces: a }, Action::Graduate { pieces: b }) => {
            let (mut a, mut b) = (a.clone(), b.clone());
            a.sort_unstable();
            b.sort_unstable();
            a == b
        }
        _ => a == b,
    }
}

/// Evidence for the next decision. Keep its original search position so a
/// different allocation of work on a later turn cannot erase the strategy.
#[derive(Clone)]
pub struct Continuation {
    origin: GameState,
    focused_depth: Option<u8>,
    at: GameState,
    winner: u8,
    remaining: u8,
    choice: Option<Action>,
}

impl Continuation {
    // Cover the initial placement and the extra checks of sole defenses.
    pub(crate) const HORIZON: u32 = solver::PROOF_DEPTH as u32 + 1 + EXTRA_DECISIONS as u32;

    fn after(s: &GameState, played: &Candidate, best: &Candidate) -> Option<Self> {
        let at = &played.result.state;
        if matches!(at.phase, Phase::Finished { .. }) {
            return None;
        }
        let cost = u8::from(matches!(s.phase, Phase::Placement));
        let Some(winner) = played.forced else {
            // The shared search can find one win and run out of work before
            // reaching a second. Try the recorded move on its own, even when
            // there was no proof on the preceding turn.
            let winner = best.forced.filter(|&w| w == s.actor())?;
            return Self::alternative(at, winner, best.plies?.checked_sub(cost)?);
        };
        Some(Self {
            origin: s.clone(),
            focused_depth: None,
            at: at.clone(),
            winner,
            remaining: played.plies?.checked_sub(cost)?,
            choice: played.reply.clone(),
        })
    }

    // Reconstruct the same evidence on a cold request for a later move.
    pub(crate) fn find(s: &GameState, played: &Action) -> Option<Self> {
        let moves = search(s, 10000);
        let candidate = moves.iter().find(|c| same_choice(&c.action, played))?;
        Self::after(s, candidate, &moves[0])
    }

    fn alternative(at: &GameState, winner: u8, remaining: u8) -> Option<Self> {
        if !confirm(at, winner, remaining) {
            return None;
        }
        let focused_depth = Some(remaining);
        let choice = if at.actor() == winner {
            Some(recover(at, focused_depth, at, remaining)?)
        } else {
            None
        };
        Some(Self {
            origin: at.clone(),
            focused_depth,
            at: at.clone(),
            winner,
            remaining,
            choice,
        })
    }

    fn covers(&self, s: &GameState, action: &Action) -> bool {
        self.winner != s.actor() || self.choice.as_ref().is_some_and(|a| same_choice(a, action))
    }

    // Used only when the independent search has no proof for this move.
    // All defenses are covered. An alternative attack needs a new proof
    // before receiving credit. Manual choices cost no placements.
    pub(crate) fn advance(&self, s: &GameState, played: &Action) -> Option<Self> {
        if self.at != *s {
            return None;
        }
        let at = s.apply(s.actor(), played.clone()).ok()?.state;
        if matches!(at.phase, Phase::Finished { .. }) {
            return None;
        }
        let cost = u8::from(matches!(s.phase, Phase::Placement));
        let remaining = self.remaining.checked_sub(cost)?;
        if !self.covers(s, played) {
            return Self::alternative(&at, self.winner, remaining);
        }
        let choice = if at.actor() == self.winner {
            Some(recover(&self.origin, self.focused_depth, &at, remaining)?)
        } else {
            None
        };
        Some(Self {
            origin: self.origin.clone(),
            focused_depth: self.focused_depth,
            at,
            winner: self.winner,
            remaining,
            choice,
        })
    }

    fn apply(&self, s: &GameState, moves: &mut [Candidate]) {
        if self.at != *s {
            return;
        }
        for candidate in &mut *moves {
            // A defender loses on every branch. For the winning side only
            // the specific action witnessed by the proof gets that credit.
            if !self.covers(s, &candidate.action) {
                continue;
            }
            if let Some(w) = candidate.forced {
                debug_assert_eq!(w, self.winner);
                if w != self.winner || candidate.plies.is_some_and(|n| n <= self.remaining) {
                    continue;
                }
                // The earlier proof supplies a tighter bound for this branch,
                // but the new search's reply may require the longer line.
                candidate.reply = None;
            }
            candidate.forced = Some(self.winner);
            candidate.plies = Some(self.remaining);
            candidate.value = f64::from(1 - self.winner);
        }
        order(moves, s.actor());
    }
}

#[derive(Clone, serde::Serialize)]
pub struct Evaluation {
    #[serde(skip)]
    pub continuation: Option<Continuation>,
    pub score: f64,
    pub forced: Option<u8>,
    pub played_score: f64,
    pub played_forced: Option<u8>,
    pub forced_in: Option<u8>,
    pub played_forced_in: Option<u8>,
    pub winning_choices: Vec<Action>,
    /// The suggested move wins and every other choice loses by force.
    pub only_winning_move: bool,
    pub loss: f64,
    pub rank: usize,
    pub alternatives: usize,
    pub winning_reply: Option<Action>,
    pub forcing_reply: Option<Action>,
    pub played_replies: Option<Replies>,
    pub suggested_replies: Option<Replies>,
    /// The only opponent placement without a proven loss after the suggestion.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested_only_reply: Option<Action>,
    pub grade: &'static str,
    pub suggested: Action,
    /// Board and effects after the suggested action. The replay already
    /// carries the state reached by the action that was actually played.
    pub state: GameState,
    pub effects: Vec<crate::game::Effect>,
}

// Fit on fresh played decisions after search (scripts/calibration.py).
// Keep exact proofs and the midpoint fixed. Changing the reported confidence
// must not influence search, which uses the original self-play network.
fn calibrated(p: f64) -> f64 {
    if p == 0. || p == 1. {
        p
    } else {
        1. / (1. + ((1. - p) / p).powf(1.14))
    }
}

pub fn evaluate(s: &GameState, action: Action) -> Option<Evaluation> {
    evaluate_with_previous(s, action, None)
}

pub fn evaluate_with_previous(
    s: &GameState,
    action: Action,
    previous: Option<&Continuation>,
) -> Option<Evaluation> {
    let mut moves = search(s, 10000);
    let matches = |c: &Candidate| same_choice(&c.action, &action);
    // Always restart the chain at the latest independent proof for the
    // played choice. Direct jumps can reconstruct exactly this evidence.
    let played = moves.iter().position(matches)?;
    let continuation =
        Continuation::after(s, &moves[played], &moves[0]).or_else(|| previous?.advance(s, &action));
    let candidate = &mut moves[played];
    if candidate.forced.is_none()
        && let Some(proof) = &continuation
    {
        candidate.forced = Some(proof.winner);
        candidate.plies = Some(proof.remaining + u8::from(matches!(s.phase, Phase::Placement)));
        candidate.value = f64::from(1 - proof.winner);
        candidate.reply = proof.choice.clone();
        // A newly certified win can have started below many estimates.
        // Recompute its rank even when this replay started on this turn.
        order(&mut moves, s.actor());
    }
    if let Some(proof) = previous {
        proof.apply(s, &mut moves);
    }
    let mut played = moves.iter().position(matches)?;
    // Before marking a missed win, check the resulting position from the
    // next chooser's perspective. A fresh search can certify another winning
    // line or a complete reversal. Never promote an estimate to a proof.
    if moves[0].forced == Some(s.actor()) && moves[played].forced.is_none() {
        let candidate = &mut moves[played];
        let child = &candidate.result.state;
        let replies = search(child, 10000);
        if let Some(best) = replies.first()
            && let Some(winner) = best.forced
        {
            candidate.forced = Some(winner);
            candidate.plies = best
                .plies
                .map(|n| n + u8::from(matches!(s.phase, Phase::Placement)));
            candidate.value = best.value;
            if winner != s.actor()
                && winner == child.actor()
                && matches!(child.phase, Phase::Placement)
            {
                candidate.reply = Some(best.action.clone());
            }
            order(&mut moves, s.actor());
            played = moves.iter().position(matches)?;
        }
    }
    let chosen_value = calibrated(moves[played].value);
    let diff = (calibrated(moves[0].value) - chosen_value).abs();
    let loss = 100. * diff;
    let forced_change = moves[played].forced != moves[0].forced;
    let grade = if moves[0].forced == Some(1 - s.actor()) {
        "Forced loss"
    } else if forced_change {
        "Blunder"
    } else if loss <= 1. {
        "Best"
    } else if loss <= 3. {
        "Excellent"
    } else if loss <= 6. {
        "Good"
    } else if loss <= 12. {
        "Inaccuracy"
    } else if loss <= 20. {
        "Mistake"
    } else {
        "Blunder"
    };
    let played_score = 20. * chosen_value - 10.;
    let played_forced = moves[played].forced;
    let alternatives = moves.len();
    let rank = 1 + moves[..played]
        .iter()
        .filter(|c| c.forced != played_forced || (calibrated(c.value) - chosen_value).abs() > 0.01)
        .count();
    let after = &moves[played].result.state;
    let played_forced_in = moves[played].plies;
    let reply = moves[played]
        .reply
        .clone()
        .filter(|a| played_forced == Some(1 - s.actor()) && matches!(a, Action::Place { .. }));
    let immediate = played_forced_in == Some(u8::from(matches!(s.phase, Phase::Placement)) + 1);
    let (winning_reply, forcing_reply) = if immediate {
        (reply, None)
    } else {
        (None, reply)
    };
    let only_winning_move = moves.len() > 1
        && moves[0].forced == Some(s.actor())
        && moves[1..].iter().all(|m| m.forced == Some(1 - s.actor()));
    let winning_choices = moves
        .iter()
        .filter(|c| c.forced == Some(s.actor()))
        .map(|c| c.action.clone())
        .collect();
    let responses = |state: &GameState| {
        if state.actor() == s.actor() {
            None
        } else {
            replies(state)
        }
    };
    let played_replies = responses(after);
    let same = diff == 0. && moves[0].plies == played_forced_in;
    let best = moves.swap_remove(if same { played } else { 0 });
    let suggested_replies = if same {
        played_replies.clone()
    } else {
        responses(&best.result.state)
    };
    Some(Evaluation {
        continuation,
        score: 20. * calibrated(best.value) - 10.,
        forced: best.forced,
        played_score,
        played_forced,
        forced_in: best.plies,
        played_forced_in,
        winning_choices,
        only_winning_move,
        loss,
        rank,
        alternatives,
        winning_reply,
        forcing_reply,
        played_replies,
        suggested_replies,
        suggested_only_reply: if best.forced.is_none() {
            best.sole_reply
        } else {
            None
        },
        grade,
        suggested: best.action,
        state: best.result.state,
        effects: best.result.effects,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn calibration_preserves_order_symmetry_and_proofs() {
        let mut last = -1.;
        for i in 0..=1000 {
            let p = i as f64 / 1000.;
            let adjusted = super::calibrated(p);
            assert!(adjusted > last);
            assert!((adjusted + super::calibrated(1. - p) - 1.).abs() < 1e-12);
            if i % 500 == 0 {
                assert_eq!(adjusted, p);
            }
            last = adjusted;
        }
    }
}
