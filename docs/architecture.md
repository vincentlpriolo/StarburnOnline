# Starburn Online — Architecture

Ring 1 implements the data model layer only. See the master architecture document for full system design.

## Current State (Ring 1)

- Complete data model in `backend/src/models/`
- Project skeleton with empty modules for engine, actors, db, api
- Docker infrastructure for CockroachDB and ScyllaDB
- Theme token system for manufacturer UI themes
- No simulation logic, database queries, API handlers, or UI components

## Dependency Flow

```
UI → API → Engine → Models
```

Layers never reach inward. Models know nothing about engine logic. Engine knows nothing about UI. This is enforced by module structure.

## Database Tier Separation

- **ScyllaDB** — hot game state (positions, engagement state, live markets, real-time crew status)
- **CockroachDB** — persistent truth (chronicle, crew histories, economic transactions, faction state, accounts)

## Ring 2 Targets

- Database schema matching Rust models
- CockroachDB migrations
- ScyllaDB table definitions
- Basic persistence: save a ship, load a ship, confirm data survives restart
