default:
    @just --list

db-up:
    docker compose up -d

db-down:
    docker compose down

dev: db-up
    cargo watch -x run

migrate-add name:
    sqlx migrate add {{name}}
