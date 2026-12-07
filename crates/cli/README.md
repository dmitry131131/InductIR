# inductir_cli

Run `verify` on fixedpoint SMT-LIB or LLVM bitcode. Baseline runs Spacer on the original query. Hybrid currently gets an empty lemma list from a parameterless stub, so Spacer also runs on the original query.

```sh
cargo run -p inductir_cli -- verify fixtures/counter.smt2
cargo run -p inductir_cli -- verify --mode hybrid fixtures/counter.smt2
```

Verification writes no task or candidate files. Existing prepared task directories remain readable and their recorded CHC digests are checked.

`verify` prints one line, `SAFE` or `UNKNOWN`. Malformed inputs and tool failures are reported on stderr with a nonzero exit code. Use `--timeout-ms` for the shared time budget and `--qgen` for Spacer's quantifier-generation configuration.

For raw bitcode, use `verify --raw example.bc` in the default development shell with SeaHorn and LLVM 14. For bitcode already processed by the SeaHorn frontend, use `verify example.bc`. The smaller `chc` development shell can run the SMT-LIB tests with `INDUCTIR_SHELL=chc direnv exec . cargo test -p inductir_cli --test pipeline`.
