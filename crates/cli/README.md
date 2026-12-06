# inductir_cli

Run `cargo run -p inductir_cli -- --help` for available options. The default Nix development shell includes Rust, LLVM/Clang 14, Z3 and SeaHorn. For work on prepared CHC only, select the smaller shell with `INDUCTIR_SHELL=chc direnv exec . cargo test -p inductir_cli --test pipeline -- --include-ignored --skip native_counter`.

```sh
cargo run -p inductir_cli -- prepare fixtures/counter.smt2 --out results/counter
cargo run -p inductir_cli -- verify --mode baseline results/counter
cargo run -p inductir_cli -- check-candidate results/counter fixtures/counter.json
```

Both verification commands run the solver in process through the linked Z3 library.

The same commands accept the `array_monotonic_set` fixture and its saved candidate. Its original CHC comes from [Quic3](https://github.com/chc-comp/quic3/blob/639c114de16941bb877910934db23e0ea20271bd/data/array_monotonic_set.smt2). For prepared bitcode use `prepare example.bc --out results/example`. Each check emits a JSON result on stdout, which can be redirected to a run log.

To reproduce the scalar bitcode check in the default development shell, run these commands from the workspace root with a fresh output directory.

```sh
mkdir -p results/native
clang -O1 -Xclang -disable-llvm-passes -emit-llvm -c benchmarks/counter.c -o results/native/raw.bc
cargo run -p inductir_cli -- prepare --raw results/native/raw.bc --out results/native/task
cargo run -p inductir_cli -- verify --mode baseline results/native/task
```

Spacer proves `i == limit` at loop exit. Compiling with `-DINDUCTIR_BUG` changes the assertion to `i < limit`. After Spacer returns `sat`, the CLI checks the retained original bitcode against its SHA-256 digest and replays its scalar `main` with LLVM. By default the CLI runs SeaHorn with `--cex` on the saved bitcode to obtain a Spacer counterexample, then supplies its i32 values to successive calls to `nd_int()` in order. This second solver run and concrete replay share the remaining wall-clock budget. Reaching the external `__VERIFIER_error()` hook yields `UNSAFE` and a JSON counterexample containing the input (`nd_int` or `nd_int_sequence`), its source, and the bitcode digest. Use `verify --input -1` on the same faulty task to reproduce an unconfirmed `sat` with status `UNKNOWN`.

Concrete replay supports integer SSA computations after LLVM promotes local stack slots to registers. Unsupported instructions, an exhausted timeout, or missing or mismatched bitcode leave the verdict at `UNKNOWN`. Tasks imported from CHC or prepared without `--raw` retain the baseline verdict for `sat`.
