# make        the executable, target/release/aildb
# make test   what a pull request must pass: the format of the sources,
#             the lints and every test; no model file and no network
CARGO ?= cargo

all:
	$(CARGO) build --release

test:
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) test
	$(CARGO) test --features failpoints --test "kill_*"

.PHONY: all test
