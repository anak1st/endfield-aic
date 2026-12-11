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

server *args:
  cargo run -p aic-server -- {{args}}

web:
  cd web && pnpm dev

desktop-dev:
  cd desktop && pnpm dev

desktop-build:
  cd desktop && pnpm build
