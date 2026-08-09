# peritia-backend

OS **engines** for [PeritiaOS](https://github.com/millareskenneth/Peritia) — package manager, declarative `.peritia.yaml` core, shared libraries.

Companion UI/CLI repo: [`peritia-frontend`](https://github.com/millareskenneth/peritia-frontend)  
Public site / docs / feed: [`Peritia`](https://github.com/millareskenneth/Peritia)

## Stack

- **Rust** (systems / backend)
- Config surface: YAML (`.peritia.yaml`)

## Crates

| Crate | Role |
| --- | --- |
| `peritia-core` | Shared types, errors, paths |
| `peritia-pkg` | Package manager + SAT/SemVer (M1+) |
| `peritia-declare` | Declarative engine for `.peritia.yaml` |

## Milestones

Follow `MILESTONES.md` in the site repo. This repo owns **slow-track OS engine** work (`os`, `milestone:M#`).

## Status

Scaffold only — M1 foundation in progress.
