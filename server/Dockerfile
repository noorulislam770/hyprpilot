FROM rust:1.92-slim-bookworm AS builder
WORKDIR /app
COPY Cargo.toml ./
COPY src ./src
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
RUN useradd --system --home /data --create-home hyprpilot
WORKDIR /data
COPY --from=builder /app/target/release/hyprpilot-telemetry-server /usr/local/bin/hyprpilot-telemetry-server
RUN chown -R hyprpilot:hyprpilot /data
USER hyprpilot

ENV HYPRPILOT_SERVER_BIND=0.0.0.0:8080
ENV HYPRPILOT_DB_PATH=/data/telemetry.db
EXPOSE 8080
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/v1/health || exit 1

CMD ["hyprpilot-telemetry-server"]
