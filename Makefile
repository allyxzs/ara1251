# ARA 1251 Pricing Consultant — Rust, no external crates.
.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1251 demo
grafico: build
	./bin/ara1251 grafico assets/grafico.svg
serve: build
	./bin/ara1251 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1251 grafico /tmp/ara1251-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1251-grafico-check.svg
	./bin/ara1251 demo > /dev/null
	./bin/ara1251 diagnose exemplo/dados.json > /dev/null
clean:
	cargo clean
