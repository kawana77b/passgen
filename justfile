# Show available recipes
default:
    @just --list

# Build the debug binary
build:
    cargo build

# Build the size-optimized release binary
release:
    cargo build --release --locked

# Run passgen with the given arguments
[positional-arguments]
run *args:
    cargo run --quiet -- "$@"

# Install the binary to ~/.cargo/bin
install:
    cargo install --path . --locked

# Format source code
fmt:
    cargo fmt

# Check formatting and run clippy
lint:
    cargo fmt --check
    cargo clippy --all-targets -- -D warnings

# Run tests
test:
    cargo test

# Remove build artifacts
clean:
    cargo clean

# Install development tools (cargo-about)
setup:
    cargo install --locked --features cli cargo-about

# Generate CREDITS file from dependencies
credits:
    cargo about generate --locked --fail about.hbs --output-file CREDITS
