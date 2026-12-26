# Nix

This directory contains a simple Nix Flake which can be used to provide an appropriate
Rust environment for development. Run `nix develop .nix` at the repository root to enter
the development shell. This can be made automatic using `direnv`, by creating a `.envrc`
file in the root of the repository, containing the following (presuming that your
installation of `direnv` has Nix Flake support):

```
use flake .nix
```

For security reasons, this file is ignored by Git.

## Toolchains

The development shell takes its toolchain from [`rust-toolchain.toml`](../rust-toolchain.toml),
a nightly pinned by date so that the shell, `rustup` and CI all agree on one compiler,
one `rustfmt` and one set of Clippy lints. Move the date to move all three.

The published crates also promise to build with an older toolchain: `rust-version` in
the workspace [`Cargo.toml`](../Cargo.toml). The shell offers `msrv` to check that
promise, as CI's minimum version job does. [`Cargo.lock`](../Cargo.lock) holds the
latest versions of everything, the tests' and benches' dependencies included, and
those are newer than the old toolchain can build. So `msrv` resolves the dependencies
afresh to versions which the old toolchain can build (the choice Cargo makes for a
user on that toolchain), checks the published crates with it, and puts `Cargo.lock`
back as it was.

## Tools

The development shell also offers `just` (the tasks in [`.justfile`](../.justfile),
of which `just check` is everything CI's check job runs), `cargo-release` (which the
`release` task uses), `cargo-deny` (the audit CI runs, against [`deny.toml`](../deny.toml)),
and `gnuplot` for Criterion's reports.
