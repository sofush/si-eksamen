# Eksamensprojekt

## Opgavebeskrivelse

### The order was saved, but the event disappeared

An order service commits an order and crashes before publishing OrderPlaced. Compare direct publication with a transactional outbox and an idempotent consumer. Stop the process at the critical points and show whether an order is lost or processed twice. Keep the workflow to an order and one downstream service.
