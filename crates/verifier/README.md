# inductir_verifier

Baseline sends the original fixedpoint SMT-LIB to Spacer. Z3 parses the input and supplies its reachability queries. Verification requires at least one query. A verification run tracks distinct proved targets across attempts. Background assertions are unsupported by Spacer.

Hybrid reads Horn rules and relation applications from Z3's ASTs. Z3 checks the candidate interpretations together against every rule deriving a supplied predicate. Other positive premises remain unconstrained. If a quantified interpretation excludes the queried relation, the verifier can certify safety directly. Otherwise it gives Spacer the verified quantifier-free invariants as predicate covers. Verification shares one wall-clock deadline with the frontend and agent.
