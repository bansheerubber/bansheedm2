#!/bin/sh
cargo build --release
sudo cp ./target/release/bansheedm2 /usr/bin/bansheedm2
