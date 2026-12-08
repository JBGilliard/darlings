# Darlings task runner. Run `just` to list the recipes.
#
# A step that needs Rust or the app skips itself while Cargo.toml or
# app/package.json does not exist. The same recipes work in every phase.

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

rust_present := path_exists("Cargo.toml")
app_present := path_exists("app/package.json")
rust_skipped := "echo 'Skipped: Cargo.toml not found.'"
app_skipped := "echo 'Skipped: app/package.json not found.'"

[private]
default:
    @just --list

# Install the Rust toolchain, the Rust tools and the JS dependencies.
setup:
    rustup toolchain install
    cargo install --locked typos-cli cargo-deny
    {{ if app_present == "true" { "pnpm --dir app install --frozen-lockfile" } else { app_skipped } }}

# Run every check that CI runs.
check: typos rust-fmt-check rust-clippy rust-test rust-deny app-biome app-types app-test

# Format Rust and TypeScript.
fmt: rust-fmt app-fmt

# Run the Rust and UI tests.
test: rust-test app-test

# Run the app with hot reload.
dev:
    {{ if app_present == "true" { "pnpm --dir app tauri dev" } else { error("The app does not exist yet.") } }}

# Make a release build for the current platform.
build:
    {{ if app_present == "true" { "pnpm --dir app tauri build" } else if rust_present == "true" { "cargo build --workspace --release" } else { error("Nothing to build yet.") } }}

# Make a synthetic project of 500,000 words in a new folder and measure it.
perf folder:
    cargo run --release -p darlings-core --example generate_project -- {{ folder }}
    cargo run --release -p darlings-core --example measure_project -- {{ folder }}

# Create or update the GitHub labels from .github/labels.yml. Needs sh and an authenticated gh.
labels:
    #!/usr/bin/env sh
    set -eu
    value() { sed -e 's/^[^:]*: *//' -e 's/^"//' -e 's/"$//'; }
    name=""
    while IFS= read -r line; do
        case "$line" in
            "- name:"*) name=$(printf '%s' "$line" | value) ;;
            "  color:"*) color=$(printf '%s' "$line" | value) ;;
            "  description:"*)
                description=$(printf '%s' "$line" | value)
                gh label create "$name" --color "$color" --description "$description" --force
                ;;
        esac
    done < .github/labels.yml

[private]
typos:
    typos

[private]
rust-fmt:
    {{ if rust_present == "true" { "cargo fmt --all" } else { rust_skipped } }}

[private]
rust-fmt-check:
    {{ if rust_present == "true" { "cargo fmt --all --check" } else { rust_skipped } }}

[private]
app-dist:
    {{ if app_present == "true" { "pnpm --dir app build" } else { app_skipped } }}

[private]
rust-clippy: app-dist
    {{ if rust_present == "true" { "cargo clippy --workspace --all-targets --all-features -- -D warnings" } else { rust_skipped } }}

[private]
rust-test: app-dist
    {{ if rust_present == "true" { "cargo test --workspace" } else { rust_skipped } }}

[private]
rust-deny:
    {{ if rust_present == "true" { "cargo deny check" } else { rust_skipped } }}

[private]
app-fmt:
    {{ if app_present == "true" { "pnpm --dir app exec biome check --write --config-path=.. ." } else { app_skipped } }}

[private]
app-biome:
    {{ if app_present == "true" { "pnpm --dir app exec biome check --config-path=.. ." } else { app_skipped } }}

[private]
app-types:
    {{ if app_present == "true" { "pnpm --dir app exec tsc --noEmit" } else { app_skipped } }}

[private]
app-test:
    {{ if app_present == "true" { "pnpm --dir app exec vitest run" } else { app_skipped } }}
