# Data Environment & Dataflow Language (DFL)

**Data Environment** is an **inspectable, modular environment for viewing, analyzing, editing, compiling, and transforming data across formats** built on decentralization and technical seriousness. Rather than universally abolishing plain text, Data Environment allows the exact same underlying artifact to be viewed and transformed across **multiple simultaneous interpretation layers** (for example, inspecting a `.csv` as raw bytes, UTF-8 plain text, or an Excel-style structured table), alongside directly installed compilers and transformers. **Data Environment** and **Dataflow Language (DFL)** (the flagship programming language) are maintained as cleanly separated projects.

- **Environment-First Architecture:** Install format modules and compilers/analyzers directly inside Data Environment to work across heterogeneous sources (single-file, multi-file, internet/P2P) and diverse formats — `C`, `Rust`, `Python`, `TypeScript → JavaScript`, `Kotlin → Java`, `Assembly`, `HTML`, `CSS`, `CSV`, `Plain Text`, `cmd`, `.ps1`, `WASM`, `PE`, `ELF` — with configurable multi-layer views (visual, tree, table, hex, or UTF-8 plain text) and stage-by-stage inspection.
- **Dataflow Language (DFL):** Hosted as the flagship module on Data Environment — a compiled, Rust-inspired (by technical merit, not dogma) visual dataflow language (`Function`/`match`/`loop`) with 2D mathematical node grouping, mathematical set/range numeric types (`ℤ`/`ℚ`), compile-time `Image(A) ⊆ Domain(B)` verification, extensible hierarchical effect scopes, live visual debugging, and bottom-up `PE`/`ELF`/OS modules layered with *zero-cost* cross-platform generalizations.
- **Self-Reinforcing Flywheel:** `Stage 0 Data Environment (Rust) → Dataflow Language (DFL, self-hosted) → Multi-Model AI Assistant Plugin → Reverse Engineering Plugin → natural software reconstruction across every domain`.

> **Current status:** Architectural design phase + **Stage 0 Prototype #0** implemented (`cargo run -p csp-web` → `http://127.0.0.1:7878` multi-layer Web IDE with composable `numeral`, `bytes`, `ascii`, `unicode`, and `csv` inspector modules).

## Running Prototype #0 (Multi-Layer File Inspector Web IDE)

```powershell
cargo run -p csp-web
```

Then open `http://127.0.0.1:7878` in your browser (or pass a local file path: `cargo run -p csp-web -- path\to\file.csv`).

## Documentation

- [`docs/00-VISION-AND-PRINCIPLES.md`](docs/00-VISION-AND-PRINCIPLES.md) — Vision, anti-marketing naming, decentralization principles, and long-term mission.
- [`docs/01-PLATFORM-ARCHITECTURE.md`](docs/01-PLATFORM-ARCHITECTURE.md) — Data Environment architecture (sources, format modules, encoded-vs-visual projections, pipelines, collaboration, optional multi-model AI).
- [`docs/02-FLAGSHIP-LANGUAGE-MODEL.md`](docs/02-FLAGSHIP-LANGUAGE-MODEL.md) — Flagship visual dataflow programming language (`Function`/`match`/`loop`, 2D math grouping, ADTs, module tree, Vim-style keyboard fluidity, visual debugging).
- [`docs/03-FLAGSHIP-VERIFICATION-AND-TARGETS.md`](docs/03-FLAGSHIP-VERIFICATION-AND-TARGETS.md) — Mathematical types, `Image(A) ⊆ Domain(B)` verification, `unsafe` contracts, hierarchical effect scopes (`CPU`/`RAM`/`KERNEL`), wire `MOVE` semantics, and layered `PE`/`ELF`/OS targets.
- [`docs/04-STAGE0-RUST-ARCHITECTURE.md`](docs/04-STAGE0-RUST-ARCHITECTURE.md) — Stage 0 modular Rust workspace architecture (9 crates in 4 layers) and Vertical MVP #1 (**awaiting final sign-off to begin Rust implementation**).
- [`docs/assets/initial-node-draft.jpg`](docs/assets/initial-node-draft.jpg) — Initial exploratory visual sketch for the Flagship Language.
- [`AGENTS.md`](AGENTS.md) — Project rules, mandatory International English convention, and session context.
