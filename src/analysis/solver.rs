//! Bounded win proofs. The target is always side 0. Count placements, not
//! manual choices. An exhausted search returns None, never a win or a loss.
pub mod study;
use super::Candidate;
use super::tactics::{AXES, QUILT, line};
use crate::game::{Action, GameState, Kind, Phase};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Side {
    all: u64,
    cats: u64,
    adults: u8,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Board([Side; 2]);

fn neighbors(p: u64) -> u64 {
    let row = (p << 1) | (p >> 1);
    row | ((row | p) << 8) | ((row | p) >> 8)
}

fn take(bits: &mut u64) -> u64 {
    let bit = *bits & bits.wrapping_neg();
    *bits ^= bit;
    bit
}

impl Side {
    fn before_promotion(self) -> bool {
        self.cats == 0 && (2..5).contains(&self.adults) && self.all.count_ones() >= 2
    }
    fn can_play_cat(self) -> bool {
        self.cats.count_ones() < u32::from(self.adults)
    }
    fn can_play_kitten(self) -> bool {
        (self.all ^ self.cats).count_ones() + u32::from(self.adults) < 8
    }
    fn remove(&mut self, pieces: u64) {
        self.adults += (pieces & !self.cats).count_ones() as u8;
        self.cats &= !pieces;
        self.all &= !pieces;
    }
    fn groups(self) -> impl Iterator<Item = u64> {
        AXES.into_iter().flat_map(move |d| {
            let mut start = self.all
                & (self.all >> d)
                & (self.all >> (2 * d))
                & !(self.cats & (self.cats >> d) & (self.cats >> (2 * d)));
            std::iter::from_fn(move || {
                if start == 0 {
                    return None;
                }
                let p = take(&mut start);
                Some(p | (p << d) | (p << (2 * d)))
            })
        })
    }
}

enum Turn {
    Won,
    Next(Board),
    Choose(Board, usize, Vec<u64>),
}

impl Board {
    fn from_state(s: &GameState, target: u8) -> Self {
        let mut board = Self::default();
        for p in &s.pieces {
            let side = &mut board.0[usize::from(p.owner != target)];
            let cat = p.kind == Kind::Cat;
            side.adults += u8::from(cat);
            if let Some(pos) = p.pos {
                let at = 1 << (pos.x + 8 * pos.y + 9);
                side.all |= at;
                if cat {
                    side.cats |= at
                }
            }
        }
        board
    }
    fn responses(self) -> impl Iterator<Item = (u8, u8)> {
        let [us, them] = self.0;
        super::formations::responses(us.cats, [us.all ^ us.cats, them.cats, them.all ^ them.cats])
    }

    // A second graduation can create a winning reserve without leaving
    // any adult on the quilt. Try those placements, including kittens.
    fn promotions(self) -> impl Iterator<Item = (u8, u8)> {
        let us = self.0[0];
        [false, true].into_iter().flat_map(move |cat| {
            let available = if cat {
                us.can_play_cat()
            } else {
                us.can_play_kitten()
            };
            let mut empty = if available {
                QUILT & !self.occupied()
            } else {
                0
            };
            std::iter::from_fn(move || {
                while empty != 0 {
                    let at = take(&mut empty);
                    if let Turn::Next(b) = self.place(0, at, cat)
                        && b.0[0].adults >= 5
                        && b.0[0].cats == 0
                        && b.0[1].adults == 0
                    {
                        return Some((
                            at.trailing_zeros() as u8 + 64 * u8::from(cat),
                            PROMOTION_DEPTH,
                        ));
                    }
                }
                None
            })
        })
    }

    fn occupied(self) -> u64 {
        self.0[0].all | self.0[1].all
    }

    // Placement and nudges read the same snapshot for every direction.
    // Padded edges catch ejections, including in both diagonal directions.
    fn place(mut self, actor: usize, at: u64, cat: bool) -> Turn {
        let occupied = self.occupied();
        let mut moving = neighbors(at) & occupied;
        if !cat {
            moving &= !(self.0[0].cats | self.0[1].cats);
        }
        while moving != 0 {
            let from = take(&mut moving);
            let to =
                from.rotate_left(from.trailing_zeros().wrapping_sub(at.trailing_zeros())) & QUILT;
            if to & occupied == 0 {
                let side = &mut self.0[usize::from(from & self.0[1].all != 0)];
                side.all ^= from | to;
                if from & side.cats != 0 {
                    side.cats ^= from | to;
                }
            }
        }
        self.0[actor].all |= at;
        if cat {
            self.0[actor].cats |= at;
        }
        if line(self.0[actor].cats) {
            return Turn::Won;
        }
        self.resolve(actor)
    }
    fn resolve(mut self, actor: usize) -> Turn {
        for who in [actor, 1 - actor] {
            let side = &mut self.0[who];
            while line(side.all) {
                let mut groups = side.groups();
                let Some(group) = groups.next() else { break };
                if let Some(other) = groups.next() {
                    let mut options = vec![group, other];
                    options.extend(groups);
                    return Turn::Choose(self, who, options);
                }
                side.remove(group);
            }
        }
        let mut full = self.0[actor].all;
        if full.count_ones() == 8 {
            if self.0[actor].cats == full {
                return Turn::Won;
            }
            let mut options = Vec::with_capacity(8);
            while full != 0 {
                options.push(take(&mut full))
            }
            return Turn::Choose(self, actor, options);
        }
        Turn::Next(self)
    }

    // With fewer than seven adults on board, creating a new line must
    // involve a square beside an existing adult, either by placement or
    // by a nudge. A pre-existing line can survive an unrelated placement.
    fn wins_now(self, actor: usize) -> bool {
        let us = self.0[actor];
        let count = us.cats.count_ones();
        if count < 2 {
            return false;
        }
        let present = count >= 3 && line(us.cats);
        if present && us.can_play_kitten() {
            return true;
        }
        if !us.can_play_cat() {
            return false;
        }
        let occupied = self.occupied();
        let empty = QUILT & !occupied;
        let mut near = neighbors(us.cats) & empty;
        if (count == 7 || present) && empty & !near != 0 {
            return true;
        }
        let mut aligned = 0;
        for d in AXES {
            let pair = us.cats & (us.cats >> d);
            if ((pair >> d) | (pair << (2 * d))) & empty != 0 {
                return true;
            }
            // Placing in a gap works only if both adults are blocked.
            let gap = (us.cats << d) & (us.cats >> d) & empty;
            if gap & (occupied << (2 * d)) & (occupied >> (2 * d)) != 0 {
                return true;
            }
            aligned |= pair | gap;
        }
        // A line containing the placement needs one of the two patterns
        // above. Otherwise either two cats stayed in place, or two nudged
        // cats became the endpoints. In the latter case they started next
        // to each other, since each nudge doubles its offset from the move.
        if count == 2 || (count < 7 && aligned == 0) {
            return false;
        }
        while near != 0 {
            let at = take(&mut near);
            let mut result = us.cats | at;
            let mut moving = neighbors(at) & us.cats;
            while moving != 0 {
                let p = take(&mut moving);
                let to =
                    p.rotate_left(p.trailing_zeros().wrapping_sub(at.trailing_zeros())) & QUILT;
                if to & occupied == 0 {
                    result ^= p | to;
                }
            }
            if line(result) || result.count_ones() == 8 {
                return true;
            }
        }
        false
    }
}

// Compare the complete board on a hit. A collision only displaces an entry.
// The table is local to one decision so warm caches cannot change the result.
const CAPACITY: usize = 1 << 15;
const CENTER: u64 = 0x0000_0018_1800_0000;
const INTERIOR: u64 = 0x0000_3c3c_3c3c_0000;
const MAX_DEPTH: u8 = 11;
const FORMATION_DEPTH: u8 = 15;
// A graduation plus a first-cat attack. Longer examples can include a
// forcing reply even before one side's last cat is available.
const PROMOTION_DEPTH: u8 = 17;
pub(super) const PROOF_DEPTH: u8 = 21;

#[derive(Clone, Copy, Default)]
struct Entry {
    board: Board,
    depth: u8,
    won: bool,
    choice: u8,
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Mode {
    #[default]
    Full,
    Interior,
    Extension,
    Formations,
    Responses,
    Study,
}

// When a later search loses a previously proved strategy, replay the
// original bounded search and collect a witness for just this position.
// Keeping the entire tree would retain hundreds of thousands of boards.
pub(super) struct Trace<'a> {
    at: &'a GameState,
    board: Board,
    bound: u8,
    choice: std::cell::OnceCell<Action>,
}

impl Trace<'_> {
    pub(super) fn record_move(&self, state: &GameState, winning: &Candidate) {
        // A winning move discovered by looking at the other player's
        // whole turn has no corresponding single-solver placement event.
        if self.at == state && winning.plies.is_some_and(|d| d <= self.bound) {
            let _ = self.choice.set(winning.action.clone());
        }
    }

    fn placement(&self, board: Board, depth: u8, code: u8) {
        if depth <= self.bound && self.board == board && matches!(self.at.phase, Phase::Placement) {
            let _ = self.choice.set(decode(code));
        }
    }

    fn graduation(&self, board: Board, placer: usize, depth: u8, group: u64) {
        if depth > self.bound
            || self.board != board
            || !matches!(self.at.phase, Phase::Graduation { .. })
            || placer != usize::from(self.at.actor() != self.at.turn)
        {
            return;
        }
        // The solver uses occupied squares. The replay needs the actual
        // piece IDs, even when equal pieces have exchanged positions.
        for action in self.at.choices() {
            let Action::Graduate { pieces } = &action else {
                continue;
            };
            let mask = pieces.iter().fold(0, |mask, id| {
                let pos = self.at.pieces[*id as usize].pos.unwrap();
                mask | (1u64 << (pos.x + 8 * pos.y + 9))
            });
            if mask == group {
                let _ = self.choice.set(action);
                break;
            }
        }
    }
}

// A different choice from the one in a strategy can win too. Give just
// that played branch a bounded check against the same deadline.
pub(crate) fn confirm(root: &GameState, winner: u8, depth: u8) -> bool {
    depth <= PROOF_DEPTH && verify(root, winner, depth, None)
}

fn verification_mode(depth: u8) -> Mode {
    if depth <= 9 {
        Mode::Full
    } else {
        Mode::Extension
    }
}

fn verify(root: &GameState, winner: u8, depth: u8, trace: Option<&Trace>) -> bool {
    let mut solver = Solver {
        remaining: 6_000_000,
        mode: verification_mode(depth),
        trace,
        ..Default::default()
    };
    solver.forces(root, winner, depth) == Some(true)
}

pub(crate) fn recover(
    origin: &GameState,
    focused_depth: Option<u8>,
    at: &GameState,
    bound: u8,
) -> Option<Action> {
    if matches!(at.phase, Phase::Placement)
        && bound > 0
        && let Some(a) = super::tactics::winning_move(at)
    {
        return Some(a);
    }
    let trace = Trace {
        at,
        board: Board::from_state(at, at.actor()),
        bound,
        choice: Default::default(),
    };
    if let Some(depth) = focused_depth {
        verify(origin, at.actor(), depth, Some(&trace));
    } else {
        super::review(origin, 10_000, Some(&trace), super::EXTRA_DECISIONS);
    }
    trace.choice.into_inner()
}

#[derive(Default)]
struct Solver<'a> {
    trace: Option<&'a Trace<'a>>,
    remaining: usize,
    last: [u8; PROOF_DEPTH as usize + 1],
    graduation: Option<Action>,
    table: Vec<Entry>,
    mode: Mode,
}

fn index(b: Board, capacity: usize) -> usize {
    let [a, c] = b.0;
    let k = a.all ^ a.cats.rotate_left(11) ^ c.all.rotate_left(27) ^ c.cats.rotate_left(45);
    (k.wrapping_mul(0x9e3779b97f4a7c15) >> (64 - capacity.trailing_zeros())) as usize
}

impl Solver<'_> {
    fn spend(&mut self) -> Option<()> {
        self.remaining = self.remaining.checked_sub(1)?;
        Some(())
    }

    fn finish(&mut self, turn: Turn, actor: usize, left: u8) -> Option<bool> {
        match turn {
            Turn::Won => Some(actor == 0),
            Turn::Next(board) => self.prove(board, left),
            Turn::Choose(board, who, options) => {
                for group in options {
                    self.spend()?;
                    let mut next = board;
                    next.0[who].remove(group);
                    if self.finish(next.resolve(actor), actor, left)? == (who == 0) {
                        if who == 0
                            && let Some(trace) = self.trace
                        {
                            trace.graduation(board, actor, left, group);
                        }
                        return Some(who == 0);
                    }
                }
                Some(who != 0)
            }
        }
    }

    fn prove(&mut self, board: Board, left: u8) -> Option<bool> {
        if left == 1 {
            return Some(board.wins_now(0));
        }
        if left < 4 {
            return self.search(board, left);
        }
        if self.table.is_empty() {
            let capacity = if self.mode == Mode::Study {
                1 << 19
            } else if self.remaining >= 100_000_000 && self.mode == Mode::Responses {
                // Reuse more positions during long reserve attacks. Ordinary
                // reviews use the small table, including on mobile.
                1 << 18
            } else {
                CAPACITY
            };
            self.table.resize(capacity, Entry::default())
        }
        let key = index(board, self.table.len());
        let entry = self.table[key];
        // During the extension we also reuse shorter proofs for the same
        // player to move. An inconclusive attack never refutes a longer one.
        let shorter = matches!(
            self.mode,
            Mode::Extension | Mode::Formations | Mode::Responses | Mode::Study
        ) && entry.won
            && entry.depth < left
            && (left - entry.depth).is_multiple_of(2);
        // Only full-width studies can rule out a shorter attack this way.
        let longer = self.mode == Mode::Study
            && !entry.won
            && entry.depth > left
            && (entry.depth - left).is_multiple_of(2);
        if (entry.depth == left || shorter || longer) && entry.board == board {
            self.last[usize::from(left)] = entry.choice;
            return Some(entry.won);
        }
        // Try a short finish against each defense first. This keeps an easy
        // reply from consuming the budget needed for the best defense.
        if self.mode == Mode::Extension
            && left >= 7
            && left % 2 == 1
            && self.prove(board, left - 2)?
        {
            self.last[usize::from(left)] = self.last[usize::from(left - 2)];
            return Some(true);
        }
        let won = if matches!(self.mode, Mode::Formations | Mode::Responses) && left % 2 == 1 {
            self.attack(board, left)?
        } else {
            self.search(board, left)?
        };
        if self.mode != Mode::Study || self.table[key].depth <= left.max(6) {
            self.table[key] = Entry {
                board,
                depth: left,
                won,
                choice: self.last[usize::from(left)],
            };
        }
        Some(won)
    }

    // Only the attacking player ever uses a learned move. At short range
    // search every attack too. In both cases finish() still branches on
    // each graduation and search() tries all legal defenses.
    fn attack(&mut self, board: Board, left: u8) -> Option<bool> {
        if self.prove(board, 3)? {
            self.last[usize::from(left)] = self.last[3];
            return Some(true);
        }
        if self.mode == Mode::Responses {
            if board.0[0].cats == 0 && board.0[0].adults < 5 {
                return if left == PROMOTION_DEPTH
                    && board.0[0].before_promotion()
                    && board.0[1].adults == 0
                {
                    self.try_attacks(board, left, board.promotions())
                } else {
                    Some(false)
                };
            }
            self.try_attacks(board, left, board.responses())
        } else {
            let hints = super::formations::suggestions(board.0[0].cats);
            self.try_attacks(board, left, hints.iter().copied())
        }
    }

    fn try_attacks(
        &mut self,
        board: Board,
        left: u8,
        moves: impl Iterator<Item = (u8, u8)>,
    ) -> Option<bool> {
        let us = board.0[0];
        for (code, depth) in moves {
            let cat = code >= 64;
            let at = 1u64 << (code & 63);
            if board.occupied() & at != 0
                || (cat && !us.can_play_cat())
                || (!cat && !us.can_play_kitten())
            {
                continue;
            }
            self.spend()?;
            if self.finish(board.place(0, at, cat), 0, left.min(depth) - 1)? {
                self.last[usize::from(left)] = code;
                if let Some(trace) = self.trace {
                    trace.placement(board, left.min(depth), code);
                }
                return Some(true);
            }
        }
        Some(false)
    }

    fn search(&mut self, board: Board, left: u8) -> Option<bool> {
        // All calls end on the target's turn, so parity determines the actor.
        let actor = usize::from(left.is_multiple_of(2));
        let attackers = board.0[0].cats.count_ones();
        if attackers + u32::from(left.div_ceil(2)) < 3 {
            return Some(false);
        }
        let side = board.0[actor];
        if left >= 3 && board.wins_now(actor) {
            return Some(actor == 0);
        }
        if left >= 6 && self.mode == Mode::Study {
            return self.ordered(board, actor, left);
        }
        let empty = QUILT & !board.occupied();
        let near = neighbors(board.0[0].cats);
        // Try the last successful placement at this depth first. Then
        // prioritize the center and moves near the attacker's cats.
        let last = self.last[usize::from(left)];
        let preferred = 1u64 << (last & 63);
        for cat in [true, false] {
            if !(if cat {
                side.can_play_cat()
            } else {
                side.can_play_kitten()
            }) {
                continue;
            }
            let first = if (last >= 64) == cat {
                preferred & empty
            } else {
                0
            };
            let cells = empty & !first;
            for mut choices in [
                first,
                cells & CENTER,
                cells & near & INTERIOR & !CENTER,
                cells & INTERIOR & !near & !CENTER,
                cells & !INTERIOR & near,
                cells & !INTERIOR & !near,
            ] {
                while choices != 0 {
                    self.spend()?;
                    let at = take(&mut choices);
                    let turn = board.place(actor, at, cat);
                    // Beyond the full-width horizon, try threats and quiet
                    // interior cat moves. Restrict ONLY the attacking side.
                    // Every defender placement and manual option still counts.
                    if matches!(self.mode, Mode::Interior | Mode::Extension)
                        && actor == 0
                        && left >= if self.mode == Mode::Extension { 7 } else { 5 }
                        && (!cat || at & INTERIOR == 0)
                        && matches!(turn,Turn::Next(b) if !b.wins_now(0))
                    {
                        continue;
                    }
                    if self.finish(turn, actor, left - 1)? == (actor == 0) {
                        let code = at.trailing_zeros() as u8 + 64 * u8::from(cat);
                        self.last[usize::from(left)] = code;
                        if actor == 0
                            && let Some(trace) = self.trace
                        {
                            trace.placement(board, left, code);
                        }
                        return Some(actor == 0);
                    }
                }
            }
        }
        Some(actor != 0)
    }

    // The owner of a pending graduation need not be the player who placed.
    fn forces(&mut self, s: &GameState, target: u8, left: u8) -> Option<bool> {
        match s.phase {
            Phase::Finished { winner, .. } => Some(winner == target),
            Phase::Placement if left == 0 => Some(false),
            Phase::Placement => {
                debug_assert_eq!(s.turn == target, left % 2 == 1);
                self.prove(Board::from_state(s, target), left)
            }
            Phase::Graduation { .. } => {
                let attack = s.actor() == target;
                for a in s.choices() {
                    self.spend()?;
                    let next = s.apply(s.actor(), a.clone()).unwrap();
                    if self.forces(&next.state, target, left)? == attack {
                        // On the way back out, the outermost winning selection
                        // replaces any later selections from the same turn.
                        if attack {
                            if let Some(trace) = self.trace
                                && left <= trace.bound
                                && trace.at == s
                            {
                                let _ = trace.choice.set(a.clone());
                            }
                            self.graduation = Some(a);
                        }
                        return Some(attack);
                    }
                }
                Some(!attack)
            }
        }
    }
}

fn decode(code: u8) -> Action {
    Action::Place {
        kind: if code >= 64 { Kind::Cat } else { Kind::Kitten },
        x: (code % 8) as i8 - 1,
        y: ((code & 63) / 8) as i8 - 1,
    }
}

fn next(s: &GameState) -> u8 {
    if matches!(s.phase, Phase::Graduation { .. }) {
        1 - s.turn
    } else {
        s.turn
    }
}

// Each pass uses a separate budget so an expensive deep check cannot crowd
// out short proofs. A failed attacking search says nothing about the other
// player's chances. Only a successful proof can set the forced winner.
pub(super) fn solve(
    s: &GameState,
    candidates: &mut [Candidate],
    deep: bool,
    trace: Option<&Trace>,
) {
    let mut solver = Solver {
        trace,
        ..Default::default()
    };
    let mut order: Vec<usize> = (0..candidates.len()).collect();
    let count = u8::from(matches!(s.phase, Phase::Placement));
    if deep {
        solver.mode = Mode::Interior;
    }
    for depth in if deep { 7..=MAX_DEPTH } else { 0..=6 } {
        solver.remaining = match depth {
            0..=3 => 150_000,
            4..=6 => 1_000_000,
            7..=8 => 800_000,
            9 => 1_000_000,
            _ => 6_000_000,
        };
        if depth >= 7 {
            // Check the leading estimates first for a hidden refutation.
            if depth == 9 {
                order.sort_by(|&a, &b| {
                    super::utility(candidates[b].value, s.actor())
                        .total_cmp(&super::utility(candidates[a].value, s.actor()))
                });
            } else {
                order.sort_by_cached_key(|&i| {
                    let c = &candidates[i];
                    let p = &c.result.state;
                    let target = next(p) ^ u8::from(depth % 2 == 0);
                    let b = Board::from_state(p, target);
                    let cats = b.0[0].cats;
                    std::cmp::Reverse((
                        (cats & CENTER).count_ones(),
                        cats.count_ones(),
                        b.0[0].can_play_cat(),
                        (cats & INTERIOR).count_ones(),
                    ))
                })
            }
        }
        for &i in &order {
            if solver.remaining == 0 {
                break;
            }
            let c = &mut candidates[i];
            if c.forced.is_some() {
                continue;
            }
            let p = &c.result.state;
            let winner = if let Phase::Finished { winner, .. } = p.phase {
                winner
            } else {
                next(p) ^ u8::from(depth % 2 == 0)
            };
            if depth >= 7 {
                let b = Board::from_state(p, winner);
                let on = b.0[0].cats.count_ones();
                let minimum = match depth {
                    9 => 2,
                    10.. => 4,
                    _ => 3,
                };
                if on < minimum || (on == 2 && !b.0[0].can_play_cat()) {
                    continue;
                }
            }
            check(&mut solver, c, winner, depth, count);
        }
    }
    if deep {
        extend(s, candidates, trace);
    }
}

fn check(solver: &mut Solver, c: &mut Candidate, winner: u8, depth: u8, count: u8) {
    let p = &c.result.state;
    if solver.forces(p, winner, depth) == Some(true) {
        c.forced = Some(winner);
        c.plies = Some(count + depth);
        c.value = f64::from(1 - winner);
        if p.actor() == winner && matches!(p.phase, Phase::Graduation { .. }) {
            c.reply = solver.graduation.take();
        } else if depth > 0 && p.turn == winner && matches!(p.phase, Phase::Placement) {
            c.reply = super::tactics::winning_move(p)
                .or_else(|| (depth > 1).then(|| decode(solver.last[usize::from(depth)])));
        }
    }
}

// When at least nine in ten placements lose, a single missed proof can
// turn an inevitable defeat into a spurious blunder. Recheck the last
// defenses, and look for a counterattack in the leading surviving line.
fn extend(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    let actor = s.actor();
    if !matches!(s.phase, Phase::Placement) || candidates.iter().any(|c| c.forced == Some(actor)) {
        return;
    }
    let mut rest: Vec<_> = candidates
        .iter()
        .enumerate()
        .filter(|(_, c)| c.forced.is_none())
        .map(|(i, _)| i)
        .collect();
    if rest.is_empty() || rest.len() * 10 > candidates.len() {
        return;
    }
    rest.sort_by(|&a, &b| {
        super::utility(candidates[b].value, actor)
            .total_cmp(&super::utility(candidates[a].value, actor))
    });
    let mut solver = Solver {
        trace,
        remaining: 14_000_000,
        mode: Mode::Extension,
        ..Default::default()
    };
    // When the other losses all come from a short threat, look for a
    // winning counterattack. A deeper threat warrants rechecking the
    // unresolved defenses first, starting at the shortest extra horizon.
    if !candidates.iter().any(|c| c.plies.is_some_and(|n| n >= 8)) {
        let best = &mut candidates[rest[0]];
        let child = &best.result.state;
        let side = Board::from_state(child, actor).0[0];
        if side.cats.count_ones() >= 4
            && side.can_play_cat()
            && matches!(child.phase, Phase::Placement)
        {
            check(&mut solver, best, actor, 14, 1);
        }
        return;
    }
    for depth in [9, 11, 13] {
        for &i in &rest {
            if solver.remaining == 0 {
                return;
            }
            let c = &mut candidates[i];
            if c.forced.is_none() && matches!(c.result.state.phase, Phase::Placement) {
                check(&mut solver, c, 1 - actor, depth, 1);
            }
        }
    }
}

/// Try familiar attacking formations in otherwise unresolved positions.
/// Check leading candidates first, reserving work for both players. A hit
/// proposes moves to search and never supplies a result or a score.
pub(super) fn review_formations(
    s: &GameState,
    candidates: &mut [Candidate],
    trace: Option<&Trace>,
) {
    let count = u8::from(matches!(s.phase, Phase::Placement));
    // Check long attacks both on the move being graded and as replies.
    // An unrelated move cannot borrow the depth of a different attack.
    let root = if count == 1 {
        super::formations::suggestions(Board::from_state(s, s.actor()).0[0].cats)
    } else {
        &[]
    };
    for winner in [s.actor(), 1 - s.actor()] {
        let mut solver = Solver {
            trace,
            remaining: 4_000_000,
            mode: Mode::Formations,
            ..Default::default()
        };
        for c in &mut *candidates {
            if solver.remaining == 0 {
                break;
            }
            if c.forced.is_some() {
                continue;
            }
            let p = &c.result.state;
            let side = Board::from_state(p, winner).0[0];
            if side.cats.count_ones() < 2 {
                continue;
            }
            let attacks_next = next(p) == winner;
            let hint = if attacks_next {
                super::formations::suggestions(side.cats).first()
            } else {
                root.iter().find(|&&(code, _)| decode(code) == c.action)
            };
            let limit = hint.map_or(FORMATION_DEPTH, |&(_, d)| d.max(FORMATION_DEPTH));
            let mut depth = limit - u8::from(!attacks_next);
            loop {
                check(&mut solver, c, winner, depth, count);
                // Retain the longer proof if the search for a shorter one
                // fails or runs out of work.
                if c.plies != Some(count + depth) || depth <= 3 {
                    break;
                }
                depth -= 2;
            }
        }
    }
}

fn last_defenses(candidates: &[Candidate], attacker: u8) -> bool {
    let refuted = candidates
        .iter()
        .filter(|c| c.forced == Some(attacker))
        .count();
    refuted * 10 >= 9 * candidates.len()
}

// A deeper proof can depend on one quiet move at the edge. When the same
// position becomes the root, center-first ordering can exhaust the budget
// before reaching it. Retry in score order with no pruning on either side.
// Use the same nine-placement horizon on both sides of a difficult defense.
pub(super) fn review_tactics(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    if !matches!(s.phase, Phase::Placement) {
        return;
    }
    let actor = s.actor();
    let us = Board::from_state(s, actor).0[0];
    // Finding a counterattack does not make the other moves safe. Finish
    // checking the last few defenses even if one move already wins.
    for (winner, depth, retry) in [
        (1 - actor, 9, last_defenses(candidates, 1 - actor)),
        (actor, 8, us.cats.count_ones() >= 4 && us.can_play_cat()),
    ] {
        if !retry {
            continue;
        }
        let mut solver = Solver {
            trace,
            remaining: 3_200_000,
            ..Default::default()
        };
        for c in &mut *candidates {
            if solver.remaining == 0 {
                break;
            }
            // A learned attack may win much later than a quiet move
            // this full-width pass can see. Keep the tighter deadline.
            if c.forced.is_none()
                || (c.forced == Some(winner) && c.plies.is_some_and(|n| n > depth + 1))
            {
                check(&mut solver, c, winner, depth, 1);
            }
        }
    }
}

// A promising defense can lose just as surely as the recorded move. When
// we find a long losing line, try responses learned by checking whole sets
// of defenses. Keep this budget separate so the extra suggestions cannot
// displace a proof from the main search.
pub(super) fn review_defenses(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    let attacker = 1 - s.actor();
    if !matches!(s.phase, Phase::Placement) {
        return;
    }
    let longest = candidates
        .iter()
        .filter(|c| c.forced == Some(attacker))
        .filter_map(|c| c.plies)
        .max()
        .unwrap_or(0);
    // A large reserve can support an attack even if the last active
    // adult was just pushed to the edge. Try the long hints directly.
    let attacking_side = Board::from_state(s, attacker).0[0];
    if longest < 6 && attacking_side.adults < 5 {
        return;
    }
    let mut solver = Solver {
        mode: Mode::Responses,
        trace,
        remaining: 18_000_000,
        ..Default::default()
    };
    let mut extended = false;
    // Check unresolved moves before looking for quicker refutations.
    for status in [None, Some(attacker)] {
        for c in &mut *candidates {
            if solver.remaining == 0 {
                return;
            }
            if c.forced != status || c.plies.is_some_and(|n| n <= 6) {
                continue;
            }
            let p = &c.result.state;
            let depth = if matches!(p.phase, Phase::Graduation { .. }) {
                // The pending choice changes the cats that will be on the
                // quilt. Resolve it before looking up a suggested attack.
                longest.saturating_sub(1).max(7)
            } else {
                let board = Board::from_state(p, attacker);
                if board.0[0].cats == 0 && attacking_side.cats == 0 {
                    continue;
                }
                let Some((_, depth)) = board.responses().next() else {
                    continue;
                };
                depth
            };
            if !extended && longest < 6 && depth < 11 {
                continue;
            }
            // A longer training example must not hide a quicker attack.
            // The opponent gets one fewer turn on this second attempt.
            let bound = c.plies.map_or(depth, |n| depth.min(n - 3));
            if status.is_none() && bound > 11 {
                check(&mut solver, c, attacker, 11, 1);
                if c.forced.is_some() {
                    continue;
                }
            }
            check(&mut solver, c, attacker, bound, 1);
            // When a leading defense survives eleven placements and then
            // fails, give the alternatives a chance to meet the longer
            // deadline. Only extend once and only for a verified threat.
            if status.is_none() && bound > 11 && !extended && c.forced.is_some() {
                solver.remaining += 90_000_000;
                extended = true;
            }
        }
    }
}

// A forced win provides a deadline for checking the other choices. Try
// learned replies first, then spend an independent budget looking for new
// attacks. Keep the original winner first when another move ties its bound.
pub(super) fn review_alternatives(
    s: &GameState,
    candidates: &mut [Candidate],
    trace: Option<&Trace>,
) {
    let actor = s.actor();
    let Some(limit) = candidates
        .first()
        .filter(|c| c.forced == Some(actor))
        .and_then(|c| c.plies)
    else {
        return;
    };
    let cost = u8::from(matches!(s.phase, Phase::Placement));
    let depth = limit - cost;
    if depth <= 6 || !candidates.iter().any(|c| c.forced.is_none()) {
        return;
    }
    for (mode, remaining) in [
        (Mode::Responses, 20_000_000),
        (verification_mode(depth), 6_000_000),
    ] {
        let mut solver = Solver {
            mode,
            remaining,
            trace,
            ..Default::default()
        };
        for c in &mut *candidates {
            if solver.remaining == 0 {
                break;
            }
            if c.forced.is_none() {
                check(&mut solver, c, actor, depth, cost);
            }
        }
    }
    super::order(candidates, actor);
}

// The selective passes can miss an attack that starts with every cat in
// reserve, or with a quiet move near the edge. Check the leading defenses
// in score order, allowing every reply for seven more placements. Give
// positions with three adult cats available (on or off the board) more
// time. Even with fewer adults the opponent may promote during the line.
pub(super) fn review_replies(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    if !matches!(s.phase, Phase::Placement) {
        return;
    }
    let actor = s.actor();
    let attacker = 1 - actor;
    let [us, them] = Board::from_state(s, actor).0;
    let budget = if them.adults >= 3 {
        12_000_000
    } else {
        800_000
    };
    // Once an eight-placement loss is visible, check the surviving
    // defenses one turn further. Select only attacking ideas on the
    // first pass, then allow quiet attacks as well. Both passes must
    // answer every legal defense to establish a win.
    for (depth, mode, remaining) in [
        (7, Mode::Full, budget),
        (9, Mode::Extension, 14_000_000),
        (9, Mode::Full, 6_000_000),
    ] {
        if depth > 7
            && !candidates
                .iter()
                .any(|c| c.forced == Some(attacker) && c.plies.is_some_and(|n| n >= 8))
        {
            break;
        }
        // A single difficult defense can use up the entire extension.
        // When only a few survive, give each one a separate allowance.
        // Still share the table and cap work spent shortening known wins.
        let separate = mode == Mode::Extension && last_defenses(candidates, attacker);
        let mut solver = Solver {
            mode,
            remaining,
            trace,
            ..Default::default()
        };
        for c in &mut *candidates {
            if separate && c.forced.is_none() {
                let shared = solver.remaining;
                solver.remaining = 16_000_000;
                check(&mut solver, c, attacker, depth, 1);
                solver.remaining = shared;
            } else if solver.remaining > 0
                && (c.forced.is_none()
                    || (c.forced == Some(attacker) && c.plies.is_some_and(|n| n > depth + 1)))
            {
                check(&mut solver, c, attacker, depth, 1);
            }
        }
    }
    super::order(candidates, actor);
    // A sound defense may itself force a win. Test the new leader with
    // its own budget even if the attack starts from an empty quilt.
    if let Some(best) = candidates.first_mut()
        && best.forced.is_none()
        && us.adults >= 3
    {
        for (depth, mode, remaining) in
            [(8, Mode::Full, 1_600_000), (10, Mode::Extension, 6_000_000)]
        {
            let mut solver = Solver {
                mode,
                remaining,
                trace,
                ..Default::default()
            };
            check(&mut solver, best, actor, depth, 1);
            if best.forced.is_some() {
                break;
            }
        }
    }
}

// In unfamiliar positions, also try the leading statistical suggestion.
// The solver can use formations after each opposing reply.
fn first_cat(s: &GameState, best: &mut Candidate, trace: Option<&Trace>) {
    if !matches!(
        best.action,
        Action::Place {
            kind: Kind::Cat,
            ..
        }
    ) || best.forced.is_some()
    {
        return;
    }
    let mut solver = Solver {
        mode: Mode::Responses,
        remaining: 100_000_000,
        trace,
        ..Default::default()
    };
    check(&mut solver, best, s.actor(), 14, 1);
}

fn first_cat_reply(p: &GameState, trace: Option<&Trace>) -> Option<(Action, u8)> {
    if !matches!(p.phase, Phase::Placement) {
        return None;
    }
    // Unassisted search supplies the candidate without recursing into
    // the reserve check. Retain the trace for later replay of a proof.
    let mut reply = super::ranked(p, 10_000, false, trace).into_iter().next()?;
    first_cat(p, &mut reply, trace);
    (reply.forced == Some(p.turn)).then_some((reply.action, reply.plies?))
}

// A promotion can more than double the number of replies on subsequent
// turns. Test the smaller branches first. Give the others more time if
// a threat is verified. No candidate inherits a different move's proof.
fn first_cat_defenses(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    let actor = s.actor();
    let before = Board::from_state(s, actor).0[0];
    let mut solver = Solver {
        mode: Mode::Responses,
        trace,
        remaining: 18_000_000,
        ..Default::default()
    };
    let mut extended = false;
    for promoted in [false, true] {
        for c in &mut *candidates {
            if c.forced.is_some() || solver.remaining == 0 {
                continue;
            }
            let p = &c.result.state;
            let after = Board::from_state(p, 1 - actor);
            if (after.0[1].adults > before.adults) != promoted {
                continue;
            }
            let limit = if matches!(p.phase, Phase::Graduation { .. }) {
                FORMATION_DEPTH
            } else if let Some((_, d)) = after.responses().next() {
                d
            } else {
                continue;
            };
            check(&mut solver, c, 1 - actor, limit, 1);
            if !extended && c.forced.is_some() {
                solver.remaining += 130_000_000;
                extended = true;
            }
        }
    }
    super::order(candidates, actor);
    if let Some(best) = candidates.first_mut()
        && best.forced.is_none()
        && let Some((reply, limit)) = first_cat_reply(&best.result.state, trace)
    {
        best.forced = Some(1 - actor);
        best.plies = Some(limit + 1);
        best.value = f64::from(actor);
        best.reply = Some(reply);
    }
}

fn reserve_attacks(
    solver: &mut Solver,
    candidates: &mut [Candidate],
    actor: u8,
    hints: impl Iterator<Item = (u8, u8)>,
) {
    for (code, depth) in hints {
        let action = decode(code);
        if let Some(c) = candidates
            .iter_mut()
            .find(|c| c.forced.is_none() && c.action == action)
        {
            check(solver, c, actor, depth - 1, 1);
        }
    }
}

// A single response can be learned at several horizons. Recheck long
// proofs with a shorter limit, independently of the earlier search budget.
pub(super) fn shorten(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    if !matches!(s.phase, Phase::Placement)
        || !candidates.iter().any(|c| matches!(c.plies, Some(19..)))
    {
        return;
    }
    let mut solver = Solver {
        mode: Mode::Responses,
        trace,
        remaining: 8_000_000,
        ..Default::default()
    };
    for c in &mut *candidates {
        if let (Some(winner), Some(19..)) = (c.forced, c.plies) {
            let depth = if winner == s.actor() { 16 } else { 17 };
            check(&mut solver, c, winner, depth, 1);
        }
    }
    super::order(candidates, s.actor());
}

// Check both sides of a change in reserves. A graduation or an ejection
// can suddenly make a cat available, even if no adult pair was visible.
pub(super) fn review_reserves(s: &GameState, candidates: &mut [Candidate], trace: Option<&Trace>) {
    if !matches!(s.phase, Phase::Placement) {
        return;
    }
    let actor = s.actor();
    let board = Board::from_state(s, actor);
    let [us, them] = board.0;
    if them.adults >= 5 && them.cats == 0 {
        first_cat_defenses(s, candidates, trace);
    }
    let mut solver = Solver {
        mode: Mode::Responses,
        trace,
        remaining: 140_000_000,
        ..Default::default()
    };
    if us.adults >= 5 && us.cats == 0 {
        reserve_attacks(&mut solver, candidates, actor, board.responses());
        if let Some(best) = candidates.first_mut() {
            first_cat(s, best, trace);
        }
    } else if us.adults >= 5
        && (us.cats.count_ones() + 1 >= u32::from(us.adults)
            || board
                .responses()
                .next()
                .is_some_and(|(_, d)| d >= FORMATION_DEPTH))
    {
        // Try a retrieval or the last cat. A long forcing attack can
        // also exploit an opponent's empty reserve before they restock.
        solver.remaining = 12_000_000;
        reserve_attacks(&mut solver, candidates, actor, board.responses());
    } else if us.before_promotion() && them.adults == 0 {
        // Search back through the graduation, so the move enabling the
        // combination gets the same verdict as the position it creates.
        reserve_attacks(&mut solver, candidates, actor, board.promotions());
    } else if them.before_promotion() && us.adults == 0 {
        for c in &mut *candidates {
            let p = &c.result.state;
            if c.forced.is_none()
                && matches!(p.phase, Phase::Placement)
                && Board::from_state(p, 1 - actor)
                    .promotions()
                    .next()
                    .is_some()
            {
                check(&mut solver, c, 1 - actor, PROMOTION_DEPTH, 1);
            }
        }
    } else if them.adults < 5 || them.cats != 0 {
        return;
    }
    super::order(candidates, actor);
}

/// Full-width search for offline strategy verification. Resolve the shortest
/// horizon first and use rules order for ties, independently of the scores.
/// No such search runs in a request handler. Returns None if the requested
/// horizon exceeds 21 further placements after the current action.
pub fn winning_action(s: &GameState, limit: u8) -> Option<(Action, u8)> {
    let actor = s.actor();
    let cost = u8::from(matches!(s.phase, Phase::Placement));
    let remaining = limit.checked_sub(cost)?;
    if remaining > PROOF_DEPTH || matches!(s.phase, Phase::Finished { .. }) {
        return None;
    }
    let mut engine = Solver {
        remaining: usize::MAX,
        ..Default::default()
    };
    let actions = s
        .choices()
        .into_iter()
        .map(|a| {
            let next = s.apply(actor, a.clone()).unwrap().state;
            (a, next)
        })
        .collect::<Vec<_>>();
    for d in 0..=remaining {
        // Start with the small table for short tactics. For a larger
        // tree, order the inner search by threats, keeping the exact
        // depth and the original rules order for the root action.
        if d == 10 {
            engine.mode = Mode::Study;
            engine.table = Vec::new();
        }
        for (a, child) in &actions {
            if d != 0 && (next(child) == actor) != (d % 2 == 1) {
                continue;
            }
            if engine.forces(child, actor, d)? {
                return Some((a.clone(), d + cost));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    // Map group IDs through the actual game. Each decision, including the
    // choice of an adult to retrieve from a full board, must be available
    // to the same person in the compact search.
    fn compare(state: &GameState, turn: Turn, actor: usize) -> bool {
        match turn {
            Turn::Won => {
                assert!(
                    matches!(state.phase, Phase::Finished{winner,..} if winner as usize==actor)
                );
                true
            }
            Turn::Next(board) => {
                assert!(matches!(state.phase, Phase::Placement));
                assert_eq!(state.turn as usize, 1 - actor);
                assert_eq!(Board::from_state(state, 0), board);
                false
            }
            Turn::Choose(board, who, mut options) => {
                assert!(matches!(state.phase, Phase::Graduation { .. }));
                assert_eq!(state.actor() as usize, who);
                assert_eq!(board, Board::from_state(state, 0));
                let mut wins = who != actor;
                for action in state.choices() {
                    let Action::Graduate { ref pieces } = action else {
                        unreachable!()
                    };
                    let mask = pieces.iter().fold(0, |mask, &id| {
                        let at = state.pieces[id as usize].pos.unwrap();
                        mask | (1 << (at.x + 8 * at.y + 9))
                    });
                    let i = options.iter().position(|&b| b == mask).unwrap();
                    let mut child = board;
                    child.0[who].remove(options.swap_remove(i));
                    let next = state.apply(state.actor(), action).unwrap().state;
                    let won = compare(&next, child.resolve(actor), actor);
                    if who == actor {
                        wins |= won
                    } else {
                        wins &= won
                    }
                }
                assert!(options.is_empty());
                wins
            }
        }
    }

    #[test]
    fn all_placements_and_choices_agree_with_game_rules() {
        let mut seed = 581u64;
        for first in 0..32 {
            let mut state = GameState::new(first % 2);
            for _ in 0..100 {
                if matches!(state.phase, Phase::Finished { .. }) {
                    break;
                }
                let mut actions = state.choices();
                if matches!(state.phase, Phase::Placement) {
                    let b = Board::from_state(&state, 0);
                    let actor = state.turn as usize;
                    let mut can_win = false;
                    for action in &actions {
                        let Action::Place { kind, x, y } = *action else {
                            unreachable!()
                        };
                        let next = state.apply(state.turn, action.clone()).unwrap().state;
                        let turn = b.place(actor, 1 << (x + 8 * y + 9), kind == Kind::Cat);
                        can_win |= compare(&next, turn, actor);
                    }
                    assert_eq!(can_win, b.wins_now(actor));
                }
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let a = actions.swap_remove((seed >> 32) as usize % actions.len());
                state = state.apply(state.actor(), a).unwrap().state;
            }
        }
    }

    #[test]
    fn immediate_wins_cover_every_pair_and_blocked_gap() {
        let mut a = QUILT;
        while a != 0 {
            let p = take(&mut a);
            let mut b = a;
            while b != 0 {
                let q = take(&mut b);
                let cats = p | q;
                // Keep a gap open while blocking one or both outward nudges.
                let mut supports = 0;
                for d in AXES {
                    let gap = (cats << d) & (cats >> d) & QUILT;
                    supports |= (gap << (2 * d)) | (gap >> (2 * d));
                }
                for blocked in [
                    0,
                    neighbors(p),
                    neighbors(q),
                    supports,
                    supports & neighbors(p),
                    supports & neighbors(q),
                ] {
                    let mut board = Board::default();
                    board.0[0] = Side {
                        all: cats,
                        cats,
                        adults: 3,
                    };
                    board.0[1].all = blocked & QUILT & !cats;
                    let mut cells = QUILT & !board.occupied();
                    let mut expected = false;
                    while cells != 0 {
                        if matches!(board.place(0, take(&mut cells), true), Turn::Won) {
                            expected = true;
                            break;
                        }
                    }
                    assert_eq!(board.wins_now(0), expected, "{board:?}");
                }
            }
        }
    }

    #[test]
    fn incomplete_defense_never_certifies_a_win() {
        let mut s = GameState::new(0);
        let mut engine = Solver::default();
        assert_eq!(engine.forces(&s, 1, 6), None);
        // The fixture reaches a position where C4 sets up a win but
        // certifying it requires checking every kitten and retrieval.
        for token in include_str!("../../tests/fixtures/prevention.game")
            .split_whitespace()
            .take(51)
            .chain(["cC4"])
        {
            let [kind, x, y] = *token.as_bytes() else {
                panic!()
            };
            let a = Action::Place {
                kind: if kind == b'c' {
                    Kind::Cat
                } else {
                    Kind::Kitten
                },
                x: (x - b'A') as i8,
                y: (y - b'1') as i8,
            };
            s = s.apply(s.actor(), a).unwrap().state;
        }
        engine.remaining = 12;
        assert_eq!(engine.forces(&s, 1, 2), None);
        engine.remaining = 10000;
        assert_eq!(engine.forces(&s, 1, 2), Some(true));
    }
}
