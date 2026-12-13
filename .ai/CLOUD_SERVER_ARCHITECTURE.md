# HyprPilot Cloud Server Architecture (`hyprpilot-cloud`)

Architectural blueprint for a lightweight, zero-cost-tier backend service providing:
1. **Phase 1 (Primary): Anonymous Opt-In Analytics** to measure OS/arch distribution, version adoption, update health, feature usage, and error categories so UX issues are prioritized with real data.
2. **Phase 2: Optional User Accounts & End-to-End Encrypted Cross-Device Sync** across Linux, macOS, and Windows installations.

---

## 1. Implementation Status & Deployment Stack ($0/month)

- **Phase 1 Implemented (`v0.23.0`–`v0.27.0`)**: Custom standalone Rust **`axum` + bundled SQLite WAL** telemetry server under [`server/`](../server/README.md) (`hyprpilot-telemetry-server`) deployed at `https://hyprpilot-telemetry.fly.dev` with login-protected `/admin` analytics console + default-on opt-out client batching (`src/telemetry.rs`, `src/daemon.rs`, GUI Settings, TUI `:telemetry`).
- **Phase 2 Implemented (`v0.28.0`)**: User accounts + zero-knowledge end-to-end encrypted (`PBKDF2-HMAC-SHA256` 210k rounds + `AES-256-GCM` via `ring`) cross-device sync across Linux, Windows, and macOS (`src/sync.rs`, `/v1/auth/*`, `/v1/sync/*`, GUI Settings, TUI `:sync`).
- **Public Product Site (`v0.29.0`)**: The server root (`GET /`) serves a responsive product landing page with feature, setup, release, privacy, and contribution information; the analytics console remains at `/admin`.

| Component | Active Self-Host Stack (`server/`) | Free Cloud PaaS / Edge Options | Notes |
| --- | --- | --- | --- |
| **Compute / API** | **Rust `axum 0.8` + `tower-http`** (`server/`) | Fly.io / Render / Railway free container, or Cloudflare Workers | Single static/Docker binary with product site (`/`) and `/admin` dashboard |
| **Database** | **Embedded SQLite WAL** (`rusqlite`, `HYPRPILOT_DB_PATH`) | Persistent 1 GB volume or **Turso** / Cloudflare D1 | Zero cold-start ops, < 50 MB/year via `daily_rollups` |
| **Encrypted Sync Blobs (Phase 2)** | Local volume / S3 bucket | **Cloudflare R2** (10 GB/mo free, zero egress) | Deferred to Phase 2 |
| **Rate Limiting & Abuse Guard** | In-memory per-IP fixed-window limiter (`rate_limit.rs`) | Reverse proxy / Cloudflare WAF | IPs hashed in memory only; never persisted to disk |

---

## 2. Phase 1 (Primary): Privacy-First Opt-In Client Analytics

### Core Privacy Invariants (Hard Rules)
- **Strict Opt-In**: `telemetry_enabled: bool` defaults to `false` in `AppConfig`. Nothing is ever transmitted unless explicitly enabled during onboarding or in `Settings → General → Anonymous Usage Analytics`.
- **No PII or Sensitive Content**:
  - Never send prompts, model responses, file paths, hostnames, usernames, IP addresses, API keys, or custom provider URLs.
  - Identify each installation solely by a locally generated random UUIDv4 (`install_id` stored in `config.toml` / `state.json`), regenerated on reset.
  - Round timestamps server-side to UTC day (`YYYY-MM-DD`) after rate limiting so long-term IP correlation isn't retained.

### Event Schema (`POST /v1/telemetry/events`)

Clients batch small events inside `hyprpilotd` (max 25 events/batch, flushed every 2 minutes, after each completed reply, or cleanly on idle/shutdown using a 5s non-blocking HTTP request; never blocks UI threads).

```json
{
  "schema_version": 1,
  "install_id": "550e8400-e29b-41d4-a716-446655440000",
  "app_version": "0.21.0",
  "os": "windows",
  "os_detail": "Windows 11",
  "arch": "x86_64",
  "desktop": "Windows Desktop",
  "frontend": "gui",
  "events": [
    {
      "event": "session_start",
      "ts_unix": 1797024000,
      "props": {
        "provider_kind": "gemini",
        "quick_mode": true,
        "web_search": true,
        "agent_mode": false
      }
    },
    {
      "event": "tool_executed",
      "ts_unix": 1797024120,
      "props": { "tool": "get_weather", "status": "ok", "duration_ms": 420 }
    },
    {
      "event": "update_outcome",
      "ts_unix": 1797024300,
      "props": { "from": "0.14.0", "to": "0.21.0", "status": "installed" }
    },
    {
      "event": "api_error_category",
      "ts_unix": 1797024400,
      "props": { "provider_kind": "openai_compatible", "category": "http_429" }
    }
  ]
}
```

### Cloudflare D1 Schema (Phase 1)

```sql
CREATE TABLE installations (
    install_id TEXT PRIMARY KEY,
    first_seen_day TEXT NOT NULL,
    last_seen_day TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    app_version TEXT NOT NULL,
    frontend TEXT NOT NULL
);

CREATE TABLE daily_rollups (
    day TEXT NOT NULL,
    os TEXT NOT NULL,
    app_version TEXT NOT NULL,
    event TEXT NOT NULL,
    dim_key TEXT NOT NULL DEFAULT '',
    count INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (day, os, app_version, event, dim_key)
);

CREATE INDEX idx_rollups_day ON daily_rollups(day);
```

Pre-aggregating into `daily_rollups` keeps D1 writes and storage minimal (< 50 MB/year even at scale) and makes querying adoption KPIs instantaneous:
- Daily/Monthly Active Installs by OS (`linux`, `windows`, `macos`) and Frontend (`gui`, `tui`)
- Version fragmentation & auto-updater conversion rate (`update_outcome`)
- Feature adoption (`web_search`, `agent_mode`, `preview`, `attachments`, `web_portals`)
- Top actionable error categories (`http_401`, `http_404`, `http_429`, `ssh_auth`, `pdf_empty`, `updater_permission`)

---

## 3. Phase 2: Optional User Accounts & End-to-End Encrypted (E2EE) Cross-Device Sync

### Authentication Flow
- **Device Authorization Flow (OAuth 2.0 PKCE + GitHub/Google)**:
  1. Client (`hyprpilot` GUI or TUI) calls `POST /v1/auth/device/start` → receives `device_code`, `user_code`, and `verification_uri`.
  2. User opens `verification_uri` in browser and approves sign-in.
  3. Client polls `POST /v1/auth/device/token` → receives short-lived JWT access token (15m) + rotating refresh token (30d, stored in OS keyring when available or `0600` token file).

### Zero-Knowledge Client-Side Encryption
- User chooses a **Sync Passphrase** (distinct from login):
  - Master Sync Key derived locally via **Argon2id** (`m=64MiB, t=3, p=1`) + random 16-byte per-account salt (`GET /v1/account/salt`).
  - Every conversation record, message batch, and optionally non-secret settings/portals/provider templates are serialized as JSON and encrypted locally using **AES-256-GCM** (random 96-bit nonce per record + AAD binding `(user_id, record_id, version)`).
  - Server stores only ciphertext (`ciphertext_b64`, `nonce_b64`, `updated_at_ms`, `deleted_flag`), so a server compromise never exposes chat logs or user credentials.

### Sync Database Schema & Endpoints

```sql
CREATE TABLE users (
    user_id TEXT PRIMARY KEY,
    oauth_provider TEXT NOT NULL,
    oauth_subject TEXT NOT NULL,
    kdf_salt_b64 TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    UNIQUE (oauth_provider, oauth_subject)
);

CREATE TABLE sync_records (
    user_id TEXT NOT NULL,
    record_kind TEXT NOT NULL,   -- 'conversation' | 'settings'
    record_id TEXT NOT NULL,     -- UUIDv7 stable across devices
    lamport_ts INTEGER NOT NULL,
    ciphertext_b64 TEXT NOT NULL,
    nonce_b64 TEXT NOT NULL,
    deleted INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER NOT NULL,
    PRIMARY KEY (user_id, record_kind, record_id)
);

CREATE INDEX idx_sync_cursor ON sync_records(user_id, lamport_ts);
```

| Endpoint | Method | Purpose |
| --- | --- | --- |
| `/v1/health` | `GET` | Service status & minimum supported client version |
| `/v1/telemetry/events` | `POST` | Opt-in anonymous analytics ingestion (Phase 1) |
| `/v1/auth/device/start` | `POST` | Begin PKCE/device login for GUI & headless TUI |
| `/v1/auth/device/token` | `POST` | Exchange approved device code for JWT + refresh token |
| `/v1/sync/pull?since_ts=N` | `GET` | Pull encrypted delta records since `since_ts` |
| `/v1/sync/push` | `POST` | Push encrypted local changes with optimistic `lamport_ts` conflict check |

---

## 4. Client Integration Plan (`hyprpilotd` & Settings)
1. **Future Crate Module (`src/telemetry.rs` / `src/sync.rs`)**:
   - Guarded behind `AppConfig.telemetry_enabled` (default `false`) and optional `cloud_endpoint` override for self-hosters.
   - `hyprpilotd` holds a bounded in-memory ring buffer (`VecDeque<TelemetryEvent>`, max 100 events) drained on a 6-hour timer.
2. **Conflict Resolution**:
   - Conversations get stable UUIDv7 `sync_id` columns in SQLite `HistoryDb`; Last-Write-Wins at the message/conversation level using monotonic `(lamport_ts, device_id)` tuples, preserving conflicts cleanly as branches (`is_branch = 1`) instead of losing edits.
