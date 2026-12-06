# inductir_verifier

Imports fixedpoint SMT-LIB or exports bitcode using SeaHorn. Checks the original query with Spacer or validates full predicate interpretations with Z3. The initial dialect covers Int, Bool, integer arrays, let bindings and quantified array invariants.

The `chc` module imports problems and builds candidate obligations. `Solver` interprets answers from `inductir_z3`, and the `replay` module confirms concrete errors using witnesses from `inductir_seahorn`. The verifier uses the linked Z3 library for Spacer reachability and SMT obligations. Each obligation gets a fresh context and resource limit within the shared deadline. A satisfiable obligation returns the model from the same check.

For tasks prepared from raw bitcode, concrete replay uses the sequence of i32 inputs from a SeaHorn counterexample after Spacer reports reachability. An explicit input overrides this sequence and supplies the same value at each call. It uses LLVM 14 `opt` and `lli` to execute the supported integer fragment with controlled `nd_int` and `__VERIFIER_error` hooks.
