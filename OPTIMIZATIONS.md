# Optimizations
Run on `cargo r --release -- --samples 5 --maxdepth 5`
Build on `cargo clean ; cargo build --release`

## Base
(This is commit 0493ab8)
Build: `31.57s`
Run: `115.137s`

## `rand` -> `fastrand`
Build: `32.10s`
Run: `129.307s`