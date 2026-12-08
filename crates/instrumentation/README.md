# inductir_instrumentation

Runs an ordered list of InductIR passes on an LLVM 14 bitcode module and verifies the transformed IR. The `inductir-instrument struct-field-null input.bc -o output.bc` command runs the same pass independently.

The struct-field null check guards the base pointer at a load or store through a constant-index, inbounds structure GEP in address space zero. For `p->field`, testing the derived field address can hide a null `p` when LLVM simplifies the GEP. The pass tests the base at the point of access and calls `verifier.error()` on the null path. It follows pointer bitcasts and nested structure GEPs. A load, phi or select that supplies the base is checked as a single pointer value.

The SeaHorn frontend runs this pass after entry preprocessing and before SeaHorn's ordinary load/store null checks.
