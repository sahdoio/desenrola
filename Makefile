# Desenrola — development commands.
#
# Hybrid setup: PostgreSQL and Redis run in Docker (docker-compose.yml); the Rust API and the
# Next.js app run on the host with hot reload. Every target loads .env, so the API, the tools
# and the tests all see the same configuration.
#
#   make            list the targets
#   make go         first run / daily start: infra up, deps, migrations, then dev

-include .env
export

WEB_PORT ?= 3031

DC      := docker compose --file docker-compose.yml
BACKEND := cd backend &&
WEB     := cd frontend &&
CLI     := cargo run --quiet --

# Positional arguments: `make db-migration create_users`, `make test auth`
ARGS := $(filter-out $(firstword $(MAKECMDGOALS)),$(MAKECMDGOALS))

.DEFAULT_GOAL := help
.PHONY: help go go-hard env up down restart ps logs setup dev api web preview \
	db-migrate db-rollback db-status db-reset db-fresh db-migration db-shell db-test-reset redis-shell \
	test lint fmt clean

help: ## Show this help
	@printf "\nUsage: make <target> [args]\n\n"
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'
	@printf "\n"

# ---------------------------------------------------------------------------- lifecycle

go: env up setup db-migrate dev ## Start everything: infra, deps, migrations, API + web

go-hard: env ## Full reset: wipe the database and Redis volumes, then `make go`
	$(DC) down --volumes
	@$(MAKE) go

env: ## Create .env from .env.example when missing
	@test -f .env || (cp .env.example .env && echo "Created .env from .env.example")

up: env ## Start PostgreSQL and Redis (waits until healthy)
	$(DC) up -d --wait

down: ## Stop the containers (data is kept)
	$(DC) down

restart: down up ## Restart the containers

ps: ## Show the containers
	$(DC) ps

logs: ## Follow the container logs
	$(DC) logs -f --tail=20

setup: ## Fetch crates and install npm packages
	$(BACKEND) cargo fetch
	$(WEB) npm install

# ---------------------------------------------------------------------------- run

dev: db-migrate ## Run the API (hot reload) and the web app together
	@$(MAKE) -j2 api web

api: ## Run only the API (hot reload with watchexec when installed: brew install watchexec)
	@if command -v watchexec >/dev/null; then \
		$(BACKEND) watchexec --restart --watch src --exts rs,sql,json -- cargo run -- serve; \
	else \
		$(BACKEND) $(CLI) serve; \
	fi

web: ## Run only the web app (next dev)
	$(WEB) npm run dev -- --port $(WEB_PORT)

preview: ## Build the web app for Cloudflare Workers and run it locally (wrangler)
	$(WEB) npm run preview

# ---------------------------------------------------------------------------- database

db-migrate: ## Apply pending migrations
	$(BACKEND) $(CLI) migrate up

db-rollback: ## Roll back the last migration
	$(BACKEND) $(CLI) migrate down

db-status: ## List migrations and their state
	$(BACKEND) $(CLI) migrate status

db-reset: ## Roll back every migration
	$(BACKEND) $(CLI) migrate reset

db-fresh: ## Roll back every migration and apply them again
	$(BACKEND) $(CLI) migrate fresh

db-migration: ## Create a reversible migration: make db-migration create_users
	$(BACKEND) $(CLI) migrate create $(ARGS)

db-shell: ## Open psql on the development database
	$(DC) exec postgres psql -U $(POSTGRES_USER) -d $(POSTGRES_DB)

db-test-reset: ## Recreate the test database (drops schemas left by failed tests)
	$(DC) exec postgres psql -U $(POSTGRES_USER) -d $(POSTGRES_DB) -c "DROP DATABASE IF EXISTS desenrola_test" -c "CREATE DATABASE desenrola_test"

redis-shell: ## Open redis-cli
	$(DC) exec redis redis-cli

# ---------------------------------------------------------------------------- quality

test: up ## Run the backend tests: make test [filter]
	$(BACKEND) cargo test $(ARGS)

lint: ## cargo fmt --check + clippy, then frontend lint + build (type check)
	$(BACKEND) cargo fmt --check
	$(BACKEND) cargo clippy --all-targets -- -D warnings
	$(WEB) npm run lint
	$(WEB) npm run build

fmt: ## Format the Rust code
	$(BACKEND) cargo fmt

clean: ## Remove build output (backend/target, frontend/.next, frontend/.open-next)
	rm -rf backend/target frontend/.next frontend/.open-next

# Swallow positional arguments so `make test auth` does not look for a target.
%:
	@:
