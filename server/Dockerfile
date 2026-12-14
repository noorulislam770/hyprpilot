FROM python:3.13-slim-bookworm AS docs
WORKDIR /workspace
COPY Cargo.toml ./Cargo.toml
COPY README.md ./README.md
COPY CHANGELOG.md ./CHANGELOG.md
COPY docs/site_gen ./docs/site_gen
COPY docs/manual ./docs/manual
COPY docs/assets ./docs/assets
COPY docs/design ./docs/design
COPY docs/GETTING_STARTED.txt ./docs/GETTING_STARTED.txt
COPY src ./src
COPY tests ./tests
COPY server/src ./server/src
COPY build.rs ./build.rs
RUN python3 docs/site_gen/gen_site.py --output /out

FROM rust:1.92-slim-bookworm AS builder
WORKDIR /app
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/src ./src
COPY --from=docs /out ./static/docs
RUN cargo build --release --locked

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
RUN useradd --system --home /data --create-home hyprpilot
WORKDIR /data
COPY --from=builder /app/target/release/hyprpilot-telemetry-server /usr/local/bin/hyprpilot-telemetry-server
COPY --from=builder /app/static/docs /usr/share/hyprpilot/docs
COPY server/entrypoint.sh /usr/local/bin/entrypoint.sh
RUN chmod 755 /usr/local/bin/entrypoint.sh && chown -R hyprpilot:hyprpilot /data

ENV HYPRPILOT_SERVER_BIND=0.0.0.0:8080
ENV HYPRPILOT_DB_PATH=/data/telemetry.db
ENV HYPRPILOT_DOCS_DIR=/usr/share/hyprpilot/docs
EXPOSE 8080
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/v1/health || exit 1

CMD ["/usr/local/bin/entrypoint.sh"]
