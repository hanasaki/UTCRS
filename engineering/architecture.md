> Original design reference. For current commands, service profiles and measurements see the [development portal](../docs/site/index.html).

<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# System design and deployment
Hanaden UTCRS is an independent Linux test evidence tool. Praxis may request verification and decide promotion. No build step imports Praxis. The facade exposes Rust modules for embedded consumers. Unix clients can stay language independent.

```mermaid
flowchart TD
    Local["Unix pipeline"] --> Channel
    Pair["Inherited socket pair"] --> Channel
    Service["Local socket listener"] --> Channel
    Channel --> Dispatcher
    Dispatcher --> Engine
    Rust["Rust consumer"] --> Engine
    Engine --> Evidence
    Evidence --> SQLite
    Evidence --> Comparison
    Comparison --> Publisher
```

## Transport
Start without arguments for standard Unix filters. Each UTF-8 line holds one JSON request of at most 8 MiB including the newline. Preserve caller id. Respond with result or error and flush immediately. EOF exits. Malformed JSON yields one error and allows recovery. Oversize or invalid UTF-8 ends the channel. Keep logs on stderr. A run response batches its events. The separate relay command validates and flushes each envelope as it arrives.

```mermaid
sequenceDiagram
    participant Caller
    participant Pipe
    participant Dispatcher
    participant Worker
    Caller->>Pipe: NDJSON request
    Pipe->>Dispatcher: Decode frame
    alt Supported operation
        Dispatcher->>Worker: Typed request
        Worker-->>Pipe: Result
    else Invalid input
        Dispatcher-->>Pipe: Error
    end
    Pipe-->>Caller: Flush correlated reply
```

## Deployment boundary
Docker is packaging. The same process reads inherited handles. A supervisor owns restarts and can pass a connected Unix stream on stdin and stdout. Optional serve mode accepts one local connection at a time in a mode 0700 directory. It uses a file lock and a five-second socket read and write timeout. The directory is for one trusted user. Never expose this endpoint to untrusted clients.

```mermaid
flowchart TB
    Supervisor --> Native["Native process"]
    Supervisor --> Docker["Debian slim"]
    Docker --> Pipe["Standard streams"]
    Native --> Pipe
    Pipe --> Unshare["User and network namespace"]
    Unshare --> Bwrap["PID, mount, IPC and UTS isolation"]
    Bwrap --> Test["Test in temporary directory"]
    Test --> Capture["Bounded output and exit code"]
    Unshare -->|Denied| Error
    Bwrap -->|Denied| Error
```

The runner binds /usr read-only, starts with an empty environment except PATH, creates disposable /tmp, and provides isolated /dev and /proc. The initial network namespace contains loopback only. No checkout is mounted. Only installed test programs are available. Commands run in deterministic ID order. Each stream retains up to 65536 bytes. Default timeout is 30000 ms. Startup failure never falls back to host execution. Use reviewed fixtures only. Namespace isolation alone cannot constrain all resource use. The explicit run-trusted command is local CLI only.

## Process lifecycle
```mermaid
stateDiagram-v2
    [*] --> Waiting
    Waiting --> Decode : line
    Decode --> Reply : bad_json
    Decode --> Execute : valid
    Execute --> Reply : outcome
    Reply --> Waiting : flush
    Waiting --> Stopped : EOF
    Waiting --> Stopped : invalid_frame
    Stopped --> [*]
```
