# This Makefile targets Ubuntu, different builds may require steps other than those in the 'prepare' stage

.PHONY: clean
clean: 
	cargo clean

.PHONY: prepare
prepare:
	cargo install cargo-audit

check:
	cargo audit
	cargo clippy

build:
	cargo build --release --bin pog
	cargo build --release --bin gateway
	cargo build --release --bin commands

test: build
	cargo test --features integration-tests

package: check_params build
	mkdir -p server/build
	mkdir -p gateway/build
	cp target/release/pog server/build/
	cp target/release/gateway gateway/build/
	gcloud storage cp gs://$(POG_GCP_BUCKET)/gateway.crt gateway/build/
	cd server;docker build . -t pog_server
	cd gateway;docker build . -t pog_gateway

deploy: check_params test package
	docker tag pog_server $(POG_REPO)/pog_server:latest
	docker tag pog_gateway $(POG_REPO)/pog_gateway:latest
	docker push $(POG_REPO)/pog_server:latest
	docker push $(POG_REPO)/pog_gateway:latest

check_params:
ifndef POG_REPO
	$(error POG_REPO is undefined)
endif
ifndef POG_GCP_BUCKET
	$(error POG_GCP_BUCKET is undefined)
endif
