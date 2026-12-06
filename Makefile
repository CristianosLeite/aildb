# make        the executable, target/release/aildb
# make test   what a pull request must pass: the format of the sources,
#             the lints and every test, the scores also in a release
#             build; no model file and no network
CARGO ?= cargo

all:
	$(CARGO) build --release

test:
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) test
	$(CARGO) test --features failpoints --test "kill_*"
	$(CARGO) test --release --test oracle_search --test search_threads --test search_int8 --test search_groups

.PHONY: all test
