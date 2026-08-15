# M1 image & rootfs path (B2 contract)

This document is the **agreement** for where images and fixture rootfs live.  
It does **not** build an image yet (that comes when smoke moves from SKIP → PASS).

## Artifact path

| What | Path |
| --- | --- |
| Default M1 disk image | `dist/os/peritia-m1.img` (repo-relative; usually under the **site** repo smoke or a future image builder checkout) |
| Env override | `PERITIA_IMAGE_PATH` |
| Host fixture rootfs (engines) | `tmp/fixture-root/` under **this** repo (gitignored working tree) |

Constant in code: `peritia_core::paths::DEFAULT_M1_IMAGE_REL`.

## How the image will be produced (planned)

1. Start from a pinned base rootfs or bootstrap (TBD in image-builder notes later).
2. Apply Btrfs layout from [ADR 20260815](./decisions/20260815-btrfs-layout.md).
3. Install engine binaries / stubs via `peritia-pkg` into the rootfs.
4. Pack to `dist/os/peritia-m1.img`.
5. Site script `scripts/os/smoke-m1.sh` boots with QEMU — or exits `SKIP` if the file is missing.

Until step 4 exists, **host fixture** is the only required path for B3+.

## Fixture rootfs (use this now)

```bash
mkdir -p tmp/fixture-root/{etc,usr/bin,var/peritia}
echo 'peritia-fixture' > tmp/fixture-root/etc/hostname
```

`peritia-pkg` (B3) will install files under this tree via `RootfsPath`.

## QEMU (later)

When `PERITIA_IMAGE_PATH` or `dist/os/peritia-m1.img` exists:

```bash
# from site repo
npm run smoke:os:m1
```

## Status

| Item | B2 |
| --- | --- |
| Path names locked | yes |
| Btrfs ADR written | yes |
| Image builder script | **not yet** |
| Bootable `.img` | **not yet** |
