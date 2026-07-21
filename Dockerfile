# Two-stage build for avail-monitor (Avail epoch/era block-count + validator-set monitor).
# src/avail_api.rs is committed subxt codegen, so no node/artifacts are needed at build.
# Cargo.lock is committed (with wildcard sp-* deps) → build with --locked.

# ---- build ----
FROM rust:1.82-bookworm AS builder
WORKDIR /app
RUN apt-get update && apt-get install -y --no-install-recommends \
      pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY . .
RUN cargo build --release --locked \
    && strip target/release/avail-monitor

# ---- runtime ----
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends \
      ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/avail-monitor /usr/local/bin/avail-monitor
# Optional: bake a validator stash->name map for nicer alerts.
# COPY offchain_identities.json /app/offchain_identities.json

# Config comes from the environment (set per-app in porto.toml), so testnet/mainnet
# differ only by config and no endpoint change needs a rebuild:
#   WS_URL             RPC endpoint       — read by the binary via structopt env
#   SLACK_WEBHOOK_URL  Slack webhook URL  — read by post_to_slack (injected from SSM)
# RUST_LOG is a fallback default; --health-port defaults to 3030.
ENV RUST_LOG=info
EXPOSE 3030

# Only `chain-monitor` is the long-running service; the other subcommands
# (traverse / epoch-blocks / secondary-authors) are one-shot CLIs — not for porto.
ENTRYPOINT ["avail-monitor"]
CMD ["chain-monitor"]
