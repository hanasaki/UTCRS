# Run locally or in a container

[Publish Cargo packages](cargo.html) · [Distribute via mise](mise.html) · [Installation guide](../../files/install.md)

The same application supports interactive commands and long-running input. Keep the caller’s trust boundary explicit when choosing a mode.

| Mode | Intended use | Check |
|---|---|---|
| Embedded Rust | In-process analysis | Build a consumer without the executable |
| CLI | Build or operator invocation | Compare the exit status and report |
| Standard streams | Repeated requests from a parent process | Match response IDs to requests |
| Unix socket | Serial clients under one trusted account | Test startup, private directory permissions and a second client |
| Container | Packaged standard-stream process | Check non-root identity and input/output |

## Smoke test

```sh
hanaden-utcrs --version
printf '%s\n' '{"id":"hello","op":"ping"}' | hanaden-utcrs pipe
```

The reply should echo the request ID and identify the application. An error reply needs inspection even when the process exits successfully.

## Operating limits

Only execute reviewed commands. The trusted runner inherits account permissions. A successful ping does not establish that a host permits user namespaces or Bubblewrap. Qualify isolation on the intended host before using the execution path.

## Profile services

`hanaden-utcrs service PATH` reads a TOML profile. Use `mode = "pipe"` for the
existing local pipeline. Use this example for a serial loopback analysis service.
Choose an available port. Port zero requests an ephemeral port shown at startup.

```toml
mode = "tcp"
listen = "127.0.0.1:18731"
session_ms = 3000
```

- Run in foreground with `hanaden-utcrs service analysis.toml`.
- Run detached with `hanaden-utcrs daemon start analysis.toml`. The parent waits for a bound listener and control directory before reporting success.
- Use `hanaden-utcrs client analysis.toml '{"op":"ping","id":1}'` with a fixed port.
- Use `hanaden-utcrs daemon status analysis.toml` to retrieve the effective address, PID and session budget.
- Change session_ms, then use `hanaden-utcrs daemon reload analysis.toml`. A changed endpoint requires restart. Invalid changes preserve current settings.
- Use `hanaden-utcrs daemon stop analysis.toml` to stop after the active session. Monitor detached instances through status. Prefer foreground operation under a service manager.

Keep the profile in a trusted, writable, owner-controlled directory. Control uses
a private adjacent PATH.run directory, owner-only atomic request/reply files, UUIDv7 instance checks and one
instance lock. Use the same profile path for administration. Other local users
can access loopback. Do not send sensitive data or expose the port externally.
TCP only accepts ping, report, ingest, coverage, replay and validate. Local
execution requires the original pipe or private Unix service. Requests and
responses use LF-terminated UTF-8 JSON up to 8 MiB including LF. One connection
at a time, with a total socket budget of 1 to 5000 ms. The budget ends socket
I/O, not a CPU-bound operation. Control actions run between connections.

Five service checks passed for the development build. The historical Unix socket endpoint remains separate. Its server and client both returned an OS permission error during qualification.

[Review deployment evidence](../../quality/index.html)

<!-- Copyright © 2026 Frederick Bloom · Hanaden | SPDX-License-Identifier: AGPL-3.0-only -->
