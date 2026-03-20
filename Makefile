.PHONY: build test bench report clean

build:
	cargo build --release

test:
	cargo test

bench:
	cargo bench

report:
	cargo run --release -- --workload steady --records 10000 --format markdown

clean:
	cargo clean
