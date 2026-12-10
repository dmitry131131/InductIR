use inductir_protocol::{Interpretation, VerificationStatus};
use inductir_verifier::{Problem, Solver};
use std::time::Duration;

const COUNTER: &str = include_str!("../../../fixtures/counter.smt2");

fn lemma(predicate_id: &str, expression: &str) -> Interpretation {
    Interpretation {
        predicate_id: predicate_id.into(),
        expression: expression.into(),
    }
}

#[tokio::test]
async fn lemma_checks_and_spacer_respect_the_original_deadline() {
    let problem = Problem::parse("counter", COUNTER.into()).unwrap();
    let lemmas = [lemma("loop", "(>= arg0 0)")];
    let solver = Solver::new(Duration::from_millis(50), 0);
    tokio::time::sleep(solver.remaining().unwrap()).await;

    let error = solver.check_lemmas(&problem, &lemmas).await.unwrap_err();
    assert!(error.to_string().contains("Wall-clock budget exhausted"));
    let (status, reason) = solver.baseline(&problem, false).await.unwrap();
    assert_eq!(status, VerificationStatus::Unknown);
    assert_eq!(reason, "Wall-clock budget exhausted");
}

#[tokio::test]
async fn quantifier_free_invariant_certifies_the_goal_with_a_small_resource_limit() {
    let problem = Problem::parse("counter", COUNTER.into()).unwrap();
    let solver = Solver::new(Duration::from_secs(3), 1_000);
    let lemmas = [lemma("loop", "(<= arg0 10)")];
    let status = solver.hybrid(&problem, &lemmas, false).await.unwrap();
    assert_eq!(status, VerificationStatus::Safe);
}

#[tokio::test]
async fn hybrid_checks_partial_lemmas() {
    let solver = Solver::new(Duration::from_secs(10), 100_000_000);
    let lemmas = [lemma("loop", "(and (<= 0 arg0) (<= arg0 10))")];

    for (source, expected) in [
        (COUNTER.to_owned(), VerificationStatus::Safe),
        (
            COUNTER.replace("(> i 10)", "(> i 9)"),
            VerificationStatus::Unknown,
        ),
    ] {
        let problem = Problem::parse("counter", source).unwrap();
        let status = solver.hybrid(&problem, &lemmas, false).await.unwrap();
        assert_eq!(status, expected);
    }
}

#[tokio::test]
async fn hybrid_rejects_invalid_or_unproved_lemmas() {
    let solver = Solver::new(Duration::from_secs(10), 100_000_000);
    let problem = Problem::parse("counter", COUNTER.into()).unwrap();

    for expression in [
        "false",
        "(< i 10)",
        "true (exit)",
        "(= arg0 false)",
        "(loop arg0)",
    ] {
        let lemmas = [lemma("loop", expression)];
        let status = solver.hybrid(&problem, &lemmas, false).await.unwrap();
        assert_eq!(status, VerificationStatus::Unknown, "{expression}");
    }
}

#[tokio::test]
async fn hybrid_checks_mutually_dependent_lemmas_together() {
    let source = "(set-logic HORN)\n\
        (declare-rel left (Int))\n\
        (declare-rel right (Int))\n\
        (declare-rel error ())\n\
        (declare-var i Int)\n\
        (rule (left 0))\n\
        (rule (=> (left i) (right i)))\n\
        (rule (=> (right i) (left i)))\n\
        (rule (=> (and (right i) (< i 0)) error))\n\
        (query error)";

    let problem = Problem::parse("mutual", source.into()).unwrap();
    let solver = Solver::new(Duration::from_secs(10), 100_000_000);
    let lemmas = [lemma("left", "(>= arg0 0)"), lemma("right", "(>= arg0 0)")];
    let separate = solver.hybrid(&problem, &lemmas[..1], false).await.unwrap();
    let joint = solver.hybrid(&problem, &lemmas, false).await.unwrap();
    assert_eq!(separate, VerificationStatus::Unknown);
    assert_eq!(joint, VerificationStatus::Safe);
}

#[tokio::test]
async fn quantified_copy_invariant_must_exclude_every_query_rule() {
    let source = include_str!("../../../fixtures/array_copy_even.smt2");

    let lemmas = [lemma(
        "scan",
        "(and (>= arg1 0) (forall ((k Int))
            (=> (and (<= 0 k) (< k (ite (= arg0 0) arg1 arg2)))
                (= (select arg4 k) (select arg3 (* 2 k))))))",
    )];

    for (extra_rule, expected) in [
        ("", VerificationStatus::Safe),
        ("(rule error)", VerificationStatus::Unknown),
    ] {
        let source = source.replace("(query error)", &format!("{extra_rule}\n(query error)"));
        let problem = Problem::parse("copy", source).unwrap();
        let solver = Solver::new(Duration::from_secs(3), 0);
        solver.check_lemmas(&problem, &lemmas).await.unwrap();
        assert_eq!(
            solver.hybrid(&problem, &lemmas, false).await.unwrap(),
            expected
        );
    }
}

#[tokio::test]
async fn partial_quantified_invariant_leaves_remaining_reachability_to_spacer() {
    let source = COUNTER.replace("(query error)", "(declare-rel unused ())\n(query error)");

    let lemmas = [
        lemma("loop", "(>= arg0 0)"),
        lemma("unused", "(forall ((i Int)) (= i 0))"),
    ];

    let problem = Problem::parse("counter", source).unwrap();
    let solver = Solver::new(Duration::from_secs(3), 0);
    assert_eq!(
        solver.hybrid(&problem, &lemmas, false).await.unwrap(),
        VerificationStatus::Safe
    );
}

#[tokio::test]
async fn let_bound_conclusion_checks_the_transition_and_its_arguments() {
    let source = "(declare-rel state (Int Int))
        (declare-rel error ())
        (declare-var i Int)
        (declare-var n Int)
        (rule (state 0 4))
        (rule (let ((next (state (+ i (div n 2)) n)))
                   (=> (and (state i n) (< i n)) next)))
        (rule (=> (and (state i n) (> i n)) error))
        (query error)";
    let solver = Solver::new(Duration::from_secs(3), 0);
    let problem = Problem::parse("transition", source.into()).unwrap();
    let invalid = [lemma("state", "(= arg0 0)")];
    assert!(solver.check_lemmas(&problem, &invalid).await.is_err());

    let valid = [lemma(
        "state",
        "(and (= arg1 4) (>= arg0 0) (= (mod arg0 2) 0) (<= arg0 arg1))",
    )];
    solver.check_lemmas(&problem, &valid).await.unwrap();
    assert_eq!(
        solver.hybrid(&problem, &valid, false).await.unwrap(),
        VerificationStatus::Safe
    );
    assert_eq!(
        solver.baseline(source, false).await.unwrap().0,
        VerificationStatus::Safe
    );
}

#[tokio::test]
async fn hybrid_cannot_skip_a_let_bound_error_or_inject_a_command() {
    let source = "(declare-rel state (Int))
        (declare-rel error ())
        (rule (state 0))
        (rule (let ((failure error)) (=> (state 0) failure)))
        (query error)";
    let problem = Problem::parse("reachable", source.into()).unwrap();
    let solver = Solver::new(Duration::from_secs(3), 0);
    let quantified = [lemma("state", "(forall ((k Int)) (>= (* k k) 0))")];
    solver.check_lemmas(&problem, &quantified).await.unwrap();
    assert_eq!(
        solver.hybrid(&problem, &quantified, false).await.unwrap(),
        VerificationStatus::Unknown
    );

    for candidate in [
        lemma("state", "true) (reset) (assert true"),
        lemma("absent", "true"),
        lemma("error) (query state", "true"),
    ] {
        assert!(solver.check_lemmas(&problem, &[candidate]).await.is_err());
    }
}

#[tokio::test]
async fn native_sorts_and_quoted_symbols_keep_argument_positions() {
    let source = "(declare-rel |bit state| ((_ BitVec 8) (_ BitVec 8)))
        (declare-rel error ())
        (declare-var x (_ BitVec 8))
        (declare-var y (_ BitVec 8))
        (rule (|bit state| #x01 #x02))
        (rule (=> (and (|bit state| x y) (bvugt x y)) error))
        (query error)";
    let solver = Solver::new(Duration::from_secs(3), 0);
    let problem = Problem::parse("bits", source.into()).unwrap();
    let valid = [lemma(
        "|bit state|",
        "(let ((|local (x)| arg0)) (bvult |local (x)| arg1)) ; note )",
    )];
    let invalid = [lemma("|bit state|", "(bvult arg1 arg0)")];
    assert!(solver.check_lemmas(&problem, &invalid).await.is_err());
    solver.check_lemmas(&problem, &valid).await.unwrap();
    assert_eq!(
        solver.hybrid(&problem, &valid, false).await.unwrap(),
        VerificationStatus::Safe
    );
}

#[tokio::test]
async fn baseline_requires_a_query_and_preserves_spacer_errors() {
    let solver = Solver::new(Duration::from_secs(3), 0);
    let source = COUNTER.replace("(query error)", "");

    assert!(
        solver
            .baseline(source, false)
            .await
            .unwrap_err()
            .to_string()
            .contains("at least one")
    );

    let negative = COUNTER.replace("(loop i) (> i 10)", "(let ((p (loop i))) (not p)) (> i 10)");
    assert!(Problem::parse("negative", negative).is_err());
}
