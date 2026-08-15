# ADR: Btrfs layout for PeritiaOS root / workspaces

- **Status:** Accepted for M1 planning (revisitable before alpha)
- **Date:** 2026-08-15
- **Milestone:** M1 / B2
- **Deciders:** solo (`millareskenneth`)

## Context

PeritiaOS targets faster builds and safer rollback than a generic EXT4 desktop install. The product docs call for **Btrfs** (CoW, compression) plus **`tmpfs`** for hot build dirs. Before any image bake, we lock a *simple* layout so `peritia-pkg` fixture work and later real images agree on paths.

## Decision

### On-disk layout (installed system)

| Mount / path | FS | Purpose |
| --- | --- | --- |
| `/` | Btrfs subvolume `@` | Root OS |
| `/home` | Btrfs subvolume `@home` | User data (optional separate subvol early) |
| `/var/peritia` | Btrfs subvolume `@peritia` | Engine state, package cache, snapshots metadata |
| `/var/peritia/workspaces` | directory on `@peritia` | Project checkouts / build roots |
| Build caches (e.g. `target/`, tooling caches) | **tmpfs** bind or dir under `/tmp/peritia-cache` when configured | Hot compile I/O |

Compression: **zstd** on Btrfs volumes when mkfs/mount options allow.

### Host development (no image yet)

Day-to-day engine tests use a **fixture rootfs directory** on the host (plain directories), not a real Btrfs volume. Layout *inside* the fixture mirrors the installed tree (`etc/`, `usr/`, `var/peritia/…`) so installs stay portable.

### Image artifact (when it exists)

Default path (site smoke + docs):

```text
dist/os/peritia-m1.img
```

Override with `PERITIA_IMAGE_PATH`. Building that file is **out of scope for B2** — B2 only locks the contract.

## Consequences

- M1 package installs target paths under a rootfs prefix (`RootfsPath`), not ad-hoc home folders.
- Snapshot / “time machine” features later attach to `@` / `@peritia`, not EXT4 assumptions.
- If Btrfs proves painful on early targets, revisit this ADR before M6 — do not silently switch FS in code.

## Non-goals (this ADR)

- Exact mkfs/mount flags for every board
- Full subvolume snapshot automation
- Encrypting `/home`
