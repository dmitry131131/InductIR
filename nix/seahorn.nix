{ lib, stdenv, llvmPackages_14, inputs, boost, cmake, git, gmp, makeWrapper, ninja, python3, z3 }:

stdenv.mkDerivation {
  pname = "seahorn";
  version = "14.0.0-${builtins.substring 0 7 inputs.seahorn.rev}";
  src = inputs.seahorn;

  nativeBuildInputs = [ cmake git makeWrapper ninja python3 ];
  buildInputs = [ llvmPackages_14.llvm boost gmp z3 ];

  postUnpack = ''
    cp -R ${inputs.sea-dsa} "$sourceRoot/sea-dsa"
    cp -R ${inputs.llvm-seahorn} "$sourceRoot/llvm-seahorn"
    cp -R ${inputs.clam} "$sourceRoot/clam"
    chmod u+w "$sourceRoot/clam"
    cp -R ${inputs.crab} "$sourceRoot/clam/crab"
    chmod -R u+w "$sourceRoot"
  '';

  cmakeFlags = [
    "-DLLVM_DIR=${llvmPackages_14.llvm.dev}/lib/cmake/llvm"
    "-DZ3_EXECUTABLE=${z3}/bin/z3"
    "-DZ3_INCLUDE_DIR=${z3.dev}/include"
    "-DZ3_LIBRARY=${z3.lib}/lib/libz3${stdenv.hostPlatform.extensions.sharedLibrary}"
    "-DSEA_ENABLE_LLD=OFF"
    "-DCLAM_INCLUDE_ALL_DOMAINS=OFF"
  ];

  # This upstream revision still installs the removed Python inc module.
  postPatch = ''
    sed -i '/^#define HOUDINI__HH_$/a #include <list>' include/seahorn/Houdini.hh
    substituteInPlace include/seahorn/Expr/Smt/Z3.hh \
      --replace-fail "swap(src.model, dst.model)" "std::swap(src.model, dst.model)"
    # Keep both the stand-alone pass and the upstream smc pipeline addressable.
    substituteInPlace py/sea/commands.py \
      --replace-fail "super(SimpleMemoryChecks, self).__init__('smc'," "super(SimpleMemoryChecks, self).__init__('smc-pass',"
    substituteInPlace py/CMakeLists.txt \
      --replace-fail "DIRECTORY inc DESTINATION lib/seapy" "DIRECTORY inc DESTINATION lib/seapy OPTIONAL"
    # Upstream's CPack architecture probe predates Apple Silicon.
    substituteInPlace CMakeLists.txt \
      --replace-fail "target_architecture(CMAKE_TARGET_ARCH)" "set(CMAKE_TARGET_ARCH ${stdenv.hostPlatform.parsed.cpu.name})"
  '';

  postInstall = ''
    test -x "$out/bin/seahorn"
    patchShebangs "$out/bin/sea"
    wrapProgram "$out/bin/sea" --prefix PATH : ${lib.makeBinPath [ llvmPackages_14.clang llvmPackages_14.llvm ]}
    "$out/bin/sea" horn --help > /dev/null
  '';
}
