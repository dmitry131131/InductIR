{
  description = "InductIR development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.05";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
    seahorn = {
      url = "github:seahorn/seahorn/892780176731ec8e97bbb9f6b172fcacd77a8ff4";
      flake = false;
    };
    sea-dsa = {
      url = "github:seahorn/sea-dsa/dev14";
      flake = false;
    };
    clam = {
      url = "github:seahorn/clam/dev14";
      flake = false;
    };
    crab = {
      url = "github:seahorn/crab/dev";
      flake = false;
    };
    llvm-seahorn = {
      url = "github:seahorn/llvm-seahorn/dev14";
      flake = false;
    };
  };

  outputs = inputs@{ nixpkgs, rust-overlay, ... }:
    let
      systems = [ "aarch64-darwin" "x86_64-linux" "aarch64-linux" ];
      forSystems = nixpkgs.lib.genAttrs systems;
      pkgsFor = system: import nixpkgs { inherit system; overlays = [ (import rust-overlay) ]; };
      seaFor = pkgs: pkgs.callPackage ./nix/seahorn.nix { inherit inputs; };
    in {
      packages = forSystems (system: {
        seahorn = seaFor (pkgsFor system);
      });

      devShells = forSystems (system:
        let
          pkgs = pkgsFor system;
          llvm = pkgs.llvmPackages_14;
          rust = pkgs.rust-bin.stable."1.94.1".default.override {
            extensions = [ "rust-src" "rust-analyzer" ];
          };
          chcTools = [ rust pkgs.z3 pkgs.git ];
        in {
          chc = pkgs.mkShell { packages = chcTools; };
          default = (pkgs.mkShell.override { stdenv = llvm.stdenv; }) {
            packages = chcTools ++ [
              llvm.clang
              llvm.llvm
              inputs.self.packages.${system}.seahorn
            ];
            # The Rust toolchain also propagates nixpkgs' default C compiler.
            shellHook = ''
              export PATH="${llvm.clang}/bin:$PATH"
            '';
          };
        });
    };
}
