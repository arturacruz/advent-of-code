#!/bin/bash
cargo new $1
cd $1
cargo add --path ../../advent-of-code-lib
mkdir assets
touch assets/input.txt
touch assets/test.txt
touch src/part1.rs
touch src/part2.rs
