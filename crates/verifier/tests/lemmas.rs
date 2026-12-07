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
