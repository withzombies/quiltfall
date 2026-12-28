use quiltfall::{
    analysis::{estimate, evaluate, evaluate_with_previous, search, search_unassisted},
    game::{Action, GameState, Kind, Phase, Pos},
};

fn pair(owner: u8) -> GameState {
    let mut game = GameState::new(0);
    for i in 0..3 {
        let piece = &mut game.pieces[8 * owner as usize + i];
        piece.kind = Kind::Cat;
        if i < 2 {
            piece.pos = Some(Pos { x: i as i8, y: 0 });
        }
    }
    game
}

#[test]
fn wins_and_avoidable_losses_override_estimates() {
    let win = pair(0);
    let action = Action::Place {
        kind: Kind::Cat,
        x: 2,
        y: 0,
    };
    let result = evaluate(&win, action.clone()).unwrap();
    assert_eq!(result.grade, "Best");
    assert_eq!(result.forced, Some(0));
    assert_eq!(result.suggested, action);
    let defense = pair(1);
    let lost = evaluate(
        &defense,
        Action::Place {
            kind: Kind::Kitten,
            x: 4,
            y: 4,
        },
    )
    .unwrap();
    assert_eq!(lost.grade, "Blunder");
    assert_eq!(lost.played_forced, Some(1));
    assert_eq!(lost.forced, None);
    assert_eq!(
        lost.suggested,
        Action::Place {
            kind: Kind::Kitten,
            x: 2,
            y: 0
        }
    );
    assert!(defense.apply(0, lost.suggested).is_ok());
}

#[test]
fn symmetric_model_and_search() {
    let a = pair(0);
    let mut b = pair(1);
    b.turn = 1;
    assert!((estimate(&a) + estimate(&b) - 1.).abs() < 1e-10);
    let a = search(&a, 500);
    let b = search(&b, 500);
    assert_eq!(a.len(), 68);
    assert_eq!(a.len(), b.len());
    for left in a {
        let right = b.iter().find(|r| r.action == left.action).unwrap();
        assert!((left.value + right.value - 1.).abs() < 1e-9);
    }
}

#[test]
fn opponent_graduations_use_owner_and_accept_reverse_piece_order() {
    let mut g = GameState::new(0);
    for i in 0..4 {
        g.pieces[8 + i].pos = Some(Pos { x: i as i8, y: 2 });
    }
    g.phase = Phase::Graduation {
        options: vec![vec![8, 9, 10], vec![9, 10, 11]],
    };
    assert_eq!(g.actor(), 1);
    let result = evaluate(
        &g,
        Action::Graduate {
            pieces: vec![10, 9, 8],
        },
    )
    .unwrap();
    assert!(result.score <= result.played_score);
    assert!(g.apply(1, result.suggested).is_ok());
    assert_eq!(result.state.turn, 1);
}

#[test]
fn eight_cats_is_proven_and_unavailable_kinds_are_excluded() {
    let mut g = GameState::new(0);
    for (i, p) in g.pieces[..8].iter_mut().enumerate() {
        p.kind = Kind::Cat;
        if i != 7 {
            p.pos = Some(Pos {
                x: (i % 3 * 2) as i8,
                y: (i / 3 * 2) as i8,
            });
        }
    }
    let moves = search(&g, 1000);
    assert_eq!(moves.len(), 29);
    assert!(moves.iter().any(|c| c.forced == Some(0)
        && matches!(&c.result.state.phase,Phase::Finished{reason,..} if reason=="eight_cats")));
}

// Prevention mirror, seed 100007874. Each position is reached through the
// authoritative rules rather than constructing a hand-picked pool.
fn notation(code: &str) -> Action {
    if let Some(ids) = code.strip_prefix('g') {
        return Action::Graduate {
            pieces: ids.split('.').map(|id| id.parse().unwrap()).collect(),
        };
    }
    let [kind, x, y] = *code.as_bytes() else {
        panic!("invalid placement")
    };
    Action::Place {
        kind: match kind {
            b'k' => Kind::Kitten,
            b'c' => Kind::Cat,
            _ => panic!("invalid piece"),
        },
        x: (x - b'A') as i8,
        y: (y - b'1') as i8,
    }
}

fn position(n: usize) -> GameState {
    include_str!("fixtures/prevention.game")
        .split_whitespace()
        .take(n)
        .fold(GameState::new(0), |s, a| {
            s.apply(s.actor(), notation(a)).unwrap().state
        })
}

#[test]
fn distinguishes_next_turn_graduations_from_immediate_gains() {
    use quiltfall::analysis::replies;
    let s = position(33);
    let grade = evaluate(&s, notation("kE3")).unwrap();
    let risk = grade.played_replies.unwrap();
    assert_eq!(
        (risk.legal, risk.graduations, risk.most_cats_gained),
        (60, 4, 3)
    );
    assert_eq!(risk.graduation_move, Some(notation("kA1")));
    // A move can be preferred overall while still allowing a smaller gain.
    let alternative = grade.suggested_replies.unwrap();
    assert!(alternative.most_cats_gained < risk.most_cats_gained);
    assert!(alternative.graduations < risk.graduations);
    for code in ["kD3", "cD3"] {
        let after = s.apply(1, notation(code)).unwrap().state;
        let safe = replies(&after).unwrap();
        assert_eq!((safe.legal, safe.graduations), (28, 0));
    }
    let s = position(40);
    let grade = evaluate(&s, notation("kC5")).unwrap();
    let risk = grade.played_replies.unwrap();
    assert_eq!(risk.graduation_move, Some(notation("kB4")));
    let cat = s.apply(0, notation("cC5")).unwrap().state;
    assert_eq!(replies(&cat).unwrap().graduations, 0);
    // Preventing a promotion is useful, but there is a longer forced win.
    assert_eq!(grade.forced, Some(0));
    assert_eq!(grade.forced_in, Some(9));
    assert!(grade.winning_choices.contains(&notation("cD3")));
    assert!(grade.winning_choices.contains(&notation("cD5")));
}

#[test]
fn a_threat_is_not_a_forced_win() {
    use quiltfall::analysis::replies;
    let d3 = position(41).apply(1, notation("cD3")).unwrap().state;
    let stats = replies(&d3).unwrap();
    assert_eq!((stats.legal, stats.wins), (28, 0));
    let defense = d3.apply(0, notation("cC3")).unwrap().state;
    assert_eq!(replies(&defense).unwrap().wins, 0);
    let missed = d3.apply(0, notation("cE1")).unwrap().state;
    assert!(matches!(
        missed.apply(1, notation("cA2")).unwrap().state.phase,
        Phase::Finished { winner: 1, .. }
    ));
}

#[test]
fn pinning_the_cats_to_the_edge_can_force_a_long_win() {
    let s = position(44);
    let grade = evaluate(&s, notation("cC4")).unwrap();
    assert_eq!((grade.forced, grade.forced_in), (Some(0), Some(15)));
    assert_eq!(grade.played_forced, None);
    assert_eq!(grade.grade, "Blunder");
    assert_eq!(grade.suggested, notation("cD4"));
    let p = grade.played_replies.unwrap();
    let b = grade.suggested_replies.unwrap();
    assert_eq!((p.legal, p.graduations, p.threats), (54, 1, 6));
    assert_eq!((b.legal, b.graduations, b.threats), (54, 0, 1));

    let defenses = search(&grade.state, 10_000);
    assert_eq!(defenses.len(), 54);
    assert!(defenses.iter().all(|m| m.forced == Some(0)));
    for (code, answer) in [("cC3", "cD3"), ("cE3", "cD4")] {
        let m = defenses
            .iter()
            .find(|m| m.action == notation(code))
            .unwrap();
        assert_eq!(m.reply, Some(notation(answer)));
        assert_eq!(m.plies, Some(14));
    }

    // Identical attacking cats, different defense. A suggested attack
    // must be refuted when it leaves an immediate win for the other side.
    let mut changed = s;
    changed.pieces[8].pos = Some(Pos { x: 0, y: 0 });
    changed.pieces[11].pos = Some(Pos { x: 1, y: 0 });
    let lost = evaluate(&changed, notation("cD4")).unwrap();
    assert_eq!(lost.played_forced, Some(1));
    assert_eq!(lost.played_forced_in, Some(2));
}

#[test]
fn patterns_find_more_winning_choices_in_a_held_out_game() {
    // Game 30 was excluded from the training trajectories.
    let s = played_line(
        "kF6 kF5 kB5 kD6 kE5 kA1 kB2 kC4 kD3 kC3 kB4 kD4 kD3 kC3 kD4 kB5
         kC5 kD4 kC2 kE5 kB4 kC5 kD4 kB4 kE5 kD4 kC3 kC2 kB5 kC4 cC3 kB5",
    );
    let baseline = search_unassisted(&s, 10_000);
    let candidates = search(&s, 10_000);
    for code in ["cC4", "cC2", "cB3", "cC5"] {
        let a = notation(code);
        let previous = baseline.iter().find(|m| m.action == a).unwrap();
        let found = candidates.iter().find(|m| m.action == a).unwrap();
        assert_eq!(previous.forced, None);
        assert_eq!((found.forced, found.plies), (Some(0), Some(9)));
    }
}

#[test]
fn the_only_winning_move_survives_every_defense() {
    let s = position(57);
    let moves = search(&s, 10_000);
    assert_eq!(moves.len(), 28);
    let best = &moves[0];
    assert_eq!(best.action, notation("cE3"));
    assert_eq!((best.forced, best.plies), (Some(1), Some(13)));
    assert!(moves[1..].iter().all(|m| m.forced == Some(0)));
    assert_eq!(best.result.state.choices().len(), 56);
}

#[test]
fn learned_attack_changes_the_top_move_outside_the_replay_library() {
    // Opening 60 in examples/paired.rs. Both engines reach this same board.
    let s = played_line(
        "kF3 kB6 kF6 kE2 kC4 kE6 kB5 kD4 kE5 kD4 kD3 kD2 kE4 kD5
         kD4 kB4 kD5 kA1 kE2 cD3 cC3 cB5 kB2 kE2 kD3 kC4 kD4 kB3
         cD3 cE5 kC4 kD4 cE2 kC3 kD3 cC3 cC4 cD4 cD3 cC3 cE4 cD5 cA2",
    );
    let review = evaluate(&s, notation("cB2")).unwrap();
    assert_eq!(review.suggested, notation("cC2"));
    assert_eq!((review.forced, review.forced_in), (Some(1), Some(11)));
    assert_eq!(review.state.choices().len(), 30);
}

#[test]
fn separating_cats_must_also_cover_the_counterattack() {
    // Games 57 and 58 share this board. Sage won the game after D4, but
    // Peach missed a winning reply. D3 splits the same cats and covers it.
    let s = played_line(include_str!("fixtures/separation.game"));
    let moves = search(&s, 10_000);
    assert_eq!(moves.len(), 54);
    assert_eq!(moves[0].action, notation("cD3"));
    assert_eq!((moves[0].forced, moves[0].plies), (Some(1), Some(17)));
    assert!(moves[1..].iter().all(|m| m.forced == Some(0)));
    for (defense, attack, placements) in [
        ("cC2", "cD1", 10),
        ("cD4", "cD3", 12),
        ("cD1", "cC2", 14),
        ("cE4", "cC4", 16),
    ] {
        let m = moves
            .iter()
            .find(|m| m.action == notation(defense))
            .unwrap();
        assert_eq!(m.reply, Some(notation(attack)));
        assert_eq!(m.plies, Some(placements));
    }

    let response = s.apply(1, notation("cD4")).unwrap().state;
    let review = evaluate(&response, notation("cC3")).unwrap();
    assert_eq!(review.suggested, notation("cD3"));
    assert_eq!((review.forced, review.forced_in), (Some(0), Some(11)));
    assert_eq!(review.state.choices().len(), 50);
    assert_eq!(review.grade, "Blunder");
}

#[test]
fn a_long_attack_is_visible_before_and_after_the_placement() {
    let prefix = include_str!("fixtures/separation.game").trim();
    let before = played_line(prefix.strip_suffix(" cC3").unwrap());
    let opening = evaluate(&before, notation("cC3")).unwrap();
    assert_eq!((opening.grade, opening.loss), ("Forced loss", 0.));
    assert_eq!((opening.forced, opening.alternatives), (Some(1), 28));
    assert_eq!(opening.played_forced, Some(1));
    assert_eq!(opening.played_forced_in, Some(18));
    assert_eq!(opening.forcing_reply, Some(notation("cD3")));

    let s = played_line(prefix).apply(1, notation("cD3")).unwrap().state;
    let replies = search(&s, 10_000);
    assert_eq!(replies.len(), 26);
    assert!(replies.iter().all(|c| c.forced == Some(1)));
    assert_eq!(replies[0].plies, Some(16));
    assert_eq!(replies[0].action, notation("cD5"));
}

#[test]
fn checking_defensive_replies_can_save_a_move_or_rule_out_every_escape() {
    // In game 24 the old suggestion E5 also loses. Twelve leading estimates
    // all have refutations, but six moves hold through the same deadline.
    let examples = include_str!("../examples/proof/defenses.txt");
    let position = |row| {
        let (_, line) = examples.lines().nth(row).unwrap().split_once(' ').unwrap();
        played_line(line)
    };
    let s = position(4);
    let moves = search(&s, 10_000);
    assert_eq!(moves.iter().filter(|m| m.forced.is_none()).count(), 6);
    assert_eq!(moves[0].forced, None);
    assert_eq!(moves[0].action, notation("kA1"));
    let e5 = moves.iter().find(|m| m.action == notation("cE5")).unwrap();
    assert_eq!((e5.forced, e5.plies), (Some(0), Some(10)));

    // Game 30 had 49 apparent escapes, all losing against correct play.
    let moves = search(&position(5), 10_000);
    assert_eq!(moves.len(), 62);
    assert!(moves.iter().all(|m| m.forced == Some(0)));

    // After Peach plays E3 in game 23, Sage's F6 gives Peach a choice
    // of groups. Looking up the formation before that choice misses F6.
    let moves = search(&position(28), 10_000);
    assert_eq!(moves.len(), 60);
    assert!(moves.iter().all(|m| m.forced == Some(0)));
    let f6 = moves.iter().find(|m| m.action == notation("cF6")).unwrap();
    assert_eq!(f6.plies, Some(10));
    assert!(matches!(f6.reply, Some(Action::Graduate { .. })));

    // In game 32 the first 13 refutations take only six placements.
    // The other 14 defenses need a longer reply.
    let moves = search(&position(32), 10_000);
    assert_eq!(moves.len(), 27);
    assert!(moves.iter().all(|m| m.forced == Some(0)));
    assert_eq!(moves[0].plies, Some(8));
}

#[test]
fn fork_proofs_cover_every_defense_including_retrievals() {
    for (n, setup) in [(47, "cC3"), (52, "cC4"), (61, "cC3"), (62, "cD3")] {
        let s = position(n - 1);
        let player = s.actor();
        let all = search(&s, 500);
        assert_eq!(all[0].forced, Some(player));
        assert_eq!(all[0].action, notation(setup));
        if n == 61 {
            assert_eq!(
                all.iter()
                    .filter(|a| a.forced == Some(player) && a.plies == Some(3))
                    .count(),
                2
            );
            assert!(
                all.iter()
                    .any(|a| a.action == notation("cD3") && a.forced == Some(player))
            );
        }
    }
    let a = evaluate(&position(60), notation("cE4")).unwrap();
    assert_eq!((a.forced, a.played_forced), (Some(0), Some(1)));
    assert_eq!((a.grade, a.loss), ("Blunder", 100.));
    assert_eq!(a.forcing_reply, Some(notation("cD3")));
    assert_eq!(a.winning_reply, None);
    let s = position(62);
    assert_eq!(s.choices().len(), 52);
    for defense in s.choices() {
        let after = s.apply(0, defense).unwrap().state;
        assert!(after.choices().into_iter().any(|a| matches!(
            after.apply(1, a).unwrap().state.phase,
            Phase::Finished { winner: 1, .. }
        )));
    }
    assert!(matches!(
        position(64).phase,
        Phase::Finished { winner: 1, .. }
    ));
}

#[test]
fn giving_the_opponent_a_cat_on_f3_changes_their_winning_move() {
    let s = position(49);
    let choices = search(&s, 10_000);
    assert_eq!(choices.len(), 26);
    assert_eq!(choices[0].action, notation("cC1"));
    assert_eq!(choices[0].forced, None);
    assert!(choices[1..].iter().all(|m| m.forced == Some(0)));
    for (code, answer, limit) in [("cD3", "kF4", 22), ("cC3", "kF1", 16)] {
        let m = choices.iter().find(|m| m.action == notation(code)).unwrap();
        assert_eq!(
            (m.reply.clone(), m.plies),
            (Some(notation(answer)), Some(limit))
        );
    }

    // C1 leaves the cat on E3. F4 no longer returns either adult and
    // Peach cannot play a cat in response to Sage's fork on C3.
    let after_c1 = &choices[0].result.state;
    let f4 = evaluate(after_c1, notation("kF4")).unwrap();
    assert_eq!((f4.played_forced, f4.played_forced_in), (Some(1), Some(4)));
    assert_eq!(f4.forcing_reply, Some(notation("cC3")));
    let after_f4 = after_c1.apply(0, notation("kF4")).unwrap().state;
    let fork = after_f4.apply(1, notation("cC3")).unwrap().state;
    assert_eq!(fork.choices().len(), 23);
    assert!(fork.choices().iter().all(|a| matches!(
        a,
        Action::Place {
            kind: Kind::Kitten,
            ..
        }
    )));
}

#[test]
fn a_graduation_can_recover_cats_and_disarm_an_opposing_fork() {
    use quiltfall::analysis::replies;
    let pool = |state: &GameState| {
        state.pieces[..8]
            .iter()
            .filter(|p| p.kind == Kind::Cat && p.pos.is_none())
            .count()
    };
    let s = position(50);
    let a = evaluate(&s, notation("kE3")).unwrap();
    assert_eq!(a.played_forced, Some(1));
    assert_eq!(a.forcing_reply, Some(notation("cC4")));
    assert_eq!(a.suggested, notation("kF4"));
    assert_ne!(a.forced, Some(1));
    assert_eq!(a.alternatives, 25);
    assert_eq!(a.rank, 2);
    assert!(a.only_winning_move);
    assert_eq!(a.winning_choices, vec![notation("kF4")]);
    assert_eq!((a.forced, a.forced_in), (Some(0), Some(21)));
    assert_eq!(a.suggested_only_reply, None);
    let resistance = evaluate(&a.state, notation("cC2")).unwrap();
    assert_eq!(resistance.grade, "Forced loss");
    assert_eq!(
        (resistance.played_forced, resistance.played_forced_in),
        (Some(0), Some(20))
    );
    assert_eq!(resistance.played_score, a.score);
    assert_eq!(resistance.forcing_reply, Some(notation("cC3")));
    assert_eq!((pool(&s), pool(&a.state)), (0, 3));
    assert_eq!(
        a.state.pieces[..8]
            .iter()
            .filter(|p| p.kind == Kind::Cat)
            .count(),
        7
    );
    // A kitten at F4 preserves Sage's F2 kitten. C4 now completes a
    // mandatory mixed line on D2–E2–F2 instead of setting up a forced win.
    for (p, q) in s.pieces[8..].iter().zip(&a.state.pieces[8..]) {
        assert_eq!((p.kind, p.pos), (q.kind, q.pos));
    }
    let after_e3 = position(51).apply(1, notation("cC4")).unwrap().state;
    assert_eq!(after_e3.choices().len(), 24);
    assert!(after_e3.apply(0, notation("cD4")).is_err());
    let after_f4 = a.state.apply(1, notation("cC4")).unwrap().state;
    assert_eq!(pool(&after_f4), 3);
    assert_eq!(after_f4.choices().len(), 58);
    let line = evaluate(&after_f4, notation("cD4")).unwrap();
    assert_eq!(line.forced, Some(0));
    assert_eq!(line.played_forced_in, Some(11));
    assert_eq!(line.suggested, notation("cD4"));
    assert_eq!((line.loss, line.grade), (0., "Best"));
    assert!(line.winning_choices.contains(&notation("cD3")));
    assert!(line.winning_choices.contains(&notation("cE5")));
    let played = after_f4.apply(0, notation("cD4")).unwrap().state;
    assert_eq!(pool(&played), 2);
    assert_eq!(played.pieces[13].pos, Some(Pos { x: 1, y: 3 }));
    assert_eq!(played.pieces[4].pos, Some(Pos { x: 5, y: 3 }));
    let reply = replies(&played).unwrap();
    assert_eq!((reply.legal, reply.wins, reply.threats), (28, 0, 2));
    let repeat = played.apply(1, notation("cC4")).unwrap().state;
    assert!(matches!(
        repeat.apply(0, notation("cD4")).unwrap().state.phase,
        Phase::Finished { winner: 0, .. }
    ));
    let alt = after_f4.apply(0, notation("cE5")).unwrap().state;
    let reply = replies(&alt).unwrap();
    assert_eq!(
        (reply.legal, reply.wins, reply.threats, reply.graduations),
        (60, 0, 0, 0)
    );
}

#[test]
fn the_f4_graduation_must_come_before_b5() {
    let root = position(50);
    let choices = search(&root, 10_000);
    assert_eq!(choices.len(), 25);
    assert_eq!(choices[0].action, notation("kF4"));
    assert_eq!((choices[0].forced, choices[0].plies), (Some(0), Some(21)));
    assert!(choices[1..].iter().all(|c| c.forced == Some(1)));
    let c6 = choices
        .iter()
        .find(|c| c.action == notation("kC6"))
        .unwrap();
    assert_eq!(
        (c6.plies, c6.reply.clone()),
        (Some(20), Some(notation("cB5")))
    );
    let early = choices[0]
        .result
        .state
        .apply(1, notation("cB5"))
        .unwrap()
        .state;
    let win = early.apply(0, notation("cC4")).unwrap().state;
    assert!(matches!(win.phase, Phase::Finished { winner: 0, .. }));
    let b5 = search(&c6.result.state, 10_000);
    assert_eq!(
        (b5[0].action.clone(), b5[0].forced, b5[0].plies),
        (notation("cB5"), Some(1), Some(19))
    );
    let after = &b5[0].result.state;
    assert!(after.apply(0, notation("cC4")).is_err());
    let defenses = search(after, 10_000);
    assert_eq!(defenses.len(), 24);
    assert!(defenses.iter().all(|c| c.forced == Some(1)));
    let late = &defenses[0];
    assert_eq!(
        (late.action.clone(), late.plies, late.reply.clone()),
        (notation("kF4"), Some(18), Some(notation("cA6")))
    );
    assert!(defenses[1..].iter().all(|c| c.plies.unwrap() <= 4));
    let win = search(&late.result.state, 10_000);
    assert_eq!(
        (win[0].action.clone(), win[0].forced, win[0].plies),
        (notation("cA6"), Some(1), Some(17))
    );
    let replies = search(&win[0].result.state, 10_000);
    assert_eq!(replies.len(), 50);
    assert!(replies.iter().all(|c| c.forced == Some(1)));
    assert!(replies[1..].iter().all(|c| c.plies == Some(2)));
    let e2 = &replies[0];
    assert_eq!(
        (e2.action.clone(), e2.plies, e2.reply.clone()),
        (notation("cE2"), Some(16), Some(notation("cC2")))
    );
    let follow = search(&e2.result.state, 10_000);
    assert_eq!(
        (follow[0].action.clone(), follow[0].forced, follow[0].plies),
        (notation("cC2"), Some(1), Some(15))
    );
}

#[test]
fn one_cat_in_reserve_reverses_the_b5_verdict_on_the_same_quilt() {
    let mut s = position(50).apply(0, notation("kC6")).unwrap().state;
    // The visible board and the attack suggested by the learned pattern
    // are unchanged. Give Peach an adult in place of the reserve kitten.
    let piece = s.pieces[..8].iter_mut().find(|p| p.pos.is_none()).unwrap();
    assert_eq!(piece.kind, Kind::Kitten);
    piece.kind = Kind::Cat;
    let b5 = evaluate(&s, notation("cB5")).unwrap();
    assert_eq!((b5.played_forced, b5.played_forced_in), (Some(0), Some(2)));
    let reply = s.apply(1, notation("cB5")).unwrap().state;
    let win = reply.apply(0, notation("cC4")).unwrap().state;
    assert!(matches!(win.phase, Phase::Finished { winner: 0, .. }));
}

#[test]
fn the_reserve_trap_follows_the_pieces_when_the_board_is_rotated() {
    let mut s = position(50);
    for p in &mut s.pieces {
        if let Some(at) = &mut p.pos {
            at.x = 5 - at.x;
            at.y = 5 - at.y;
        }
    }
    let choices = search(&s, 10_000);
    assert_eq!(choices[0].action, notation("kA3"));
    assert_eq!((choices[0].forced, choices[0].plies), (Some(0), Some(21)));
    assert!(choices[1..].iter().all(|c| c.forced == Some(1)));
    let d1 = choices
        .iter()
        .find(|c| c.action == notation("kD1"))
        .unwrap();
    assert_eq!(
        (d1.plies, d1.reply.clone()),
        (Some(20), Some(notation("cE2")))
    );
}

#[test]
fn c6_changes_the_value_of_sages_replies_at_move_52() {
    let state = position(50);
    let after = state.apply(0, notation("kC6")).unwrap().state;
    let replies = search(&after, 10_000);
    assert_eq!(replies.len(), 24);
    for (defense, attack, bound, graduation) in [
        ("cC3", "kD4", 15, Some("g6")),
        ("cC4", "kA1", 13, Some("g2")),
        ("cB3", "cC4", 15, None),
        ("cC1", "kC3", 17, Some("g2")),
        ("cB1", "kC2", 17, None),
        ("cC5", "kF4", 17, None),
        ("cD5", "kF4", 17, None),
    ] {
        let c = replies
            .iter()
            .find(|c| c.action == notation(defense))
            .unwrap();
        assert_eq!(
            (c.forced, c.plies, c.reply.clone()),
            (Some(0), Some(1 + bound), Some(notation(attack)))
        );
        let choices = search(&c.result.state, 10_000);
        let best = &choices[0];
        assert_eq!(best.action, notation(attack));
        assert_eq!((best.forced, best.plies), (Some(0), Some(bound)));
        assert_eq!(best.reply, graduation.map(notation));
    }
    // After F4 the same C3 takes a different attack with a recovered cat.
    let after = state.apply(0, notation("kF4")).unwrap().state;
    let c3 = evaluate(&after, notation("cC3")).unwrap();
    assert_eq!(
        (c3.played_forced, c3.played_forced_in, c3.forcing_reply),
        (Some(0), Some(20), Some(notation("cD2")))
    );
}

#[test]
fn conceding_a_graduation_can_win_against_every_reply() {
    let f4 = position(50).apply(0, notation("kF4")).unwrap().state;
    let f3 = evaluate(&f4, notation("cF3")).unwrap();
    assert_eq!(
        (f3.played_forced, f3.played_forced_in, f3.forcing_reply),
        (Some(0), Some(20), Some(notation("cC2")))
    );
    let before = f4.apply(1, notation("cF3")).unwrap().state;
    let best = &search(&before, 10_000)[0];
    assert_eq!(
        (best.action.clone(), best.forced, best.plies),
        (notation("cC2"), Some(0), Some(19))
    );
    let after = &best.result.state;
    let sage = |s: &GameState| {
        let cats = s.pieces[8..].iter().filter(|p| p.kind == Kind::Cat);
        (
            cats.clone().count(),
            cats.filter(|p| p.pos.is_some()).count(),
        )
    };
    // D3 moves to E4 and Sage must graduate D5–E4–F3. Trading one more
    // adult for the removal of two active cats gives Peach time to win.
    assert_eq!((sage(&before), sage(after)), ((6, 4), (7, 2)));
    assert_eq!(after.choices().len(), 29);
}

#[test]
fn exchanging_identical_cats_keeps_all_three_winning_choices() {
    let s = ["kF4", "cC3", "cD2", "cB5"]
        .into_iter()
        .fold(position(50), |s, a| {
            s.apply(s.actor(), notation(a)).unwrap().state
        });
    let moves = search(&s, 10_000);
    for (code, count) in [("cD1", 26), ("cD3", 26), ("cE3", 56)] {
        let m = moves.iter().find(|m| m.action == notation(code)).unwrap();
        assert_eq!((m.forced, m.plies), (Some(0), Some(17)));
        assert_eq!(m.result.state.choices().len(), count);
    }
}

#[test]
fn two_forcing_moves_leave_different_defenses_after_f4() {
    let s = position(50).apply(0, notation("kF4")).unwrap().state;
    let s = s.apply(1, notation("cC3")).unwrap().state;
    for (attack, escape, count) in [("cD2", "cB5", 27), ("cD3", "cC4", 25)] {
        let after = s.apply(0, notation(attack)).unwrap().state;
        let replies = search(&after, 10_000);
        assert_eq!(replies.len(), count);
        assert_eq!(replies[0].action, notation(escape));
        assert!(replies[1..].iter().all(|m| m.forced == Some(0)));
        if attack == "cD2" {
            // B5 is the only reply that survives through move 69.
            // Peach can force a win on its next turn after that.
            assert_eq!((replies[0].forced, replies[0].plies), (Some(0), Some(18)));
            let after_b5 = &replies[0].result.state;
            let choices = search(after_b5, 10_000);
            let reply = replies[0].reply.as_ref().unwrap();
            let answer = choices.iter().find(|m| &m.action == reply).unwrap();
            assert_eq!((answer.forced, answer.plies), (Some(0), Some(17)));
            // In particular, copying the defense to D3 now loses.
            let wrong = replies
                .iter()
                .find(|m| m.action == notation("cC4"))
                .unwrap();
            assert_eq!(wrong.reply, Some(notation("cD1")));
            assert_eq!(wrong.plies, Some(16));
        } else {
            assert_eq!(replies[0].forced, None);
        }
    }
}

#[test]
fn edge_pressure_after_f4_leaves_one_defense_even_if_sage_can_promote() {
    let after = position(50).apply(0, notation("kF4")).unwrap().state;
    let replies = search(&after, 10_000);
    assert_eq!(replies.len(), 27);
    assert!(
        replies
            .iter()
            .all(|r| r.forced == Some(0) && r.plies.unwrap() <= 20)
    );
    let c2 = &replies
        .iter()
        .find(|r| r.action == notation("cC2"))
        .unwrap()
        .result
        .state;
    let options = search(c2, 10_000);
    assert_eq!(options.len(), 54);
    assert_eq!(
        (
            options[0].action.clone(),
            options[0].forced,
            options[0].plies
        ),
        (notation("cC3"), Some(0), Some(19))
    );
    let defenses = search(&options[0].result.state, 10_000);
    assert_eq!(defenses.len(), 26);
    assert!(
        defenses
            .iter()
            .all(|r| r.forced == Some(0) && r.plies.unwrap() <= 18)
    );
    for (attack, total, immediate) in [("cD3", 26, 24), ("cB2", 30, 25)] {
        let s = c2.apply(0, notation(attack)).unwrap().state;
        let choices = search(&s, 10_000);
        assert_eq!(choices.len(), total);
        assert_eq!(choices[0].action, notation("cC3"));
        assert_eq!(choices[0].forced, None);
        assert!(choices[1..].iter().all(|r| r.forced == Some(0)));
        assert_eq!(
            choices.iter().filter(|r| r.plies == Some(2)).count(),
            immediate
        );
        let cats = s.pieces[8..].iter().filter(|p| p.kind == Kind::Cat);
        if attack == "cD3" {
            let active = cats.filter_map(|p| p.pos).collect::<Vec<_>>();
            assert_eq!(active.len(), 4);
            assert!(
                active
                    .iter()
                    .all(|p| matches!(p.x, 0 | 5) || matches!(p.y, 0 | 5))
            );
        } else {
            assert_eq!(cats.count(), 7);
        }
    }
}

#[test]
fn a_losing_reply_is_overruled_even_when_the_model_likes_it() {
    for (move_no, code, answer, limit) in [
        (40, "cB3", "cD3", 10),
        (43, "cB3", "cE5", 6),
        (58, "cD2", "cD3", 10),
    ] {
        let s = position(move_no - 1);
        let grade = evaluate(&s, notation(code)).unwrap();
        assert_eq!(grade.grade, "Blunder");
        assert_eq!(grade.played_forced, Some(1 - s.actor()));
        assert_eq!(grade.played_forced_in, Some(limit));
        assert_ne!(grade.forced, grade.played_forced);
        assert_ne!(grade.suggested, notation(code));
        assert_eq!(grade.forcing_reply, Some(notation(answer)));
    }
}

#[test]
fn a_lost_position_is_not_a_new_blunder() {
    // In the recorded game, Sage returned three cats with A3. Every
    // defense after C3 loses, including the three that hold out longest.
    let missed = evaluate(&position(51), notation("cA3")).unwrap();
    assert_eq!(missed.forced, Some(1));
    assert_eq!(missed.played_forced, Some(0));
    assert_eq!(missed.forcing_reply, Some(notation("cC3")));
    assert_eq!(missed.played_forced_in, Some(16));
    assert_eq!(missed.loss, 100.);
    let win = evaluate(&position(52), notation("cC3")).unwrap();
    assert_eq!((win.forced, win.forced_in), (Some(0), Some(15)));
    let defense = evaluate(&position(53), notation("kD4")).unwrap();
    assert_eq!((defense.forced, defense.played_forced), (Some(0), Some(0)));
    assert_eq!(defense.suggested, notation("cD3"));
    assert_eq!(defense.forced_in, Some(14));
    assert_eq!(defense.loss, 0.);
    assert_eq!(defense.grade, "Forced loss");
}

fn played_line(moves: &str) -> GameState {
    moves.split_whitespace().fold(GameState::new(0), |s, a| {
        s.apply(s.actor(), notation(a)).unwrap().state
    })
}

#[test]
fn the_only_remaining_defense_can_lead_to_a_win_on_the_next_turn() {
    // Game 2. At 61 the first pass had just one defense for Peach.
    // Its only unrefuted answer for Sage on 62 was A4. Every choice
    // at 63 then loses, which settles both earlier decisions.
    let s = played_line(include_str!("fixtures/only-defense.game"));
    let peach = evaluate(&s, notation("cD3")).unwrap();
    assert_eq!((peach.grade, peach.loss), ("Forced loss", 0.));
    assert_eq!(
        (peach.played_forced, peach.played_forced_in),
        (Some(1), Some(14))
    );
    assert_eq!(peach.forcing_reply, Some(notation("cA4")));
    assert_eq!(peach.suggested_only_reply, None);
    let next = s.apply(0, notation("cD3")).unwrap().state;
    let sage = evaluate(&next, notation("cE1")).unwrap();
    assert_eq!(sage.suggested, notation("cA4"));
    assert_eq!((sage.forced, sage.forced_in), (Some(1), Some(13)));
    assert_eq!(sage.played_forced, Some(0));
    assert_eq!(sage.grade, "Blunder");
    let defenses = search(&sage.state, 10_000);
    assert!(
        defenses
            .iter()
            .all(|m| m.forced == Some(1) && m.plies.unwrap() <= 12)
    );
}

#[test]
fn an_alternative_win_gets_credit_without_a_previous_proof() {
    // Fresh paired opening 230. The shared search found B5 but the game
    // played D4, which wins against all 25 defenses on the same deadline.
    let s = played_line(
        "kF3 kE3 kF4 kB2 kF3 kA3 kB2 kE4 kD3 kC3 kC2 kD4 kC5 kC3 kE4 kD4
         kB3 kC3 kD3 kB4 kC3 kB3 kD4 g1.5.6 kD3 cE5 cD4 kD3 cE3 cD3 cE5 kD4 kC3",
    );
    let review = evaluate(&s, notation("cD4")).unwrap();
    assert_eq!((review.grade, review.rank, review.loss), ("Best", 1, 0.));
    assert_eq!(review.played_forced, Some(0));
    assert_eq!(review.played_forced_in, Some(11));
    assert!(review.winning_choices.contains(&notation("cB5")));
    assert!(review.winning_choices.contains(&notation("cD4")));
    let after = s.apply(0, notation("cD4")).unwrap().state;
    assert_eq!(after.choices().len(), 25);
    let defense = after.choices().pop().unwrap();
    let next = evaluate_with_previous(&after, defense, review.continuation.as_ref()).unwrap();
    assert_eq!(next.grade, "Forced loss");
    assert!(next.played_forced_in.unwrap() <= 10);
}

#[test]
fn every_verified_win_outranks_the_unresolved_choices() {
    // Game 4. The first search put C2 in sixteenth place. It wins
    // against every defense on the same deadline as C3 and D3.
    let s = played_line(
        "kC3 kD4 kC4 kC3 kD3 kD4 kC4 kD3 kB4 kA3 kB3 kC2 kD3 kC1 kC2 kD3 kC1
         kB5 kC4 kE5 kB5 kF1 cC4 kB5 kB4 kC3 cC5 cD3 cC4 kE2 kB3 kC3 cC5 cB4",
    );
    let review = evaluate(&s, notation("cC2")).unwrap();
    assert_eq!((review.grade, review.rank, review.loss), ("Best", 1, 0.));
    assert_eq!(review.played_forced_in, Some(11));
    for code in ["cC2", "cC3", "cD3"] {
        assert!(review.winning_choices.contains(&notation(code)));
    }
}

#[test]
fn check_the_recommended_defense_for_the_same_tactical_loss() {
    // In both recorded positions a cat loses within eight placements.
    // The tempting kitten lasts longer, but all 58 moves are losing.
    for (line, prefix, bad, reply, delay) in
        [(0, 26, "cE4", "cB2", "kB3"), (1, 51, "cC3", "cC4", "kC3")]
    {
        let s = reply_position(line, prefix);
        let attacker = Some(1 - s.actor());
        let review = evaluate(&s, notation(bad)).unwrap();
        assert_eq!(review.forced, attacker);
        assert_eq!(review.forced_in, Some(10));
        assert_eq!(review.played_forced, attacker);
        assert_eq!(review.played_forced_in, Some(8));
        assert_eq!(review.forcing_reply, Some(notation(reply)));
        assert_eq!((review.grade, review.loss), ("Forced loss", 0.));
        let choices = search(&s, 10_000);
        assert_eq!(choices.len(), 58);
        assert!(choices.iter().all(|c| c.forced == attacker));
        let later = choices
            .iter()
            .find(|c| c.action == notation(delay))
            .unwrap();
        assert_eq!(later.plies, Some(10));
    }
}

fn reply_position(line: usize, decisions: usize) -> GameState {
    let text = include_str!("fixtures/replies.game")
        .lines()
        .nth(line)
        .unwrap();
    played_line(
        &text
            .split_whitespace()
            .take(decisions)
            .collect::<Vec<_>>()
            .join(" "),
    )
}

#[test]
fn a_full_reserve_can_win_before_the_first_cat_is_played() {
    // Peach nudges Sage's B3 onto B2. The replacement kitten on B3
    // graduates a second triple, with all six cats still in reserve.
    let opening = evaluate(&reply_position(0, 20), notation("kB4")).unwrap();
    assert_eq!(
        (opening.played_forced, opening.played_forced_in),
        (Some(1), Some(18))
    );
    assert_eq!(opening.forcing_reply, Some(notation("kB3")));
    assert_eq!(opening.forced, None);
    assert_eq!(opening.grade, "Blunder");
    let promote = evaluate(&reply_position(0, 21), notation("kB3")).unwrap();
    assert_eq!(
        (promote.played_forced, promote.played_forced_in),
        (Some(1), Some(17))
    );
    assert_eq!(promote.grade, "Best");
    let defenses = search(&reply_position(0, 22), 10_000);
    assert_eq!(defenses.len(), 29);
    assert!(
        defenses
            .iter()
            .all(|c| c.forced == Some(1) && c.plies.unwrap() <= 16)
    );
    // The original escape suggestion also loses to two different attacks.
    let d3 = defenses
        .iter()
        .find(|c| c.action == notation("kD3"))
        .unwrap();
    let replies = search(&d3.result.state, 10_000);
    for a in ["cC5", "cE5"] {
        let c = replies.iter().find(|c| c.action == notation(a)).unwrap();
        assert_eq!((c.forced, c.plies), (Some(1), Some(15)));
    }
}

#[test]
fn a_first_cat_can_be_a_forced_win_before_it_is_on_the_board() {
    let s = reply_position(0, 22);
    let review = evaluate(&s, notation("kB4")).unwrap();
    assert_eq!(review.played_forced, Some(1));
    assert_eq!(review.played_forced_in, Some(16));
    assert_eq!((review.grade, review.loss), ("Forced loss", 0.));
    assert_eq!(review.forcing_reply, Some(notation("cE3")));
    let start = evaluate(&reply_position(0, 23), notation("cE3")).unwrap();
    assert_eq!(start.played_forced, Some(1));
    assert_eq!(start.played_forced_in, Some(15));
    assert_eq!(start.grade, "Best");
    assert_eq!(start.state.choices().len(), 62);
    // Starting from scratch must also find a loss for every defense.
    let lost = evaluate(&start.state, notation("cD3")).unwrap();
    assert_eq!(lost.forced, Some(1));
    assert_eq!(lost.forced_in, Some(14));
    assert_eq!(lost.played_forced_in, Some(12));
    assert_eq!(lost.forcing_reply, Some(notation("cD4")));
    assert_eq!((lost.grade, lost.loss), ("Forced loss", 0.));
}

#[test]
fn identify_the_earlier_mistake_while_a_defense_is_still_available() {
    let s = reply_position(1, 49);
    let review = evaluate(&s, notation("cE2")).unwrap();
    assert_eq!(review.played_forced, Some(0));
    assert_eq!(review.played_forced_in, Some(12));
    assert_eq!(review.forcing_reply, Some(notation("cD3")));
    assert_eq!(review.suggested, notation("cE3"));
    assert_eq!(review.forced, None);
    assert_eq!(review.grade, "Blunder");
    let best = evaluate(&reply_position(1, 50), notation("cD3")).unwrap();
    assert_eq!(best.forced, Some(0));
    assert_eq!(best.played_forced_in, Some(11));
    assert_eq!(best.grade, "Best");
}

#[test]
fn check_the_counterattack_after_a_promotion_that_returns_three_cats() {
    let s = reply_position(1, 49);
    let choices = search(&s, 10_000);
    assert_eq!(choices.len(), 58);
    assert_eq!(choices[0].action, notation("cE3"));
    assert_eq!(choices[0].forced, None);
    assert!(choices[1..].iter().all(|c| c.forced == Some(0)));
    for key in ["kE2", "kC3"] {
        let c = choices.iter().find(|c| c.action == notation(key)).unwrap();
        assert_eq!(
            c.result.state.pieces[8..]
                .iter()
                .filter(|p| p.kind == Kind::Cat && p.pos.is_none())
                .count(),
            4
        );
        assert_eq!(c.reply, Some(notation("cD4")));
        assert_eq!(c.plies, Some(14));
    }
}

#[test]
fn a_difficult_defense_cannot_hide_the_refutation_of_another() {
    // Game 45. E3 and C5 consume the shared search before D6. After
    // D6, Peach can place its last piece and choose a graduation.
    let state = played_line(
        "kD1 kB1 kA3 kE4 kA6 kC4 kD3 kC3 kE4 kD3 kC4 kC3 kE3 kD4 kC3
         g4 kC1 cD4 g0 cC3 cD4 g1",
    );
    let choices = search(&state, 10_000);
    let d6 = choices
        .iter()
        .find(|m| m.action == notation("cD6"))
        .unwrap();
    assert_eq!(d6.forced, Some(0));
    assert_eq!(d6.plies, Some(10));
    assert_eq!(d6.reply, Some(notation("cC4")));
}

#[test]
fn longer_refutations_must_leave_room_for_other_winning_moves() {
    // In games 59 and 60, Peach has at least seven ways to win. The
    // slower search on the first few moves used to crowd out the rest.
    let state = played_line(
        "kC3 kD6 kE2 kF3 kA1 kF2 kE5 kD3 kE3 kD4 kD3 kC2 kC4 kC3 kD2
         kE2 kD2 kB5 kE1 kD4 kC4 kE5 cB2 kB3 cC4 kF2 cF4 kE4 kC3 kF5
         g8 kE5 cA2 kD6 kB3 cE3 cD3 cC4 cE4",
    );
    let choices = search(&state, 10_000);
    for key in ["cE3", "cD4", "cC2", "cC3", "cC1", "cC6", "cA4"] {
        let m = choices.iter().find(|m| m.action == notation(key)).unwrap();
        assert_eq!(m.forced, Some(0), "{key}");
        assert!(m.plies.is_some_and(|n| n <= 11), "{key}");
    }
}

#[test]
fn preserve_a_proven_reply_only_for_the_exact_position() {
    let (line, _) = include_str!("fixtures/kitten-reply.game")
        .split_once("kF4 cB2")
        .unwrap();
    let before = played_line(line);
    let prior = evaluate(&before, notation("kF4")).unwrap();
    assert_eq!(prior.forcing_reply, Some(notation("kD3")));
    let state = before.apply(0, notation("kF4")).unwrap().state;
    let evidence = prior.continuation.as_ref();
    let review = evaluate_with_previous(&state, notation("cB2"), evidence).unwrap();
    assert_eq!(review.suggested, notation("kD3"));
    assert_eq!((review.forced, review.forced_in), (Some(1), Some(9)));
    assert_eq!(review.grade, "Blunder");
    // A change in the reserve invalidates evidence even on the same quilt.
    let mut changed = state;
    let kitten = changed
        .pieces
        .iter_mut()
        .find(|p| p.owner == 0 && p.kind == Kind::Kitten && p.pos.is_none())
        .unwrap();
    kitten.kind = Kind::Cat;
    let standalone = evaluate(&changed, notation("cB2")).unwrap();
    let with_stale = evaluate_with_previous(&changed, notation("cB2"), evidence).unwrap();
    assert_eq!(
        serde_json::to_value(standalone).unwrap(),
        serde_json::to_value(with_stale).unwrap()
    );
}

#[test]
fn a_quiet_winning_continuation_survives_a_fresh_search() {
    // Replay the alternative kitten C6 line from the Prevention game.
    // Peach retrieves a piece after D3. Sage can then hold out with C3.
    let mut s = position(50);
    for a in ["kC6", "cE6", "kF6", "cC3", "cD3"]
        .map(notation)
        .into_iter()
        .chain([Action::Graduate { pieces: vec![4] }, notation("cE2")])
    {
        s = s.apply(s.actor(), a).unwrap().state;
    }
    let win = evaluate(&s, notation("cD4")).unwrap();
    assert_eq!(
        (win.played_forced, win.played_forced_in),
        (Some(0), Some(11))
    );
    s = s.apply(0, notation("cD4")).unwrap().state;
    let defenses = search(&s, 10_000);
    assert_eq!(defenses.len(), 48);
    assert!(defenses.iter().all(|m| m.forced == Some(0)));
    let block = defenses
        .iter()
        .find(|m| m.action == notation("kC3"))
        .unwrap();
    assert_eq!(block.plies, Some(10));

    // Deliberately start without the previous proof, as on a direct jump.
    let attack = evaluate(&block.result.state, notation("cF1")).unwrap();
    assert_eq!(
        (attack.played_forced, attack.played_forced_in),
        (Some(0), Some(9))
    );
    assert_eq!(attack.grade, "Best");
    assert!(attack.winning_choices.contains(&notation("cD2")));
    assert!(
        attack
            .winning_choices
            .contains(block.reply.as_ref().unwrap())
    );
    // A search that only checks the deadline for F1 and D2 calls E5
    // a blunder. It has a longer forced win and deserves full credit.
    let slow = evaluate(&block.result.state, notation("cE5")).unwrap();
    assert_eq!((slow.grade, slow.rank, slow.loss), ("Best", 1, 0.));
    assert_eq!(
        (slow.played_forced, slow.played_forced_in),
        (Some(0), Some(17))
    );
    assert_eq!(slow.forced_in, Some(9));
    assert!(slow.winning_choices.contains(&notation("cE5")));

    let after_e5 = block.result.state.apply(0, notation("cE5")).unwrap().state;
    let defenses = search(&after_e5, 10_000);
    assert_eq!(defenses.len(), 54);
    assert!(defenses.iter().all(|c| c.forced == Some(0)));
    let longest = &defenses[0];
    assert_eq!(longest.action, notation("cD5"));
    assert_eq!(longest.plies, Some(16));
    assert_eq!(longest.reply, Some(notation("kB5")));
    assert!(defenses[1..].iter().all(|c| c.plies.unwrap() <= 4));
    let follow = search(&longest.result.state, 10_000);
    assert_eq!(follow[0].action, notation("kB5"));
    assert_eq!((follow[0].forced, follow[0].plies), (Some(0), Some(15)));
    let replies = search(&follow[0].result.state, 10_000);
    assert_eq!(replies.len(), 52);
    assert!(replies.iter().all(|c| c.forced == Some(0)));
}

#[test]
fn every_reply_to_a_proven_win_is_a_forced_loss() {
    let before = played_line(
        "kD4 kC4 kC3 kD3 kD4 kC2 kD3 kE4 kD3 kB3 kE5 kD5
         kD4 kE2 kC5 kD4 kD3 kE2 kD3 kC6 kD5 kC3 kE2 kE6
         kF5 kB5 kB4 kC4 kD4 kB3 kC5 kD4 kC3 kC5 kC4 kD2
         kB4 kE1 kB5 kA3 cA2 kC5 cD4 kC2 kC3 kE3 kD2 kC3
         cE5 kF6",
    );
    let prior = evaluate(&before, notation("kB4")).unwrap();
    assert_eq!(prior.played_forced, Some(0));
    let state = before.apply(0, notation("kB4")).unwrap().state;
    let review =
        evaluate_with_previous(&state, notation("kC3"), prior.continuation.as_ref()).unwrap();
    assert_eq!(review.forced, Some(0));
    assert_eq!((review.grade, review.loss), ("Forced loss", 0.));
    assert!(review.forced_in.unwrap() <= 8);
}

#[test]
fn proof_can_pass_to_an_opponents_graduation_without_spending_a_turn() {
    let before = played_line(
        "kD3 kC4 kC3 kD3 kD4 kC4 kC3 kD4 kC2 kE5 kD4 kD3
         kD2 kD3 kC3 kD4 kE3 kE2 kE3 kD4 kD2 kE5 kD4 cE3
         kA3 cC4 kE5 cB5 kC1 kC2 kC3 cD4 cC4 cC3 cD2 kE5
         kD4 cC3 cB5 cB2 cD3 cC3 cD3 cA5 kE5 cE4 cC3 kD5
         cB4 cD1 cE2 cC3 kC4 cB3 cD4 cB4 cE5 cC2 cB2 cA5
         cD3 cE1 cD2",
    );
    let prior = evaluate(&before, notation("cD3")).unwrap();
    let state = before.apply(1, notation("cD3")).unwrap().state;
    assert_eq!(state.actor(), 0);
    assert_eq!(state.choices().len(), 2);
    let played = Action::Graduate {
        pieces: vec![2, 1, 0],
    };
    let review = evaluate_with_previous(&state, played, prior.continuation.as_ref()).unwrap();
    assert_eq!(
        (review.played_forced, review.played_forced_in),
        (Some(0), Some(11))
    );
    assert_eq!((review.grade, review.loss), ("Best", 0.));
}
