# inductir_verifier

Imports fixedpoint SMT-LIB from files or SeaHorn exports. The initial dialect covers Int, Bool, integer arrays, let bindings and quantified array invariants.

The baseline checks the original query with Spacer. The hybrid solver checks the proposed predicate lemmas together for initiation and preservation, treating omitted predicates as unconstrained. Each successful check justifies using the lemma as a guard on rules deriving that predicate before running Spacer on the original query. The lemma checks and Spacer share one deadline.
