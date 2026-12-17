.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1303 demo
grafico: build
	./bin/ara1303 grafico assets/grafico.svg
serve: build
	./bin/ara1303 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1303 grafico /tmp/ara1303-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1303-grafico-check.svg
	./bin/ara1303 demo > /dev/null
	./bin/ara1303 explore exemplo/rede.json > /dev/null
clean:
	cargo clean
