# inductir_seahorn

Runs the SeaHorn frontend and Horn exporter on LLVM bitcode. Exports contain the original SMT-LIB text, tool log, and commands needed to reproduce the export. For concrete replay, the adapter extracts the ordered i32 inputs from a SeaHorn counterexample harness.
