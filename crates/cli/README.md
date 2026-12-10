# inductir_cli

Run `verify` on fixedpoint SMT-LIB or LLVM bitcode. Baseline runs Spacer on the original query. In hybrid mode the model can run the solver and revise its lemmas after an inconclusive attempt. Verification ends with `SAFE` when every query has been proved.

```sh
cargo run -p inductir_cli -- verify fixtures/counter.smt2
cargo run -p inductir_cli -- verify --mode hybrid --config inductir.toml fixtures/counter.smt2
```

Hybrid mode reads `inductir.toml` from the current directory by default. Use [the example configuration](../../inductir.example.toml) as a starting point. Set `--config` to select another file.

The accepted providers are `openai`, `openai-compatible`, and `anthropic`. Export the variables referenced by the file before running verification. Omit `api_key` for an endpoint that does not require authentication.

Verification writes no task or candidate files. Existing prepared task directories remain readable and their recorded CHC digests are checked.

`verify` prints one line, `SAFE` or `UNKNOWN`. It also prints `Proved queries: N/M` on stderr. Both modes count distinct fixedpoint queries. For a single zero-argument error query, both modes follow unconditional forwarding rules to the first merge. Each incoming rule there gets a separate target with its original rule ID, premises, guards and variable bindings. The original rules remain available to derive every target. Other single queries count as one target. Bitcode uses one SeaHorn small-step export per verification. The count measures CHC targets and can differ from the number of source assertions.

Malformed inputs and tool failures are reported on stderr with a nonzero exit code. Omit `--timeout-ms` to run without a wall-clock deadline. Use `--timeout-ms` for a shared time budget and `--qgen` for Spacer's quantifier-generation configuration.

Logs go to stderr. In hybrid mode the info log includes the reason for the final verdict. Use `--log-level` or `-l` before or after `verify` to select `error`, `warn` (default), `info`, `debug`, or `trace`. For example, `inductir verify -l info fixtures/counter.smt2` shows verification progress.

For raw bitcode, use `verify --raw example.bc` in the default development shell with SeaHorn and LLVM 14. For bitcode already processed by the SeaHorn frontend, use `verify example.bc`. The smaller `chc` development shell can run the SMT-LIB tests with `INDUCTIR_SHELL=chc direnv exec . cargo test -p inductir_cli --test pipeline`.

Use `--null-check` to instrument LLVM loads and stores with null-dereference checks. InductIR checks the base pointer for structure fields before SeaHorn instruments the final load or store address. Use `--entry FUNCTION` on a library module to have SeaHorn call the named LLVM function with nondeterministic arguments. Use `--bounds-check` to check loads, stores and atomic memory accesses against the bounds of their allocation, including the width of the access. SeaHorn checks known object sizes directly and uses a dereferenceability predicate for pointers of unknown extent. The pass does not instrument bulk memory intrinsics such as `llvm.memcpy`. Both check flags can be combined. Each option enables the raw bitcode frontend. When the module already contains `main`, SeaHorn uses that entry. Both verification modes accept the instrumented Horn clauses.

For example, from a zlib source directory in the LLVM 14 environment:

```sh
clang -O1 -Xclang -disable-llvm-passes -emit-llvm -c gzlib.c -o gzlib.bc
inductir verify --entry gzerror --null-check -l info gzlib.bc
```

The info log reports how many checks SeaHorn inserted. The verification covers the code in the supplied bitcode module, with any existing assertions included in its error query. Supply linked bitcode to include the bodies of library dependencies. A reachable error in the Horn clauses gives `UNKNOWN`; use `-l debug` to see Spacer's answer.
