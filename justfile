# Tasks for prop.  Run inside the flake's dev shell (direnv, or `nix develop`).

# List the recipes.
default:
    @just --list

# Build the library.
build:
    cargo build --all-targets

# Run every test: unit, integration (proptest + rstest) and doc tests.
test *args:
    cargo test --all-features {{args}}

# Time the provers on families of formulas; arguments filter the families.
bench *args:
    cargo bench --bench provers -- {{args}}

# Lint at the levels Cargo.toml sets (every clippy group denied); warnings are errors too.
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Format the code.
fmt:
    cargo fmt

# Check formatting without touching the files.
fmt-check:
    cargo fmt --check

# Build the documentation, failing on any rustdoc warning.
doc-check:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items

# Build the documentation and open it.
doc:
    cargo doc --no-deps --open

# Everything CI should run: formatting, lints, docs, tests.
check: fmt-check clippy doc-check test

# Build the library with Cargo.toml's rust-version, the oldest Rust it claims.
msrv-check:
    nix develop .#msrv --command cargo build --target-dir target/msrv

# Same checks in a fresh dev shell, so they run on the flake's toolchain.
nix-check:
    nix develop --command just check
