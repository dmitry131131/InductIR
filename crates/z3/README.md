# inductir_z3

Runs fixedpoint queries and inductive lemma checks with the linked Z3 library. The fixedpoint API loads the original rules and query. The SMT solver checks candidate interpretations on Z3 ASTs, including rules with local bindings and quantified variables. Verified quantifier-free interpretations can be passed to Spacer as predicate covers.

Operations on a `Z3` instance share an optional wall-clock budget. Native solver work runs in an interruptible context with the configured resource limit.
