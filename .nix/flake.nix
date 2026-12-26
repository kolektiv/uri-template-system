{
  description = "URI Template System";

  inputs = {
    flake-utils.url = "github:numtide/flake-utils";
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

    rust-overlay = {
      url = "github:oxalica/rust-overlay";

      inputs = {
        nixpkgs.follows = "nixpkgs";
      };
    };
  };

  outputs = {
    flake-utils,
    nixpkgs,
    rust-overlay,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (
      system: let
        overlays = [(import rust-overlay)];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        rust = (
          if builtins.pathExists ../rust-toolchain.toml
          then pkgs.rust-bin.fromRustupToolchainFile ../rust-toolchain.toml
          else if builtins.pathExists ../rust-toolchain
          then pkgs.rust-bin.fromRustupToolchainFile ../rust-toolchain
          else
            pkgs.rust-bin.stable.latest.default.override {
              extensions = [
                "rust-src"
                "rustfmt"
              ];
            }
        );
        # The oldest toolchain the published crates promise to build with: the
        # workspace's `rust-version`, read from the manifest so that the two
        # cannot drift apart.
        rustVersion = (builtins.fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.rust-version;
        rustMinimum = pkgs.rust-bin.stable.${rustVersion}.minimal;
        # Checks that promise (`msrv`), as CI's minimum version job does: the
        # dependencies resolved afresh to versions which that toolchain can
        # build, then the published crates checked with it. `Cargo.lock` holds
        # the latest versions, for everything else, and is put back afterwards.
        msrv = pkgs.writeShellScriptBin "msrv" ''
          set -euo pipefail
          cd "$(git rev-parse --show-toplevel)"
          lock="$(mktemp)"
          cp Cargo.lock "$lock"
          trap 'mv "$lock" Cargo.lock' EXIT
          CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS=fallback cargo generate-lockfile
          PATH="${rustMinimum}/bin:$PATH" cargo check --locked --package uri-template-system --target-dir target/msrv "$@"
        '';
      in
        with pkgs; {
          devShells.default = mkShell {
            buildInputs = [
              cargo-deny
              cargo-release
              cloc
              curl
              gnuplot
              just
              msrv
              rust
            ];

            shellHook = ''
              mkdir -p ./.cargo/bin
              export CARGO_HOME=$(realpath ./.cargo)
              export PATH=$(realpath ./.cargo/bin):$PATH
            '';
          };
        }
    );
}
