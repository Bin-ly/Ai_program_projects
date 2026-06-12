.PHONY: dev build test clean docker-up docker-down

# Development
dev-backend:
	cd backend && cargo run --package knowflow-server

dev-frontend:
	cd frontend && npm run dev

dev: docker-up
	@echo "Starting development environment..."

# Build
build-backend:
	cd backend && cargo build --release

build-frontend:
	cd frontend && npm run build

build: build-backend build-frontend

# Test
test-backend:
	cd backend && cargo test

test-frontend:
	cd frontend && npm run test

test: test-backend test-frontend

# Docker
docker-up:
	docker-compose up -d

docker-down:
	docker-compose down

docker-logs:
	docker-compose logs -f

# Database
db-init:
	psql -U postgres -d knowflow -f backend/migrations/001_initial.sql

# Clean
clean:
	cd backend && cargo clean
	rm -rf frontend/node_modules frontend/dist

# Lint
lint-backend:
	cd backend && cargo clippy

lint-frontend:
	cd frontend && npm run lint

lint: lint-backend lint-frontend

# Format
fmt-backend:
	cd backend && cargo fmt

fmt-frontend:
	cd frontend && npm run format

fmt: fmt-backend fmt-frontend