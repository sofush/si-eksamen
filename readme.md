# Eksamensprojekt

## Opgavebeskrivelse

### The order was saved, but the event disappeared

An order service commits an order and crashes before publishing OrderPlaced. Compare direct publication with a transactional outbox and an idempotent consumer. Stop the process at the critical points and show whether an order is lost or processed twice. Keep the workflow to an order and one downstream service.

## Runtime feature flag værdier

`order-service` servicen bruger feature flag til at vælge, om events (message queue) og/eller outbox (database tranaktioner) skal benyttes. Man kan ændre ved disse feature flags med enten miljøvariablene `OUTBOX_ENABLED` og `SKIP_EVENTS` (i docker-compose) eller APIen (ved runtime). APIen kan bruges således:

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

For at se rækkerne i outboxen kan følgende kommando bruges:

```sh
docker compose exec postgres-order \
  psql -U order-service-db -d order-service-db -c 'select * from outbox;'
```

