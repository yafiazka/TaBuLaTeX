.PHONY: dev build test check fmt lint

dev:
	cd app && npm run tauri dev

build:
	cd app && npm run tauri build

test:
	./scripts/cargo-env.sh test --workspace
	cd app && npm test

check:
	./scripts/cargo-env.sh fmt --all -- --check
	./scripts/cargo-env.sh clippy --workspace --all-targets -- -D warnings
	cd app && npm run lint && npm run check && npm test

fmt:
	./scripts/cargo-env.sh fmt --all
