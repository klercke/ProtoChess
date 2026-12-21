default:
    @just --list

fmt:
  cargo fmt --all

clippy:
  cargo clippy --all-targets --all-features

lint: fmt clippy

check:
  cargo check

test:
  cargo nextest run --no-fail-fast

build:
  cargo build --release

run:
  cargo run --release

coverage:
  cargo llvm-cov nextest --workspace --html --open

test-deep:
  cargo nextest run --workspace --run-ignored all

