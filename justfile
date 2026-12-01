set dotenv-load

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

sync file:
    curl -s -X POST http://127.0.0.1:8080/api/sync \
      -H "X-Sync-Token: $APP_SYNC_TOKEN" \
      --data-binary "@{{file}}"
    @echo ""

sync-all:
    for f in content/posts/*.md; do just sync "$f"; done
