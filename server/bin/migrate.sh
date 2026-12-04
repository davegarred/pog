#!/bin/bash
set -euo pipefail

# Runs Flyway from the public image so no local install is needed.
# --network host matches the db service in docker-compose.yml (network_mode: host),
# so localhost:5432 reaches the Postgres container.
MIGRATIONS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../db/migrations" && pwd)"

docker run --rm \
  --network host \
  -v "${MIGRATIONS_DIR}:/flyway/sql:ro" \
  flyway/flyway:latest \
  -url="jdbc:postgresql://localhost:5432/pog_server?user=pog_user" \
  -password="pog_pass" \
  -locations="filesystem:/flyway/sql" \
  migrate
