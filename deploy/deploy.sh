#!/usr/bin/env bash
# Reads a gzipped `finance:next` image from stdin and puts it into service.
set -euo pipefail
umask 077
cd "$(dirname "$0")"

gunzip | docker load --quiet
docker compose up -d --wait db

mkdir -p backups
dump="backups/$(date -u +%Y%m%dT%H%M%SZ).dump"
docker compose exec -T db pg_dump -U finance -Fc finance </dev/null >"$dump.tmp"
mv "$dump.tmp" "$dump"
ls -1t backups/*.dump | tail -n +8 | xargs -r rm --

previous=$(docker image inspect -f '{{.Id}}' finance:latest 2>/dev/null || true)

rollback() {
    # Public CI logs must not carry the application's own logs.
    echo "Falló el despliegue. Mira 'docker compose logs app' en el servidor." >&2
    if [ -n "$previous" ]; then
        docker tag "$previous" finance:latest
        docker compose up -d --wait app >&2 && echo "Se ha vuelto a la versión anterior." >&2
    fi
    exit 1
}
trap rollback ERR

docker tag finance:next finance:latest
docker compose run --rm -T app ./finance migrate --force </dev/null
docker compose up -d --wait app

trap - ERR
docker rmi finance:next >/dev/null
docker image prune -f >/dev/null
echo "Desplegado."
