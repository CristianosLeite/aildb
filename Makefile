# make             the executable, target/release/aildb. The embedding
#                  engine is llama.cpp, which is compiled from its
#                  sources: it needs CMake, a C++ compiler and libclang
# make test        what a pull request must pass: the format of the
#                  sources, the lints and every test, once as the
#                  executable is distributed and once with the engine
#                  and the stop points of the tests, and the scores in a
#                  release build; no model file and no network
# make test-model MODEL=FILE
#                  the tests that need a model file of GGUF
CARGO ?= cargo
TESTING = --features fake-embedder,failpoints

all:
	$(CARGO) build --release

test:
	$(CARGO) fmt --check
	$(CARGO) clippy --all-targets -- -D warnings
	$(CARGO) clippy --all-targets $(TESTING) -- -D warnings
	$(CARGO) test
	$(CARGO) test $(TESTING)
	$(CARGO) test --release --test oracle_search --test search_threads --test search_int8 --test search_groups

test-model:
	AILDB_TEST_MODEL=$(abspath $(MODEL)) $(CARGO) test -- --ignored

.PHONY: all test test-model
