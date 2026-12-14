# HyprPilot Cloud Server (`hyprpilot-telemetry-server`)

Self-hostable, standalone Rust (`axum` + bundled SQLite WAL) server for **HyprPilot's public product landing page and documentation portal**, privacy-first client analytics, and the built-in `/admin` dashboard.

- **Zero PII**: Strictly validates `schema_version == 1`, RFC 4122 UUIDv4 `install_id`, allowlisted event names, and low-cardinality categorical properties; strips paths, URLs, emails, and free-form strings; aggregates to UTC day (`YYYY-MM-DD`); never stores client IPs.
- **Standalone crate**: Isolated via its own `[workspace]` table so desktop client builds stay completely unaffected.

---

## Endpoints

| Method | Path | Auth | Purpose |
| --- | --- | --- | --- |
| `GET` | `/` | Public | Product landing page with features, setup, latest release, and contribution links |
| `GET` | `/docs/` | Public | Generated guides, diagrams, searchable symbols, and line-addressable Rust source |
| `GET` | `/v1/health` | Public | Service readiness & schema version |
| `POST` | `/v1/telemetry/events` | Rate-limited | Ingest batched client telemetry (`<= 25` events, `64 KiB` cap) |
| `GET` | `/v1/admin/summary?days=30` | `Authorization: Bearer $HYPRPILOT_ADMIN_TOKEN` | Aggregated JSON metrics for KPIs |
| `GET` | `/admin` | Token entered in browser (`sessionStorage`) | Single-page dark analytics dashboard |

---

## Environment Variables

| Variable | Default | Description |
| --- | --- | --- |
| `HYPRPILOT_SERVER_BIND` | `0.0.0.0:8080` | Listening socket address |
| `HYPRPILOT_DB_PATH` | `./data/telemetry.db` | SQLite WAL file path |
| `HYPRPILOT_DOCS_DIR` | `../docs/site` locally; `/usr/share/hyprpilot/docs` in Docker | Generated static documentation directory |
| `HYPRPILOT_ADMIN_USER` | `noor` | Username for `/admin` web login (`POST /v1/admin/login`) |
| `HYPRPILOT_ADMIN_PASS` | `pilot1234` | Password for `/admin` web login |
| `HYPRPILOT_ADMIN_TOKEN` | *(optional)* | Optional bearer token for API access to `/v1/admin/summary` |
| `HYPRPILOT_RATE_LIMIT_PER_MIN` | `60` | Per-IP ingest requests per minute |

---

## Local Run & Tests

```bash
cargo test --manifest-path server/Cargo.toml
# Generate docs/site/ first to serve /docs/ outside Docker
python3 docs/site_gen/gen_site.py
HYPRPILOT_ADMIN_TOKEN="dev-secret" cargo run --manifest-path server/Cargo.toml
```

Open `http://127.0.0.1:8080/` for the product page, `http://127.0.0.1:8080/docs/` for documentation, or `http://127.0.0.1:8080/admin` for the protected analytics dashboard. Point a desktop client to `http://127.0.0.1:8080` in **Settings -> General -> Privacy & Telemetry**.

---

## Free-Tier Deployment Recipes ($0/mo)

### Docker
```bash
docker build -f server/Dockerfile -t hyprpilot-telemetry .
docker run -d --name hyprpilot-telemetry -p 8080:8080 \
  -e HYPRPILOT_ADMIN_TOKEN="$(openssl rand -hex 24)" \
  -v hyprpilot_telemetry_data:/data \
  hyprpilot-telemetry
```

### Fly.io (Included `server/fly.toml`)
1. Deploy from the repository root (uses `server/fly.toml`, `server/Dockerfile`, and a `1 GB` persistent `/data` volume):
   ```bash
   flyctl apps create hyprpilot-telemetry --org personal
   flyctl secrets set HYPRPILOT_ADMIN_TOKEN="$(openssl rand -hex 24)" HYPRPILOT_ADMIN_USER=noor HYPRPILOT_ADMIN_PASS=pilot1234 --stage
   flyctl deploy --config server/fly.toml --dockerfile server/Dockerfile --ha=false --remote-only .
   ```
2. Check status & health at `https://<app>.fly.dev/v1/health` and sign in at `https://<app>.fly.dev/admin`.
3. **GitHub Auto-Deploy**: `.github/workflows/deploy-server.yml` tests the server and generated docs portal, then deploys to Fly.io when the server, source, or documentation inputs change on `main` (requires `FLY_API_TOKEN` repository secret).

### Render / Railway
1. Point service build context to the repository root (Dockerfile: `server/Dockerfile`; it generates the static docs site during the build).
2. Attach a persistent `1 GB` volume mounted at `/data`.
3. Set `HYPRPILOT_ADMIN_TOKEN` as a secret environment variable.
4. Expose internal port `8080` with HTTP health check `/v1/health`.

### Systemd (Linux VPS)
```ini
[Unit]
Description=HyprPilot Telemetry Server
After=network-online.target

[Service]
ExecStart=/usr/local/bin/hyprpilot-telemetry-server
Environment=HYPRPILOT_SERVER_BIND=127.0.0.1:8080
Environment=HYPRPILOT_DB_PATH=/var/lib/hyprpilot-telemetry/telemetry.db
Environment=HYPRPILOT_ADMIN_TOKEN=replace-with-strong-secret
Restart=always

[Install]
WantedBy=multi-user.target
```
