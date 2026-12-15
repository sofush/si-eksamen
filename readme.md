# Eksamensprojekt

## Opgavebeskrivelse

### En ordre bliver gemt: direkte publicering vs outbox

En service gemmer en ordre, men afbryder processen, inden den når at publicere et event 'OrderPlaced'. Sammenlign publicering af events (via message queue) med en løsning baseret på en 'transactional outbox' og en idempotent forbruger.

## Runtime feature flag værdier

`order-service` servicen bruger feature flag til at vælge, om direkte publicering af events (RabbitMQ) og/eller outbox (database tranaktioner) skal benyttes. Man kan ændre ved disse feature flags med enten miljøvariablene `OUTBOX_ENABLED` og `SKIP_EVENTS` (i docker-compose.yml) eller APIen (ved runtime). APIen kan bruges således:

```sh
# Hent feature flag værdier
curl http://localhost:9000/api/features

# Benyt en outbox tabel med database transaktioner
curl -X PATCH http://localhost:9000/api/features \
  -H 'content-type: application/json' \
  -d '{"outbox": true, "skip_events": false}'

# Publicer events gennem message queue (RabbitMQ)
curl -X PATCH http://localhost:9000/api/features \
  -H 'content-type: application/json' \
  -d '{"outbox": false, "skip_events": false}'

# Slå både events og outbox fra
curl -X PATCH http://localhost:9000/api/features \
  -H 'content-type: application/json' \
  -d '{"outbox": false, "skip_events": true}'
```

## Outbox-tabellen

Når flaget `outbox=true`, skriver order-service en række i `outbox` i samme transaktion som ordren. En baggrundsworker læser rækker fra outbox-tabellen og reserverer varer. For at se rækkerne i outboxen og det aktuelle lager kan følgende kommandoer bruges:

```sh
task outbox
task stock
```

Eller direkte:

```sh
docker compose exec postgres-order \
  psql -U order-service-db -d order-service-db \
  -c 'select id, order_id, resolved_at from outbox order by id;'

docker compose exec postgres-order \
  psql -U order-service-db -d order-service-db \
  -c 'select id, name, stock from products order by id;'
```

