# Configuration
APP_NAME=mockex-engine
PORT ?= 9001
DOCKER_COMPOSE=docker compose
COMPOSE_ARGS=--build

.PHONY: help dev prod build-dev build-prod clean logs stop test

help:
	@echo ""
	@echo "Usage:"
	@echo "  make dev [PORT=9001]        Run in development mode with live reloading"
	@echo "  make prod [PORT=9001]       Run in production mode (optimized binary)"
	@echo "  make build-dev              Just build the dev container"
	@echo "  make build-prod             Just build the prod container"
	@echo "  make stop                   Stop all containers"
	@echo "  make logs                   View logs"
	@echo "  make clean                  Remove all containers and volumes"
	@echo "  make test                   Run Rust unit tests"
	@echo ""

# Dev mode with live reloading
dev:
	PORT=$(PORT) $(DOCKER_COMPOSE) --profile dev up $(COMPOSE_ARGS)

# Production mode with optimized binary
prod:
	PORT=$(PORT) $(DOCKER_COMPOSE) --profile prod up $(COMPOSE_ARGS)

# Build only
build-dev:
	$(DOCKER_COMPOSE) --profile dev build

build-prod:
	$(DOCKER_COMPOSE) --profile prod build

# Stop and logs
stop:
	$(DOCKER_COMPOSE) down

logs:
	$(DOCKER_COMPOSE) logs -f

# Clean all containers and volumes
clean:
	$(DOCKER_COMPOSE) down -v --remove-orphans

# Rust unit tests
test:
	cargo test --all --verbose -- --no-capture