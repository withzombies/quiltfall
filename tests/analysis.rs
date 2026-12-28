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
    assert_eq!(a.rank, 3); // Only F4 and C6 have no proven refutation.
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
