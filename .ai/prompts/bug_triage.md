# Bug Triage, Fix & Release Pipeline Prompt

Use this workflow whenever triaging user-reported GitHub Issues for HyprPilot.

## 1. Fetch Open Bug Reports
```bash
gh issue list --repo noorulislam770/hyprpilot --label bug --state open \
  --json number,title,body,labels,createdAt
```

## 2. Spawn Triage Subagent
Classify every open issue into one of three buckets:
1. **Invalid / Malformed / Duplicate / Spam**:
   - Close with `not_planned`, apply `rejected` (and `invalid` or `duplicate`), and post a concise explanation.
   - HyprPilot clients automatically poll GitHub's public issue endpoint and notify the reporter that their issue was marked **Rejected**.
   ```bash
   gh issue edit <N> --add-label rejected,invalid
   gh issue close <N> --reason "not planned" --comment "Closing as invalid/malformed: <reason>."
   ```
2. **Legit — Prioritize (`priority:p0` crash/data-loss, `priority:p1` broken core flow, `priority:p2` minor UX)**:
   - Label `triaged` + `in-progress` + priority label.
   - Use the attached `<!-- hyprpilot-auto-report v1 -->` diagnostics table (version, OS/arch, desktop, provider kind, daemon reachability, recent status) to reproduce.

## 3. Spawn Fixer Subagent(s)
- Fix each prioritized bug cleanly, adding a unit/integration regression test.
- Verify:
  - `cargo test --offline --locked`
  - `cargo test --offline --locked --no-default-features`
  - `./scripts/docs.sh check`
  - `./target/release/hyprpilot --self-test` (`GUI_SELF_TEST_OK`)

## 4. Release & Notify Reporters
- Mention `Fixes #<N>` in `CHANGELOG.md` and the release commit so `.github/workflows/bug-triage.yml` automatically labels each fixed issue `fixed`, closes it as `completed`, and comments the release tag.
- On the reporter's next HyprPilot launch (GUI or TUI), `src/bug_report.rs::poll_reported_bug_updates_blocking()` detects the `Fixed` status and shows an in-app notification banner/toast alongside the update prompt.
