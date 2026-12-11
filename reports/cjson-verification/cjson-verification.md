# cJSON verification measurements

On cJSON 1.7.19, Sol 6.2 found 43 inductive lemmas sufficient to prove that the output cursor of `parse_string` cannot precede its allocation base at the final terminator write, under the user-space allocation contract described below. Replaying the saved lemmas proved **1/1** in **1.44 s**. On the identical Horn clauses, standalone Spacer and InductIR baseline returned **0/1** in all six configurations tested, including two with ten minutes and unlimited solver resources per run. The separate upper-bound obligation remains open.

## Reproduce the measurements

Use the InductIR checkout at commit `4a1755092007dad49636c96d3509c32897d0e292` with its pinned development shell (LLVM 14, SeaHorn 14 and Z3 4.15.1). Python 3 runs the saved tool-call replay. From the repository root:

```sh
nix develop
cargo build --locked -p inductir_cli
export PATH="$PWD/target/debug:$PATH"
cd reports/cjson-verification
```

With a compatible `inductir` on `PATH`, run the baseline from this folder. The original resource-capped run returned **UNKNOWN, 0/1**. The complete 43-lemma batch is documented in the predicate table below.

```sh
contract=artifacts/sassert/public-api/agent/5min/malloc-contract
goal="$contract/userspace-642.smt2"
inductir verify --mode baseline --timeout-ms 120000 --rlimit 100000000 "$goal"
```

To repeat the increased-budget runs on the same CHC, run each command separately. The wall-clock budgets below are in milliseconds. Solver results near a deadline can depend on system load.

```sh
inductir verify --mode baseline --timeout-ms 600000 --rlimit 0 "$goal"
inductir verify --mode baseline --qgen --timeout-ms 600000 --rlimit 0 "$goal"
z3 fp.engine=spacer timeout=180000 rlimit=500000000 fp.xform.transform_arrays=true fp.xform.array_blast=true "$goal"
z3 fp.engine=spacer timeout=180000 rlimit=500000000 fp.xform.inline_eager=false fp.xform.inline_linear=false "$goal"
z3 fp.engine=spacer timeout=180000 rlimit=500000000 fp.spacer.global=true "$goal"
z3 fp.engine=spacer timeout=120000 rlimit=0 fp.xform.slice=false "$goal"
```

To rerun the earlier frontend experiments, use the saved bitcode. The last two commands use the embedded `sassert` with automatic instrumentation disabled. The user-space allocation contract was added **after** export, so the final contract experiment starts from the saved `userspace-642.smt2`.

```sh
inductir verify --raw --null-check --timeout-ms 600000 --rlimit 100000000 artifacts/parse.bc
inductir verify --entry parse_string --bounds-check --timeout-ms 30000 --rlimit 100000000 artifacts/cJSON.bc
inductir verify --entry parse_string --timeout-ms 30000 --rlimit 100000000 artifacts/sassert/cJSON.bc
inductir verify --raw --timeout-ms 30000 --rlimit 100000000 artifacts/sassert/public-api/public.bc
```

For a fresh lemma discovery run, provide a compatible model configuration with your own service credentials and set its turn limit to 100. The original run used Sol 6.2.

```sh
inductir verify --mode hybrid --config "$MODEL_CONFIG" --timeout-ms 300000 --rlimit 100000000 "$goal"
```

## What was measured

The inputs were LLVM bitcode and SeaHorn constrained Horn clauses (CHCs). SeaHorn 14 generated the small-step, interprocedural memory encoding. InductIR ran Z3 Spacer as baseline. In hybrid mode the agent could inspect rules, propose predicate interpretations and call the same verifier. A result of **k/n** counts distinct error targets proved unreachable across calls for one fixed program. The program verdict is `SAFE` only when all targets are proved. `REACHABLE_IN_CHC` means the model admits the error. `UNKNOWN` covers an inconclusive solver response, and `PENDING` means the target has no completed answer.

The three measurements below use different denominators. The first counts incoming null-error rules across a parser harness, the second tests bounds in a string parser, and the final one isolates a single branch of a hand-written assertion. Rule numbers are local to an export.

## 1. Null dereferences through cJSON_Parse

The harness allocates 32 bytes, fills the first 31 with nondeterministic characters, terminates the array with NUL and calls `cJSON_Parse(input)`. With `--raw --null-check`, instrumentation reported **309 inserted checks**. The small-step export contains 2,120 rules and one query, `main@verifier.error.split`. One forwarding rule derives it from `main@verifier.error`, which has **98 incoming rules**. InductIR gives each incoming rule a fresh target and preserves its complete body, including guards, arguments and binders. This allows all 98 targets to be queried from one export. Several instrumented sites may share a target after the frontend transformations. [Original null-check CHC](artifacts/null-check/export/original.smt2)

| Run on the same bitcode | Wall-clock budget | Recorded outcome |
|---|---:|---|
| Baseline | 10 min | 73/98 proved, 25 unresolved |
| Agent | 10 min | 73/98 with an empty batch, then 75/98 with two lemmas. A provider error interrupted the run before a final verdict. |
| Agent, 6.1 Terra | 15 min | Final `UNKNOWN`, 75/98. Successive batches of 0, 0, 5 and 0 lemmas reached 74, 75, 75 and 75 cumulative proofs. |

All three used `rlimit=100000000`. The five lemmas in the 15-minute run concern UTF-8 loop progress according to the agent's recorded summary. They added zero proved targets. The two-goal difference from the 10-minute baseline was already present after repeated empty calls under a different time budget. That run does not establish a lemma-assisted gain on the null checks.

## 2. Bounds at the output of parse_string

With `--entry parse_string --bounds-check`, the instrumented IR contained `sea.is_dereferenceable(address, width)` at memory accesses. The allocation request size was visible at the indirect allocator call. The CHC did not supply a usable allocation contract connecting that returned address, its requested extent and every later dereference. The 30-second baseline returned **0/3**. It reported `rule-253` reachable in the CHC, `rule-309` unknown and `rule-344` pending. [Bounds CHC](artifacts/bounds-check/original.smt2)

To track the intended property explicitly, we turned off both automatic check passes. We saved `output_capacity = allocation_length + sizeof("")`, passed it to the existing allocation hook, and added one assertion immediately before `*output_pointer = '\0'`:

```c
sassert((uintptr_t)output_pointer >= (uintptr_t)output &&
        (uintptr_t)output_pointer - (uintptr_t)output < output_capacity);
```

The first conjunct protects the lower bound. After it holds, the second requires space for the one-byte terminator. At the direct `parse_string` entry the caller and its allocation hooks were abstract. Both baseline and agent returned **0/2** and both error branches were reachable in that CHC.

We then called `cJSON_ParseWithLength(input, n)` through its public API with the default hooks, 32 initialized nondeterministic bytes and an unsigned `n` restricted to 0–32. The assertion preserved the requested capacity as an operand of the upper-bound check. The allocation address still lacked an address-range guarantee. The two error branches in this export were:

| Target | Error condition at the terminator write |
|---|---|
| `rule-642` | Unsigned cursor address is below the allocation base. |
| `rule-644` | Lower-bound check passed and unsigned cursor offset is at least the requested capacity. |

The 30-second baseline and agent each returned **0/2**. A baseline with unrolled input initialization also returned 0/2 (120 s, unlimited `rlimit`). With separate 120-second queries and `rlimit=100000000`, both individual branches exhausted the resource limit. A five-minute agent run obtained inductive facts about numerical cursor progress, including across UTF-16 conversion, and ended at **0/2**. These inconclusive runs alone establish neither branch's reachability. [Public-entry CHC](artifacts/sassert/public-api/original.smt2)

## 3. The allocation contract changes the lower-bound obligation

SeaHorn represents the relevant addresses as integers and encodes unsigned comparison by splitting on their signs. In the original export, signed numerical progress could coexist with a change from a negative address to zero. A manual derivation confirmed that the original CHC permits the lower-bound error. This was a result about the modeled allocator. The replay with the user-space contract rejected that derivation, and a separate check confirmed that execution could still reach the assertion site.

We added the following assumption to eight allocation sites in the CHC. For result `p` and requested size `n`, either allocation fails with `p = 0`, or `p > 0`, `n >= 0` and `p + n <= 2^63 - 1`. This models successful allocations in the positive, signed-representable user address range. A separate unsigned 64-bit no-wrap variant also excluded the old derivation, but the same manual certificate failed induction there. All final agent and baseline comparisons below use the **positive user-space** variant.

To isolate the lower bound, we retained the Horn rules and copied the full body of `rule-642` into a rule deriving the fresh relation `branch642`, then queried that relation. The fixed input was `userspace-642.smt2`, SHA-256 `9207ac3d750c0a4c7e787daee5e168e80e4cb425e3cfc5615589fc0a7fd73a35`. Its single target excludes the upper-bound branch. [Final CHC](artifacts/sassert/public-api/agent/5min/malloc-contract/userspace-642.smt2)

### Baseline on the fixed CHC

The original baseline exhausted 100 million resource units after about 25 s. Removing the resource cap with a 120 s deadline also gave 0/1. The subsequent sweep used the same file with no supplied interpretations. The two InductIR runs each had a ten-minute wall-clock budget. Additional settings used the Z3 4.15.1 CLI with `fp.engine=spacer`. Some runs overlapped, so elapsed times are per-process wall times.

| Configuration | Time budget | Resource limit | Outcome |
|---|---:|---:|---|
| InductIR baseline | 600 s | unlimited | 0/1, deadline |
| InductIR baseline, `--qgen` | 600 s | unlimited | 0/1, deadline |
| `fp.xform.transform_arrays=true`, `fp.xform.array_blast=true` | 180 s | 500 million | unknown, canceled at deadline |
| `fp.xform.inline_eager=false`, `fp.xform.inline_linear=false` | 180 s | 500 million | unknown, canceled at deadline |
| `fp.spacer.global=true` | 180 s | 500 million | unknown, canceled at deadline |
| `fp.xform.slice=false` | 120 s | unlimited | unknown, canceled at deadline |

### Agent on the fixed CHC

The agent received clean runs without manual certificates, old conversations or saved lemmas. All runs below had five minutes and `rlimit=100000000`. The final comparison changed both model and turn limit, so these runs cannot isolate the effect of either change.

| Run | Observed outcome |
|---|---|
| Initial contract run | 0/1. The agent found an inductive UTF-16 monotonicity summary and stopped after about 3 min 07 s. |
| Prompt tracing missing facts backwards | 0/1. The agent stopped after about 3 min 20 s. Offline checking accepted its last 42 lemmas. Adding a separately identified exit fact sufficed to prove the goal. |
| Prompt also propagating established facts forwards and retrying after resource exhaustion | 0/1 after 3 min 31 s. The agent exhausted 30 turns. Its 12-lemma batch was inductive, while its 40-lemma candidate failed on `rule-598`. |
| Sol 6.2, 100 turns, same prompt | First sufficient batch of 43 at **1 min 54 s**. At **2 min 38 s**, a 44-lemma batch explicitly included `branch642 = false` and passed induction. The old verifier still reported **0/1** at the five-minute deadline. |
| Replay of the first 43 with the updated verifier | One local `run_solver` call, **1/1 SAFE** in **1.44 s** end to end. |

The prior verifier attempted direct goal exclusion only for quantified batches. The 43 are quantifier-free, so it validated induction, gave them to Spacer as predicate covers and waited for another reachability answer. Spacer exhausted its budget. The updated verifier first checks induction, then checks every rule deriving each pending target with that target interpreted as empty. A successful check settles the target. An inconclusive or unsuccessful goal check leaves the query to Spacer. An unrelated invariant or an invariant valid on only one incoming path cannot establish this result. The successful replay used the saved first 43 verbatim, without a lemma on `branch642`.

### Exact lemmas in the successful replay

At `main@_351`, `arg2` is the output base and `(select arg0 arg1)` is the output cursor. The agent established `0 <= base <= cursor`. Both values are therefore nonnegative and their unsigned comparison agrees with integer ordering. This excludes the full guard of `rule-642`. The other 42 interpretations propagate this fact through the parser or establish the UTF-16 helper's cursor monotonicity. The table groups identical SMT-LIB formulas. Each predicate listed in a row received its own copy, with arguments local to that predicate.

| Predicates | SMT-LIB interpretation | Count |
|---|---|---:|
| `main@_351` | `(and (>= arg2 0) (>= (select arg0 arg1) arg2))` | 1 |
| `main@_309`, `main@_311`, `main@_313`, `main@_318`, `main@NewDefault52.i`, `main@_325`, `main@_328`, `main@_331`, `main@_334`, `main@_337`, `main@_340`, `main@_345`, `main@NodeBlock50.i` | `(and (>= arg8 0) (>= (select arg0 arg6) arg8))` | 13 |
| `main@LeafBlock53.i` | `(=> (not arg0) (and (>= arg9 0) (>= (select arg1 arg7) arg9)))` | 1 |
| `main@NewDefault.i`, `main@LeafBlock.i` | `(>= arg2 0)` | 2 |
| `main@_348` | `(and (>= arg9 0) (>= (select arg2 arg7) arg9))` | 1 |
| `main@LeafBlock28.i`, `main@LeafBlock34.i`, `main@LeafBlock36.i`, `main@LeafBlock40.i`, `main@LeafBlock26.i`, `main@LeafBlock24.i`, `main@LeafBlock22.i`, `main@LeafBlock2.i`, `main@NodeBlock44.i`, `main@NodeBlock46.i`, `main@NodeBlock48.i`, `main@NodeBlock38.i`, `main@NodeBlock30.i`, `main@NodeBlock32.i`, `main@NodeBlock.i` | `(and (>= arg9 0) (>= (select arg0 arg6) arg9))` | 15 |
| `utf16_literal_to_utf8` | `(=> (and arg0 (not arg1) (not arg2)) (>= (select arg10 arg15) (select arg9 arg15)))` | 1 |
| `utf16_literal_to_utf8@.split`, `utf16_literal_to_utf8@_shadow.mem.88.2` | `(>= (select arg5 arg8) (select arg4 arg8))` | 2 |
| `utf16_literal_to_utf8@_shadow.mem.88.1`, `utf16_literal_to_utf8@_162`, `utf16_literal_to_utf8@_166`, `utf16_literal_to_utf8@_br85`, `utf16_literal_to_utf8@_shadow.mem.88.0`, `utf16_literal_to_utf8@_153`, `utf16_literal_to_utf8@_149` | `(>= arg6 0)` | 7 |

## Verification inputs

| Experiment | LLVM bitcode and solver inputs |
|---|---|
| Null checks through cJSON_Parse | [parse.bc](artifacts/parse.bc) · [original.smt2](artifacts/null-check/export/original.smt2) |
| Automatic bounds checks in parse_string | [cJSON.bc](artifacts/cJSON.bc) · [original.smt2](artifacts/bounds-check/original.smt2) |
| Direct assertion in parse_string | [cJSON.bc](artifacts/sassert/cJSON.bc) · [original.smt2](artifacts/sassert/original.smt2) |
| Public API assertion and isolated branches | [public.bc](artifacts/sassert/public-api/public.bc) · [original.smt2](artifacts/sassert/public-api/original.smt2) · [rule-642.smt2](artifacts/sassert/public-api/rule-642.smt2) · [rule-644.smt2](artifacts/sassert/public-api/rule-644.smt2) |
| Public API with unrolled input initialization | [public.bc](artifacts/sassert/public-api/unrolled/public.bc) · [original.smt2](artifacts/sassert/public-api/unrolled/original.smt2) |
| Public API agent exports (30 s and 5 min respectively) | [30 s export](artifacts/sassert/public-api/agent/original.smt2) · [5 min export](artifacts/sassert/public-api/agent/5min/original.smt2) |
| Rule 642 with allocation contracts | [userspace-642.smt2](artifacts/sassert/public-api/agent/5min/malloc-contract/userspace-642.smt2) · [nowrap64-642.smt2](artifacts/sassert/public-api/agent/5min/malloc-contract/nowrap64-642.smt2) |
| Manual Z3 checks of the lower-bound obligation | [reach642.smt2](artifacts/sassert/public-api/agent/5min/manual-642-p4gjtydg/reach642.smt2) · [local-642.smt2](artifacts/sassert/public-api/agent/5min/manual-642-p4gjtydg/local-642.smt2) · [derivation.smt2](artifacts/sassert/public-api/agent/5min/manual-642-p4gjtydg/derivation.smt2) · [replay.smt2](artifacts/sassert/public-api/agent/5min/manual-642-p4gjtydg/replay.smt2) |
| Contract replay and assertion-site reachability checks | [userspace-old-replay.smt2](artifacts/sassert/public-api/agent/5min/malloc-contract/userspace-old-replay.smt2) · [nowrap64-old-replay.smt2](artifacts/sassert/public-api/agent/5min/malloc-contract/nowrap64-old-replay.smt2) · [userspace-reaches-check.smt2](artifacts/sassert/public-api/agent/5min/malloc-contract/userspace-reaches-check.smt2) |
