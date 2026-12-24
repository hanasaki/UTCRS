<!-- Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only -->
# CLI reference
Run from the workspace root after cargo build --frozen. Use unique output filenames.

    hanaden-utcrs doctor | --version
    hanaden-utcrs inventory SUITE
    hanaden-utcrs run SUITE NEW.ndjson
    hanaden-utcrs run-trusted SUITE NEW.ndjson
    hanaden-utcrs validate STREAM
    hanaden-utcrs replay STREAM
    hanaden-utcrs ingest tap|bats|cargo|junit|trx|go|legacy|ndjson|sarif FILE
    hanaden-utcrs report SUITE OBSERVATIONS.json
    hanaden-utcrs export OBSERVATIONS.json
    hanaden-utcrs coverage LCOV_OR_XML...
    hanaden-utcrs compare OLD.json NEW.json
    hanaden-utcrs init DB
    hanaden-utcrs evidence DB STREAM
    hanaden-utcrs baseline DB NAME RUN_ID
    hanaden-utcrs restore DB NAME
    hanaden-utcrs history DB
    hanaden-utcrs trends DB
    hanaden-utcrs relay < EVENTS
    hanaden-utcrs pipe
    hanaden-utcrs serve PRIVATE_DIRECTORY
    hanaden-utcrs request PRIVATE_DIRECTORY '{"id":1,"op":"ping"}'

Exit 0 indicates successful processing, 1 a negative report gate, 2 command or infrastructure error. Pipe clients must inspect each reply. Only use run-trusted with reviewed local commands. It gives the test your account permissions. The default run uses a separate network namespace and Bubblewrap with read-only /usr and disposable /tmp. Do not provide secrets in test arguments or captures.

## Consumer publication
    hanaden-utcrs publish SUITE OBSERVATIONS OUTPUT [CONTEXT [BASELINE [LCOV...]]]

This uses the SDK reporting module. Publication writes HTML, JSON, JUnit and local viewer dependencies even for a negative qualification result. Supply a dedicated output directory. Use trusted context containing docs, title, version and optional metrics. For the two-PDF profile run the export step after publication. Open index.html directly.

## Pipe examples
    {"id":"a","op":"ping"}
    {"id":"b","op":"ingest","format":"tap","data":"1..1\nok 1 smoke"}
    {"id":"c","op":"report","suite":{"id":"check","tests":[{"id":"smoke"}]},"observations":[{"id":"smoke","status":"pass"}]}
    {"id":"d","op":"run","suite":{"id":"check","tests":[{"id":"echo","argv":["/bin/echo","yes"],"contains":"yes"}]}}

The remaining requests are validate with event, coverage with data and replay with data. Approval decisions belong to the consumer. A successful pipe exit only means that the stream was processed.
