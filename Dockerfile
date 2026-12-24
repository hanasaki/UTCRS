# Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
FROM debian:trixie-slim
LABEL org.opencontainers.image.authors="Frederick Bloom" org.opencontainers.image.licenses="AGPL-3.0-only"
COPY LICENSE NOTICE /usr/share/doc/hanaden-utcrs/
RUN apt-get update && apt-get install --no-install-recommends -y bubblewrap util-linux procps && rm -rf /var/lib/apt/lists/*
COPY bin/hanaden-utcrs /usr/local/bin/
USER 65532:65532
ENTRYPOINT ["/usr/local/bin/hanaden-utcrs"]
CMD ["pipe"]
