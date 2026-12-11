# libb64 verification measurements

InductIR proved the exact number of bytes emitted by libb64 1.2 when the caller splits an input between two encoding calls. The agent produced a sufficient batch of **34 lemmas in 258.44 s**. Five baseline runs on the same Horn clauses returned **0/1**, including a five-minute InductIR run with unlimited solver resources. An independently constructed certificate gives a locally reproducible proof. [Hybrid log](logs/hybrid.log) · [Run manifest](experiment.json)

## What was measured

The harness initializes the encoder, calls `base64_encode_block` twice on consecutive chunks, then calls `base64_encode_blockend`. The bytes, the input length `n` from 0 to 485, and the split from 0 to `n` are nondeterministic. Both empty chunks and splits within a three-byte group are possible. The single hand-written `sassert` checks the sum of the three reported output lengths. SeaHorn exported 72 rules and one error query with automatic checks disabled. [Harness](stream.c) · [Fixed CHC](stream.smt2)

The expected total is `4 × ceil(n/3) + floor(n/54) + 1`. Every complete group of three input bytes produces four Base64 characters. A partial group receives padding at finalization. This version inserts a newline after every 18 complete groups and always writes a final newline. For example, splitting 54 bytes after byte 53 gives 70 bytes from the first call, three from the second and one from finalization. The total is 74, including two newlines. [Upstream source archive](libb64-1.2.tar.gz)

## Baseline and agent on the fixed CHC

| Mode | Wall deadline | Resource limit | Elapsed | Result |
|---|---:|---:|---:|---|
| [InductIR baseline](logs/baseline.log) | 300 s | 100 million | 5.09 s | UNKNOWN, 0/1 |
| [InductIR baseline with qgen](logs/qgen.log) | 300 s | 100 million | 18.30 s | UNKNOWN, 0/1 |
| [Spacer with global guidance](logs/global.log) | 90 s | Unlimited | 90.10 s | unknown, deadline |
| [Spacer with eager and linear inlining disabled](logs/noinline.log) | 90 s | Unlimited | 90.19 s | unknown, deadline |
| [InductIR baseline](logs/uncapped.log) | 300 s | Unlimited | 300.32 s | UNKNOWN, deadline |
| [InductIR hybrid](logs/hybrid.log) | 300 s | 100 million | 258.44 s | **SAFE, 1/1** |

The first four baseline runs finished before the agent started. The uncapped five-minute baseline overlapped the hybrid run. The agent received only the fixed CHC. Its empty batch exhausted the resource limit. Four successive 32-lemma batches failed validation, first because of a sort mismatch and then on rules 32, 58 and 61. The final 34-lemma batch proved the query. The CLI recorded the verdict and the batch sizes. The exact formulas available below come from the independent manual certificate. [Discovery log](logs/hybrid.log) · [Manual formulas](manual-lemmas.json)

## Independent proof and controls

Let `x` be bytes consumed and `y` bytes emitted within a call. Let `p₀, p` be the starting and current encoder phases (0, 1 or 2), and `c₀, c` the starting and current counts of completed groups on the line (0 through 17). The manual certificate propagates this identity across the processing steps.

```text
54y = 73x + 19(p₀ − p) + 3(c₀ − c)
```

The phase and line count at the end of the first call become the starting values of the second, so their contributions cancel when the two identities are added. The final phase determines the padding. The certificate uses two interpretations for initialization, 19 for block encoding, seven for finalization and six for the harness and error path. Z3 returned `unsat` for every rule violation and for the final error query, 73 checks in all. InductIR accepted the 34 manual interpretations in **0.056 s**. [Certificate](certificate.smt2) · [Check log](logs/certificate.log) · [Local replay](logs/replay.log)

A separate CHC confirmed that an input of three bytes split after one byte reaches the successful assertion. Native libb64 also matched an independent Base64 reference byte for byte in all 236,682 tests covering every length and split on two input patterns. [Reachability control](site-n3-cut1.smt2) · [Native reference](native-reference.py) · [Native results](logs/native.log)

## Reproduce the measurements

Use InductIR commit `4a1755092007dad49636c96d3509c32897d0e292` in its pinned development shell, with LLVM 14, SeaHorn 14 and Z3 4.15.1. From this report directory, use the saved CHC (SHA-256 `f8d1cc98c1923e1d161f658253527a011173eaccf30cdedbd31ca16ce53f51f8`) for solver comparisons. Fresh exports can reorder memory arguments. The manifest contains the frontend and native build commands. [Linked bitcode](linked.bc) · [Manifest](experiment.json)

```sh
z3 fp.engine=spacer fp.spacer.global=true timeout=90000 rlimit=0 stream.smt2
../../target/debug/inductir verify --mode baseline --timeout-ms 300000 --rlimit 0 stream.smt2
../../target/debug/inductir verify --mode hybrid --config ../../inductir.toml --timeout-ms 300000 --rlimit 100000000 stream.smt2
z3 certificate.smt2
z3 fp.engine=spacer site-n3-cut1.smt2
```
