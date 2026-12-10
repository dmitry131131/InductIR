# inductir_verifier

Baseline sends the original fixedpoint SMT-LIB to Spacer. Z3 parses the input and supplies its reachability queries. Verification requires at least one query. A verification run tracks distinct proved targets across attempts. Background assertions are unsupported by Spacer.

Hybrid reads Horn rules and relation applications from Z3's ASTs. Z3 checks the candidate interpretations together against every rule deriving a supplied predicate. Other positive premises remain unconstrained. For each pending target, the verifier checks whether the inductive interpretations exclude every rule deriving that target. A successful check proves the target directly. Otherwise it queries Spacer with the verified quantifier-free invariants as predicate covers. Verification shares an optional wall-clock deadline with the frontend and agent.
