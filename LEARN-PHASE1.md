# Learn path — Phase 1 (so the fog lifts)

You’re not stupid — the OS world dumps twenty jargon words before breakfast.  
This path matches **what we build first** (engines + fixture, then image), not the whole 6‑month buffet.

**Your level:** comfortable with basic Linux + coding; packaging / kernel words are the gap.

**Rule:** learn a term → touch it once in this monorepo (command, test, or ADR note). Don’t binge YouTube for a week with zero cargo.

Board reminder: [SOLO-CHECKLIST](./SOLO-CHECKLIST.md) → Phase 0 → B1 → B2 → B3 → B4.

---

## Mind map (Phase 1 only)

```text
Your laptop (host)
  └─ cargo test / cargo run     ← day-to-day (no flash)
       └─ fixture rootfs/ dir   ← fake "tiny installed system"
            └─ later: real .img → QEMU boot → USB flash (rare)

Words you'll meet:
  rootfs / image / boot
  package / dependency / SemVer
  YAML (.peritia.yaml)
  Btrfs / CoW / tmpfs
  cgroups / rootless / Podman   ← end of Phase 1, light touch
```

---

## Week-by-week (flexible — ~4–6 weeks if casual)

### Week 0 — Same language as the checklist (½–1 day)

| Term | Plain meaning | Do this |
| --- | --- | --- |
| **Host** | Your current Ubuntu/etc. machine | You’re already on it |
| **Workspace / crate** | Rust “mini library or binary” in a multi-folder project | `cargo test` in `peritia-backend` |
| **Stub** | Fake empty version of a feature | You already ran `peritia-tui` stub |
| **Milestone / M1** | A finish line with checkboxes | Skim site `MILESTONES.md` M1 only |
| **Fixture** | Tiny fake system folder for tests | Create `tmp/fixture-root/` someday for pkg tests |

**Done when:** you can say “I develop engines on the host; the image is rare.”

---

### Week 1 — Files & “what is a system” (for B1–B2)

| Term | Plain meaning |
| --- | --- |
| **Filesystem** | How files live on disk (folders, permissions) |
| **rootfs** | A directory tree that *looks like* `/` of an installed OS |
| **Image (`.img`)** | A whole disk-in-a-file you can boot in a VM |
| **Boot** | Machine/firmware → kernel → userspace (“I got a login/`#`”) |
| **QEMU** | Runs that image in a window/process (no USB) |
| **ADR** | Short written decision so you don’t re-argue layout later |

**Learn / watch (pick one short source each):**
1. “What is a Linux root filesystem?”  
2. “QEMU vs VirtualBox in one article” (concept only)

**Hands-on:**
```bash
mkdir -p /tmp/fake-root/{etc,usr/bin,var}
echo 'hello' > /tmp/fake-root/etc/hostname
# That folder is a baby rootfs. Package managers just drop files into trees like this.
```

**Done when:** rootfs ≠ “the website”; image ≠ “Docker meme” in your head.

---

### Week 2 — Packages & versions (for B3 `peritia-pkg`)

| Term | Plain meaning |
| --- | --- |
| **Package** | Chunk of software + metadata (name, version, files) |
| **Dependency** | “I need library X to run” |
| **SemVer** | Version numbers like `1.4.2` (major.minor.patch) + rules for breakage |
| **SAT solver** (later) | Fancy way to pick a set of versions that don’t conflict — ignore deep math for now |
| **Install into rootfs** | Copy/link files into that fake `/` tree |

**Learn:**
1. SemVer: what MAJOR vs MINOR vs PATCH means (one page is enough)  
2. How `apt install` *feels* (you don’t need to write apt)

**Hands-on idea for M1:**  
“Install” = write a file into `fixture-root/usr/bin/hello` and assert it exists in a `cargo test`.

**Done when:** you can explain pkg work without saying “just npm install the OS.”

---

### Week 3 — Declarative config (for B4 `.peritia.yaml`)

| Term | Plain meaning |
| --- | --- |
| **Declarative** | You write *desired state* (“node 20, postgres 15”), tool makes it so |
| **Imperative** | You run steps yourself (`apt install …`, `curl …`) |
| **YAML** | Indented config format (like strict spaces JSON-cousin) |
| **Schema** | What’s allowed in that file |
| **Idempotent** | Run twice → same result, doesn’t brick things |

**Learn:**
1. YAML 10-minute primer (maps, lists, indentation)  
2. “Infrastructure as code” one-pager — same idea, smaller scale

**Hands-on:** write a tiny YAML and parse one field in Rust (even stub).

**Done when:** `.peritia.yaml` means “recipe for the env,” not “random config spam.”

---

### Week 4 — Storage words you’ll put in the ADR (B2)

| Term | Plain meaning | Why Peritia cares |
| --- | --- | --- |
| **Btrfs** | Modern Linux filesystem | Snapshots, compression, friendly to builds |
| **CoW (copy-on-write)** | Don’t copy whole file until something changes | Faster snapshots / some container workflows |
| **zstd** | Compression algorithm | Save disk, still decent speed |
| **tmpfs** | Filesystem that lives in RAM | Hot build dirs (`target/`, caches) can be faster |
| **Snapshot** | Freeze filesystem state to roll back later | Roadmap “time machine” vibes — later |

**Learn:** one overview “Btrfs for beginners” + what tmpfs is (`man tmpfs` or a short blog).

**Hands-on:** ADR sketch in `docs/` — half a page: “we use Btrfs for X, tmpfs for Y.” Wrong is OK; revisit later.

**Done when:** those four words don’t bounce off your brain.

---

### Week 5 — Containers light (end of Phase 1 / lead-in M3)

Don’t deep-dive yet — just enough to not panic.

| Term | Plain meaning |
| --- | --- |
| **Container** | Isolated process + filesystem view (not a full second PC) |
| **Image (container)** | Recipe/template to start a container (different from OS `.img` — annoying reuse of the word) |
| **Rootless** | Run containers *without* being root/sudo all day |
| **Podman** | Docker-like engine; often friendlier to rootless |
| **cgroups v2** | Kernel feature that limits/tracks CPU/RAM for groups of processes |

**Learn:** “containers vs VMs” cartoon + “what is rootless Podman” skim.

**Done when:** you know OS disk image ≠ container image.

---

## Words to **ignore** until after M1

Don’t sink time here yet:

- eBPF deep dive, bpftrace programs  
- Full SAT solver theory  
- Kernel compiling from source  
- Desktop theming / Wayland compositors  
- Dev “time machine” / team sync  

Those show up in later milestones. Fog is normal if you jump early.

---

## Tiny glossary card (stick on the monitor)

| Hear this | Think this |
| --- | --- |
| Engine | Rust library that does the real work |
| TUI | App that draws a UI *in the terminal* |
| Host test | Run on your machine with cargo |
| Smoke | Short “does the path still work?” check |
| Rootfs fixture | Fake mini system folder for tests |
| `.peritia.yaml` | Desired tools/services for a project |
| Milestone | Ship checkpoint, not a vibe |

---

## How this ties to “what we build first”

| Build card | You should already “get” |
| --- | --- |
| B1 core | crate, error type, unit test |
| B2 ADR + image path | rootfs, image, boot, Btrfs/tmpfs names |
| B3 pkg fixture | package, install into tree, SemVer-ish versions |
| B4 declare | YAML, declarative |
| F1 CLI | binary that calls engines later |

---

## If you still feel lost mid-week

Ask (or search) with this template:

> “In Peritia, when we say ____, is that a host thing, a rootfs/fixture thing, or a bootable image thing?”

Sorting into those three buckets fixes most confusion.
