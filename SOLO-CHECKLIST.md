# Solo build order + testing checklist

Organized for **one person**. Use with GitHub Projects (Board): columns  
`Backlog` → `Ready` → `Doing` → `Test` → `Done`.

**Repos:** [peritia-backend](https://github.com/millareskenneth/peritia-backend) · [peritia-frontend](https://github.com/millareskenneth/peritia-frontend)  
**Site / milestones:** [Peritia MILESTONES.md](https://github.com/millareskenneth/Peritia/blob/main/MILESTONES.md)

**Rule:** one OS milestone at a time. Cap site polish at ~20% once OS work is active.

**Foggy on jargon?** [LEARN-PHASE1.md](./LEARN-PHASE1.md) — week-by-week terms for M1.

---

## Phase 0 — Workshop (do first, ~1–2 days)

Build nothing fancy — make the lane runnable.

- [ ] Clone both repos next to `Peritia`
- [ ] `cargo test` / `cargo build` green on backend workspace
- [ ] `cargo build` green on frontend workspace
- [ ] GitHub Project board exists; both repos linked
- [ ] Labels on both: `os`, `docs`, `block`, `milestone:M1`…`M6`
- [ ] This checklist mirrored as Project cards / issues

**Test:** `cargo test` (backend) + `cargo build --workspace` (both)

---

## Build first (M1 Foundation) — backend-heavy

Order is intentional. Do not skip ahead to wizard/TUI polish.

### B1 — Core types
- [x] Flesh `peritia-core` (paths, error type, result alias)
- [x] Unit tests for error display / helpers
  - Branch: `os/m1-b1-core`

### B2 — Image / rootfs path (documented)
- [x] Decide how M1 image is produced (script or notes under `docs/`)
- [x] ADR: Btrfs layout in site `docs/decisions/` or backend `docs/`
- [x] Default artifact path agreed: `dist/os/peritia-m1.img` (site smoke) or backend equivalent
  - Branch: `os/m1-b2-image-adr` (stacked on B1)

### B3 — Package stub that does one real thing
- [x] `peritia-pkg`: install or pin **one** package/file into a rootfs or chroot fixture
- [x] Integration test with a tiny fixture directory (no full VM required yet)
  - Branch: `os/m1-b3-pkg-fixture` (stacked on B2)

### B4 — Declare stub
- [x] `peritia-declare`: parse a minimal YAML subset (version + one key)
- [x] Unit tests for valid / invalid YAML
  - Branch: `os/m1-b4-declare-yaml` (stacked on B3)

### F1 — CLI thin shell only
- [x] `peritia` CLI: `version` / `help` call into backend libs when ready (path or crates.io path deps later)
- [x] No wizard UI yet beyond stub message
  - Frontend branch: `os/m1-f1-wire-engines` (path-deps into this engine tree)

**M1 exit:** visitor sentence ready + `scripts/os/smoke-m1.sh` documents boot path (SKIP until image exists; PASS when image boots)

---

## Then (M2+) — only after M1 exit

| Order | Build | Repo |
| --- | --- | --- |
| 1 | Wizard TUI: one role applies a real change | frontend |
| 2 | Rootless container hello-world + sample config | backend + frontend CLI |
| 3 | Toolchain pin (1–2 languages) | backend declare + CLI |
| 4 | One observability TUI signal | frontend `peritia-tui` |
| 5 | Alpha image tag + known issues | both + site `/updates` |

---

## Testing strategy (solo, no theater)

### Every commit (local + CI later)
| Layer | What | Command / habit |
| --- | --- | --- |
| Unit | Pure functions, YAML parse, error paths | `cargo test` |
| Build | Workspace still compiles | `cargo build --workspace` |
| Site (if touched) | Lint + build | `npm run lint && npm run build` |

### Every PR / end of day on a card
| Layer | What |
| --- | --- |
| Fixture / integration | Temp dir rootfs or sample `.peritia.yaml` — no network flakiness |
| Cliff smoke | One scripted path: “happy path for this card” under 2 minutes |

### Every milestone (≤15 min)
| Milestone | Smoke |
| --- | --- |
| M1 | Image boots to prompt **or** honest SKIP + fixture pkg test green |
| M2 | Boot → wizard apply → verify one file/package |
| M3 | Rootless hello-world + sample service |
| M4 | Apply toolchain pin → run tiny project |
| M5 | Tool shows live pressure under load |
| M6 | Full alpha smoke + tagged artifact |

### What you are **not** doing yet
- Full Selenium / desktop GUI suites
- Multi-node chaos
- Coverage % religion — prefer a few ruthless smokes

---

## GitHub Projects — how to use it alone

**Suggested fields**
- Status: Backlog / Ready / Doing / Test / Done
- Milestone: M1 … M6
- Repo: backend / frontend / site
- Type: build / test / docs / block

**WIP limits (solo discipline)**
- Doing: **1** OS build card
- Test: **1–2** cards max
- Ready: keep ≤5 — otherwise you’re lying to yourself

**Card template**
1. Goal (one line)
2. Done when (checkbox acceptance)
3. Test when (exact command)
4. Visitor sentence (for feed when it ships)

**Weekly ritual (30 min)**
1. Move slipped cards honestly
2. Close or kill anything not in current M#
3. Ensure next week’s Ready queue has a Test line filled in
