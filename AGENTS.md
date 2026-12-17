# Data Environment & Dataflow Language (DFL) — Project Rules and Context

This repository currently hosts the architectural design and Stage 0 development of two cleanly separated projects:
- **Environment:** **Data Environment**.
- **Flagship Language:** **Dataflow Language** (abbreviated **DFL**).

## Current Status and Workflow Discipline

- **Project Language (Mandatory):** Regardless of the language the author uses in conversation, **100% of repository files** — including documentation, specifications, `AGENTS.md`, `README.md`, and all future source code, identifiers, and comments — **MUST be written in International English**.
- **Active Phase:** Clean architectural specification **prior to full Flagship Language implementation** to prevent technical debt and design snowballs. **Prototype #0** (`crates/csp-core`, `crates/csp-formats-basic`, `crates/csp-web`) is implemented as a minimal multi-layer inspector (`file`, `numeral`, `bytes`, `ascii`, `unicode`, `csv`); do not implement Flagship Language compiler crates (`csp-math`, `csp-lang`, `csp-codegen-cranelift`, `csp-target-pe`) until the author signs off on `docs/04-STAGE0-RUST-ARCHITECTURE.md`.
- **Specification Status:**
  - **Consolidated (Platform-First Clean Rewrite):** `docs/00-VISION-AND-PRINCIPLES.md`, `docs/01-PLATFORM-ARCHITECTURE.md`, `docs/02-FLAGSHIP-LANGUAGE-MODEL.md`, `docs/03-FLAGSHIP-VERIFICATION-AND-TARGETS.md`.
  - **Awaiting Final Sign-Off:** `docs/04-STAGE0-RUST-ARCHITECTURE.md` (Stage 0 modular Rust workspace + Vertical MVP #1).
- **Rule Against False Closures:** **Never present AI-generated proposals as decisions closed by the author.** Always distinguish explicitly between **`[Author-Defined]`**, **`[Proposal Under Evaluation]`**, **`[Open / Undecided]`**, and **`[Exploratory / Future Research]`**.

## Mandatory Readings at Session Start

1. `docs/00-VISION-AND-PRINCIPLES.md` — Vision, decentralization, anti-marketing naming, and long-term mission.
2. `docs/01-PLATFORM-ARCHITECTURE.md` — Data Environment architecture (sources, formats, projections, pipelines, optional modules).
3. `docs/02-FLAGSHIP-LANGUAGE-MODEL.md` — Flagship visual dataflow language model.
4. `docs/03-FLAGSHIP-VERIFICATION-AND-TARGETS.md` — Flagship verification, effect scopes, ownership, and layered targets.
5. `docs/04-STAGE0-RUST-ARCHITECTURE.md` — Stage 0 modular Rust architecture and Vertical MVP #1.
6. `docs/assets/initial-node-draft.jpg` — Initial exploratory visual sketch (conceptual reference only; its semantic ambiguity is not specification).

## Core Author-Defined Summary

1. **Identity & Decentralization:** Literal descriptive naming (**Data Environment** for the environment; **Dataflow Language** / **DFL** for the Flagship Language; anti-marketing naming in the ecosystem); decentralized distribution with no central gatekeepers.
2. **Data Environment:** An inspectable, modular environment for viewing, analyzing, editing, compiling, and transforming data (not a universal replacement of text, but a multi-layer interpretation environment where the same artifact — e.g., a `.csv` — can be viewed as raw bytes, UTF-8 plain text, or an Excel-style structured table) supporting single-file, multi-file, and multi-source (including internet/P2P) workflows; installable format modules (`C`, `Rust`, `Python`, `TS → JS`, `Kotlin → Java`, `Assembly`, `HTML`, `CSS`, `CSV`, `Plain Text`, `cmd`, `.ps1`, `WASM`, `PE`, `ELF`, plus **DFL**) where each format picks its best internal structure and projection(s); directly installed compilers/transformers with explicit inspectable pipelines; Vim-first keyboard operation; localization; arbitrary UTF-8 labels + best-practice naming standard; real-time collaboration/versioning; and optional modules (heterogeneous multi-model/multi-provider + local AI assistance, reverse engineering, P2P).
3. **Dataflow Language (DFL):** Compiled pure dataflow language (`Function`/`match`/`loop`, 2D math visual grouping, Rust-style ADTs, first-class functions, module tree, live visual debugging) inspired by Rust by technical merit (not dogma); set/range numeric types with exact `ℤ`/`ℚ` default (custom multiprecision library, no GMP); static `Image(A) ⊆ Domain(B)` verification; safe range conversions vs. `unsafe` contracts; extensible hierarchical effect scopes (`CPU` vs. physical `RAM` — which does not distinguish `Stack` vs. `Heap` once owned — vs. `KERNEL`); `MOVE` wire semantics; and layered bottom-up `PE`/`ELF`/OS modules with *zero-cost* cross-platform generalizations on top.
4. **Pragmatic Bootstrap & Self-Reinforcing Strategic Flywheel:** Functional first, clean rebuild once mature — in Stage 0, aggressively reuse proven permissive (MIT / Apache-2.0) Rust libraries behind clean interfaces (`num-bigint`/`num-rational`, `cranelift`, `iced-x86`, `object`/`goblin`, `csv`, `serde`, `eframe`/`egui` over `wgpu`; never LGPL/GPL like GMP) to get a working environment rapidly, deferring clean from-scratch rewrites (custom math library, self-hosted native backend) until self-hosting. Flywheel: `Stage 0 Data Environment in Rust` (Day-1 GPU visual environment, Windows 11 `x86-64` `PE` initial target) → `Dataflow Language (DFL, self-hosted)` with zero permanent C/external-language dependence → `Multi-Model AI Assistant Plugin` (accelerating DFL development) → `Reverse Engineering Plugin` → making the clean reconstruction of software across every domain (kernels, operating systems, database managers, servers, games, browsers, protocols, etc.) a natural emergent step.
