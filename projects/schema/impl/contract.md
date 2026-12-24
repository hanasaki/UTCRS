<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# Executable architecture
These fenced blocks are build inputs. The Rust build script reads the labeled edges, table columns and operation names. Unsupported changes must break compilation or conformance tests. Maintain the grammar one declaration per line.

## Run lifecycle
The first event opens exactly one run. Repeated events use the Active self-loop. Each event must carry the same run identifier. A closed stream cannot be extended.

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Active : RUN_START
    Active --> Active : TEST_START
    Active --> Active : TEST_END
    Active --> Active : LOG_EVENT
    Active --> Active : HEARTBEAT
    Active --> Active : PERFORMANCE_METRIC
    Active --> Active : SECURITY_FINDING
    Active --> Active : QUALITY_ASSESSMENT
    Active --> Active : ARTIFACT_PROVENANCE
    Active --> Active : COVERAGE_CHUNK
    Active --> Closed : RUN_END
    Closed --> [*]
```

## Per-test protocol
Concurrent identifiers may interleave. Overlapping attempts for a single identifier are invalid. A later complete retry stays in the ledger.

```mermaid
sequenceDiagram
    participant Runner
    participant Listener
    participant Ledger
    Runner->>Listener: TEST_START
    Listener->>Ledger: append
    loop Optional observations
        Runner->>Listener: LOG_EVENT
        Runner->>Listener: HEARTBEAT
    end
    Runner->>Listener: TEST_END
    Listener->>Ledger: append
```

## Local message routes
Each edge label maps to a request operation. The CLI rejects any route outside this list. The dispatcher has no trusted-host execution route.

```mermaid
flowchart TD
    Stream -->|ping| Identity
    Stream -->|run| Jail
    Stream -->|report| Inventory
    Stream -->|validate| Schema
    Stream -->|coverage| Measures
    Stream -->|ingest| Decoder
    Stream -->|replay| Ledger
    Jail --> Ledger
    Ledger --> Inventory
    Inventory --> Rollup
```

## Evidence database
Fields are mandatory. PK denotes a single-column primary key. FK identifies a reference to the parent primary key. The generator emits SQLite DDL from this model.

```mermaid
erDiagram
    runs ||--o{ baselines : anchors
    runs {
        TEXT id PK
        TEXT digest
        TEXT raw
    }
    baselines {
        TEXT name PK
        TEXT id FK
    }
```
