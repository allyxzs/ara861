# ARA 861 — Papelaria Criativa
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara861 demo

serve: build
	./bin/ara861 serve

grafico: build
	./bin/ara861 grafico assets/grafico.svg

assets: build
	python3 tools/make_assets.py

check: test build
	./bin/ara861 grafico $${TMPDIR:-/tmp}/grafico-861.svg
	diff assets/grafico.svg $${TMPDIR:-/tmp}/grafico-861.svg

clean:
	cargo clean
