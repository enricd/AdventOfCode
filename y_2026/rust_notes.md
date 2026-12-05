# AOC 2026 - Rust

## Setup

rustup --version
rustup update stable
rustup default stable
cargo --version && rustc --version

rustup component add clippy rustfmt rust-src

cargo new y_2026

cargo run --bin day01
cargo run --release --bin day01   # for the slower puzzles later on

