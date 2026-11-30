.PHONY: build test lint release

build:
	cargo build

test:
	cargo test

lint:
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

release: lint test
	cargo build --release
