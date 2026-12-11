# libcurl verification measurements

The InductIR agent proved that two consecutive URL decodes by libcurl 8.14.1 can shrink a successful result by at most a factor of nine. It established **SAFE, 1/1 in 171.00 s** with a final batch of 31 lemmas. All six baseline runs on the same clauses were inconclusive, including two five-minute standalone Spacer runs with unlimited solver resources. An independent manual certificate verifies the result offline. [Agent log](logs/hybrid.log) · [Run manifest](experiment.json)

## What was measured

The harness calls `curl_easy_unescape` twice, passing the first call's returned buffer **and reported byte length** to the second call. The input contains 1–512 arbitrary bytes, including literal zeros and incomplete percent escapes. The assertion runs when both calls return a buffer. For original length `n` and final length `m`, it checks **`9m ≥ n`**. For example, the nine input bytes `%25%34%31` decode to `%41` and then to the single byte `A`. Replacing 9 with 8 would make the assertion false. [Harness](unescape.c) · [libcurl API](https://curl.se/libcurl/c/curl_easy_unescape.html)

```c
char *twice = curl_easy_unescape(NULL, result, written, &twice_written);

if (twice != NULL) {
    sassert(9LL * twice_written >= length);
    curl_free(twice);
}
```

This experiment uses the unmodified libcurl 8.14.1 source, including its default allocation callbacks. LLVM 14 linked the harness with four upstream translation units, removed unused definitions and optimized at `-O1`. SeaHorn 14 generated small-step interprocedural Horn clauses with both automatic check passes disabled. The two calls share the exported `curl_easy_unescape` relation. The fixed file has 60 rules, 35 relations and one query, `main@verifier.error.split`. Its SHA-256 is `088123ed594549227ad624208b86d0388916539a9339c19d98b75035716df3c7`. Every two-pass baseline and the hybrid run used that exact file. The allocation model came directly from the frontend. [Fixed CHC](unescape.smt2) · [Linked bitcode](linked.bc) · [Export commands](export.sh)

## 1. Screening a one-pass property

The first candidate checked whether a single decode preserves length parity. Each loop iteration consumes either one input byte or a valid three-byte `%HH` escape and emits one byte. The ordinary InductIR baseline returned 0/1 after 15.39 s, and direct default Spacer timed out after 300.32 s. **InductIR baseline with `--qgen` proved 1/1 in 0.07 s** with an empty lemma batch. That result ended screening for this candidate. The one-pass and two-pass properties have separate harnesses, CHCs and denominators. [One-pass harness](parity/unescape.c) · [One-pass CHC](parity/unescape.smt2) · [Default Spacer](parity/logs/default.log) · [qgen proof](parity/logs/qgen.log)

The initial unoptimized one-pass export also exposed a tool limitation. Three direct Z3 invocations exited abnormally with code 139. These preliminary runs contribute no verification verdict. The reported comparisons use the optimized exports.

## 2. Baseline on the two-pass property

| Configuration | Wall deadline | Resource limit | Elapsed | Result |
|---|---:|---:|---:|---|
| [InductIR baseline](logs/baseline.log) | 300 s | 100 million | 26.20 s | UNKNOWN, resource limit |
| [InductIR baseline, qgen](logs/qgen.log) | 300 s | 100 million | 31.47 s | UNKNOWN, resource limit |
| [Standalone Spacer, eager and linear inlining disabled](logs/noinline.log) | 120 s | Unlimited | 120.03 s | unknown, deadline |
| [Standalone Spacer, global guidance](logs/global.log) | 75 s | Unlimited | 75.02 s | unknown, deadline |
| [Standalone Spacer, default](logs/default.log) | 300 s | Unlimited | 300.21 s | unknown, deadline |
| [Standalone Spacer, InductIR qgen settings](logs/direct-qgen.log) | 300 s | Unlimited | 300.40 s | unknown, deadline |

The resource limit is measured in Z3 resource units. The standalone runs used `rlimit=0`. The deadline is wall-clock time per invocation. Several solver runs overlapped. An early `unknown` and a timeout are both inconclusive. The one-pass qgen result above illustrates why the outcome is specific to the property and configuration.

## 3. Agent and independent proof

The agent received the two-pass CHC alone after four baseline configurations and the manual certificate had been checked. The empty batch exhausted 100 million resource units. A 28-lemma attempt also returned `UNKNOWN`. The final 31-lemma batch proved the error target unreachable. Its solver call took about 0.052 s within the 171.00 s discovery run. The standard CLI recorded the batch sizes and verdicts. The formulas available for replay below belong to the separate manual proof. [Discovery log](logs/hybrid.log)

The independent certificate was constructed before the agent run. For each decoding call with positive input length `n`, let `r` be the bytes remaining and `y` the bytes already written. At the loop head the certificate maintains

```text
r + 3y ≥ n
```

Initially `r = n` and `y = 0`. Copying a literal increases the left side by two. Decoding a valid escape leaves it unchanged. At loop exit `r = 0`, so a successful call with a non-null length pointer returns `3 × written ≥ n`. In particular, a successful first call on a positive input yields a positive length, so the second call also uses an explicit byte count. Composing the two call summaries gives the asserted factor of nine. The proof covers partial correctness on successful calls.

| Manual interpretation | Fact carried by the predicate |
|---|---|
| `curl_easy_unescape@while.body.i` | `arg7 + 3 × (arg8 − arg5) ≥ arg13` for positive input length. The difference is the current write cursor minus its allocation base. |
| `curl_easy_unescape` | On a normal successful call with positive input length and a non-null output-length pointer, `3 × (select arg7 arg10) ≥ arg9`. |
| `main@if.then10.i` | After the second success, `9 × (select arg0 arg1) ≥ arg2`. |

Z3 checked the 60 original Horn rules under the supplied interpretations and excluded the query, yielding **61 `unsat` answers**. Replaying all 31 manual lemmas through InductIR gave **SAFE, 1/1 in 0.046 s**. [Exact manual lemmas](manual-lemmas.json) · [Standalone certificate](certificate.smt2) · [Induction checks](logs/certificate.log) · [InductIR replay](logs/manual-replay.log)

The one-byte success control returned `sat` with ordinary Spacer. For the tight nine-to-one case, direct Spacer and BMC returned `unknown` within 60 s and 30 s respectively. Supplying the concrete bytes and the sequence of original rule applications gave a satisfiable derivation for the same nine-to-one control. The generator links every premise to its witness and carries the rule constraints into a single SMT check. [One-byte control](site-1-to-1.smt2) · [Tight control](site-9-to-1.smt2) · [Derivation generator](tight-witness.py) · [Result](logs/tight-witness.log)

A native library built from the same translation units also passed 66,049 two-pass tests. They covered every pair of bytes following `%`, one mixed payload for each length 1–512, and the nine-byte equality case. Each call's output bytes and reported length were checked against Python's `unquote_to_bytes`, including outputs containing NUL. [Native reference](native-check.py) · [Results](logs/native.log)

## Reproduce the measurements

Use InductIR commit `4a1755092007dad49636c96d3509c32897d0e292` with its pinned development shell, LLVM 14.0.6, SeaHorn 14.0.0-8927801 and Z3 4.15.1. From the repository root, build the CLI and enter this report directory. Each solver command below is a separate run. [Measurement manifest](experiment.json)

```sh
nix develop
cargo build --locked -p inductir_cli
cd reports/libcurl-verification
z3 -st fp.engine=spacer timeout=300000 rlimit=0 unescape.smt2
../../target/debug/inductir verify --mode baseline --qgen --timeout-ms 300000 --rlimit 100000000 unescape.smt2
../../target/debug/inductir verify --mode hybrid --config ../../inductir.toml --log-level debug --timeout-ms 300000 --rlimit 100000000 unescape.smt2
z3 certificate.smt2
z3 fp.engine=spacer timeout=60000 site-1-to-1.smt2
python3 tight-witness.py site-9-to-1.smt2 | z3 -in
```

For a fresh export, download the official release archive (SHA-256 `f4619a1e2474c4bbfedc88a7c2191209c8334b48fa1f4e53fd584cc12e9120dd`). Run the following in a scratch directory containing the harness and export script. Use the archived CHC for exact comparisons and certificate replay, since SeaHorn can reorder predicate arguments on regeneration. [Release archive](https://curl.se/download/curl-8.14.1.tar.xz) · [Harness](unescape.c) · [Export script](export.sh)

```sh
tar -xf curl-8.14.1.tar.xz
cmake -S curl-8.14.1 -B config -DHTTP_ONLY=ON -DCURL_USE_OPENSSL=OFF -DCURL_USE_SECTRANSP=OFF -DBUILD_CURL_EXE=OFF -DBUILD_TESTING=OFF -DCURL_USE_LIBPSL=OFF -DCURL_ZLIB=OFF -DCURL_BROTLI=OFF -DCURL_ZSTD=OFF
sh export.sh
```

To repeat the native control on macOS, copy `native-check.py` into the scratch directory and run the following after the bitcode export.

```sh
opt -internalize -internalize-public-api-list=curl_easy_unescape,curl_free -globaldce -globalopt -globaldce -O1 all.bc -o native.bc
clang -dynamiclib native.bc -o libunescape.dylib
python3 native-check.py
```
