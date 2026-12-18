.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1471 demo
serve: build
	./bin/ara1471 serve
grafico: build
	./bin/ara1471 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1471 grafico /tmp/ara1471-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1471-grafico-check.svg
	./bin/ara1471 demo > /dev/null
	./bin/ara1471 track exemplo/projects.json > /dev/null
clean:
	cargo clean
