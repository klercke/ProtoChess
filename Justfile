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
  cargo nextest run

build:
  cargo build --release

run:
  cargo run --release

cli:
  cargo run --bin cli --release

