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
    tokio::time::sleep(solver.remaining()).await;

    let error = solver.check_lemmas(&problem, &lemmas).await.unwrap_err();
    assert!(error.to_string().contains("Wall-clock budget exhausted"));
    let (status, reason) = solver.baseline(&problem, false).await.unwrap();
    assert_eq!(status, VerificationStatus::Unknown);
    assert_eq!(reason, "Wall-clock budget exhausted");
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
