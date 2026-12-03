set windows-shell := ["pwsh.exe", "-NoLogo", "-Command"]

default:
  @just --list

check:
  cargo check --workspace

test:
  cargo test --workspace

cli *args:
  cargo run -p aic-cli -- {{args}}

build-release:
  cargo build --release -p aic-cli
