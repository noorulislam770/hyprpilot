# Cloud Server, Security & Design Documents (v0.29.0)

This chapter is automatically generated from `docs/design/architecture_spec.json` via `scripts/gen_design_docs.py`. It connects the live codebase metrics with our downloadable Word (`.docx`) architecture suite and Cloud Telemetry server design.

## Downloadable Word Design Suite

Each `.docx` document bundles 2x high-DPI renders of the shared SVG diagrams in `docs/assets/`, full ADRs, protocol tables, and DDL schemas:

| Document | Scope | Download |
| --- | --- | --- |
| **Master Software Design Document (SDD)** | Complete end-to-end architecture across Desktop, Agent, Preview & Cloud | [HyprPilot_Design_Document.docx](../design/HyprPilot_Design_Document.docx) |
| **High-Level Design (HLD)** | Component layers, cross-platform matrix, cloud topology & ADRs | [HyprPilot_HLD.docx](../design/HyprPilot_HLD.docx) |
| **Low-Level Design (LLD)** | NDJSON wire schemas, SQLite WAL / Cloud DDL, watchdogs & agent tiers | [HyprPilot_LLD.docx](../design/HyprPilot_LLD.docx) |

## Live Repository Metrics (`v0.29.0`)

- **Desktop Crate (`src/`)**: 43 Rust source files (37,749 lines)
- **Cloud Server (`server/src/`)**: 8 Rust source files (3,797 lines)
- **Integration Suites (`tests/`)**: 1 test files (314 lines)

## System & Layered Component Architecture

![HyprPilot System Context](../assets/system-landscape.svg)

![HyprPilot HLD Component Map](../assets/hld-component-map.svg)

## Low-Level IPC, Streaming & Agent Gate

![Low-Level Daemon IPC & Agent Pipeline](../assets/lld-daemon-ipc-flow.svg)

## Cloud Telemetry Server (`server/`) & Zero-Knowledge Sync

HyprPilot Cloud is split cleanly into two phases:
- **Phase 1 (Implemented in `server/`)**: Single-binary Rust `axum 0.8` + bundled SQLite WAL analytics service (`POST /v1/telemetry/events`, `GET /v1/admin/summary`, `GET /admin`), strictly opt-in (`telemetry_enabled = false` by default), allowlist-validated (`schema_version = 1`), and free-tier deployable.
- **Phase 2 (Planned Blueprint)**: Optional OAuth 2.0 Device PKCE sign-in paired with client-side `Argon2id` + `AES-256-GCM` end-to-end encrypted cross-device conversation and settings synchronization.

![Cloud Telemetry & Phase 2 E2EE Sync](../assets/cloud-telemetry-sync.svg)

## Security Trust Boundaries

![Security Trust Boundaries](../assets/security-trust-boundaries.svg)

| ADR ID | Title | Status | Summary |
| --- | --- | --- | --- |
| `ADR-001` | Shared Multi-Chat Session Daemon (hyprpilotd) | **Accepted** | Centralize SQLite WAL persistence, configuration state, AI SSE streaming tasks, web tools, agent orchestration, and opt-in telemetry inside hyprpilotd over local IPC. |
| `ADR-002` | Compile-Time BUILD_ID Lockstep & Self-Healing Upgrade Protocol | **Accepted** | Embed HYPRPILOT_BUILD_ID via build.rs; compare in DaemonEvent::Hello. If replaceable (no other clients or binary replaced on disk), the client requests graceful QuitDaemon and respawns the updated daemon. |
| `ADR-003` | SQLite WAL Mode with Additive Schema Migrations | **Accepted** | Store conversations and messages in a single WAL-mode SQLite database using idempotent PRAGMA table_info additive ALTER TABLE migrations. |
| `ADR-004` | Three-Tier Agent Risk Engine with Interactive Approval Gate | **Accepted** | Classify every tool call and shell command via CommandRisk into Blocked, AutoAllow (read-only/new files), or NeedsApproval, gating mutating commands on explicit user approval with 30s timeouts and loop detection. |
| `ADR-005` | Minimal Custom Rust Axum Telemetry Server (Phase 1) | **Accepted** | Deploy a standalone workspace crate (`server/` -> hyprpilot-telemetry-server) on Rust axum 0.8 + embedded rusqlite WAL + in-memory token bucket rate limiter + built-in /admin HTML dashboard. |
| `ADR-006` | Zero-Knowledge End-to-End Encrypted Cloud Sync (Phase 2 Blueprint) | **Proposed** | Combine OAuth 2.0 PKCE Device Authorization Flow with client-side Argon2id key derivation and per-record AES-256-GCM encryption + Lamport conflict resolution. |
