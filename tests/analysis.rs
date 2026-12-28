use quiltfall::{
    analysis::{estimate, evaluate, search},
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
    let grade = evaluate(&position(44), notation("cC4")).unwrap();
    assert_eq!(grade.forced, None);
    assert_eq!(grade.suggested, notation("cD4"));
    let p = grade.played_replies.unwrap();
    let b = grade.suggested_replies.unwrap();
    assert_eq!((p.legal, p.graduations, p.threats), (54, 1, 6));
    assert_eq!((b.legal, b.graduations, b.threats), (54, 0, 1));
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
