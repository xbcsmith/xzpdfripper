# Makefile for the Rust project
PACKAGE  = https://github.com/BC-Smith_sasinst/pdfripper.git
BINARY   = bin/pdfripper
COMMIT  ?= $(shell git rev-parse --short=16 HEAD)

TOOLS    = $(CURDIR)/tools

# Allow tags to be set on command-line, but don't set them
# by default
override TAGS := $(and $(TAGS),-tags $(TAGS))


V = 0
Q = $(if $(filter 1,$V),,@)
M = $(shell printf "\033[34;1mpdfripper ▶\033[0m")

# Variables
CARGO = cargo
PROJECT_NAME = pdfripper

# Default target
all: build

SAGE = $(TOOLS)/sage
$(SAGE): ;$(info $(M) building sage...)
	@mkdir -p $(TOOLS)
	$Q cd sage && go run sage.go -compile $@ -debug

.PHONY: sage
sage: | $(SAGE) ; $(info $(M) building sage...) @ ## Build sage tools

# Build the project
build: ; $(info $(M) running cargo build...) @ ## Runs a cargo build
	$Q $(CARGO) build

build-linux: ; $(info $(M) running cargo build with target x86_64-unknown-linux-gnu...) @ ## Runs a cargo build with target x86_64-unknown-linux-gnu
	$Q $(CARGO) build --target x86_64-unknown-linux-gnu

build-aarch64: ; $(info $(M) running cargo build with target aarch64-unknown-linux-gnu...) @ ## Runs a cargo build with target aarch64-unknown-linux-gnu
	$Q $(CARGO) build --target aarch64-unknown-linux-gnu

build-windows: ; $(info $(M) running cargo build with target x86_64-pc-windows-msvc...) @ ## Runs a cargo build with target x86_64-pc-windows-msvc
	$Q $(CARGO) build --target x86_64-pc-windows-msvc

build-macos: ; $(info $(M) running cargo build with target x86_64-apple-darwin...) @ ## Runs a cargo build with target x86_64-apple-darwin
	$Q $(CARGO) build --target x86_64-apple-darwin

# Run the project
run: ; $(info $(M) running cargo run...) @ ## Runs a cargo run
	$Q $(CARGO) run

# Run tests
test: ; $(info $(M) running cargo test...) @ ## Runs a cargo test
	$Q $(CARGO) test

# Coverage (cargo-llvm-cov)
coverage: ; $(info $(M) running cargo llvm-cov...) @ ## Runs code coverage with cargo-llvm-cov (requires llvm-tools-preview)
	$Q rustup component add llvm-tools-preview
	$Q $(CARGO) llvm-cov --workspace --all-features --summary-only

# Clean the project
clean: ; $(info $(M) running cargo clean...) @ ## Runs a cargo clean
	$Q $(CARGO) clean
	@rm -rvf tools

# Format the code
format: ; $(info $(M) running cargo fmt...) @ ## Runs a cargo fmt
	$Q $(CARGO) fmt

# Check for warnings and errors
check: ; $(info $(M) running cargo check...) @ ## Runs a cargo check
	$Q $(CARGO) check

# Lint the code
lint: ; $(info $(M) running cargo clippy...) @ ## Runs a cargo clippy
	$Q $(CARGO) clippy

install: ; $(info $(M) running cargo install...) @ ## Runs a cargo install
	$Q $(CARGO) install --path .

megalint: ; $(info $(M) running all the things...) @ ## Runs all the things
	$Q $(CARGO) fmt --all \
	    && $(CARGO) check --all-targets --all-features \
		&& $(CARGO) clippy --all-targets --all-features -- -D warnings \
		&& $(CARGO) nextest run --all-features \
		&& $(CARGO) test --doc

# Generate documentation
doc: ; $(info $(M) running cargo doc...) @ ## Runs a cargo doc
	$Q $(CARGO) doc --open

help:
	@grep -E '^[ a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
        awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-15s\033[0m %s\n", $$1, $$2}'

.PHONY: all build run test coverage clean format check lint install megalint doc help
