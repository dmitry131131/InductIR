# inductir_seahorn

Runs the SeaHorn frontend and Horn exporter on LLVM bitcode files. Exports contain the input bitcode, the generated SMT-LIB text, the tool log, and the commands needed to reproduce the export.

For `--null-check`, entry preprocessing runs first. The `inductir_instrumentation` crate then guards struct-field bases before SeaHorn adds its ordinary load/store checks.
