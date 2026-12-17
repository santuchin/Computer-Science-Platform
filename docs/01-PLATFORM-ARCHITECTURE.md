# Data Environment — Environment Architecture

> **Scope:** The format-agnostic **Data Environment** itself (what hosts all formats, compilers, transformers, projections, and optional modules).
> **Related:** See [`02-FLAGSHIP-LANGUAGE-MODEL.md`](02-FLAGSHIP-LANGUAGE-MODEL.md) and [`03-FLAGSHIP-VERIFICATION-AND-TARGETS.md`](03-FLAGSHIP-VERIFICATION-AND-TARGETS.md) for **Dataflow Language (DFL)** hosted on Data Environment.

---

## 1. Core Definition: An Inspectable Data & Format Environment

- **`[Author-Defined]` Data and format environment (not a universal replacement of text):** **Data Environment** is a **modular environment for viewing, analyzing, editing, compiling, and transforming data across formats**. Rather than abolishing plain text everywhere, Data Environment frees users from being trapped in a single plain-text layer — allowing the exact same underlying artifact to be viewed, edited, and transformed across whatever interpretation layers fit best.
- **`[Author-Defined]` Not restricted to Blueprints or executables:**
  - Blueprint-style dataflow node graphs belong specifically to Data Environment's **flagship programming language (DFL)** — they are **not** forced upon every format in the environment (for example, representing `x86-64` Assembly as Blueprint boxes would be an obstacle rather than an aid).
  - Transformations do not have to compile to native executables; a pipeline may transpile TypeScript → JavaScript, Kotlin → Java, transform CSV/HTML/CSS, disassemble binaries, or emit `WASM`.

---

## 2. Four Foundational Platform Pillars

### 2.1. Heterogeneous Sources (`Single-File`, `Multi-File`, `Multi-Source`)
- **`[Author-Defined]`** Data Environment operates natively over diverse input sources:
  - Single local files.
  - Multi-file projects and directory trees.
  - Remote / internet / P2P sources (URLs, feeds, remote artifacts).
  - In-memory streams and intermediate outputs produced by preceding pipeline stages.

### 2.2. Installable Format Modules
- **`[Author-Defined]`** Format support is installed modularly inside the IDE. Examples include:
  - **Dataflow Language (DFL)** (visual dataflow node graph + 2D math).
  - **Other programming & scripting languages:** `C`, `Rust`, `Python`, `TypeScript → JavaScript`, `Kotlin → Java`, `Assembly`, `cmd`, PowerShell (`.ps1`), `WebAssembly (WASM)`.
  - **Markup, data, binary, and text formats:** `HTML`, `CSS`, `CSV`, `Plain Text`, `PE`, `ELF`.
- **`[Author-Defined]`** Each format module chooses the **internal structured representation** that fits it best: dataflow graph, syntax/DOM tree, token/instruction sequence, tabular grid, structured binary headers/bytes, or plain-text buffer.

### 2.3. Encoded Model vs. Configurable Projections
- **`[Author-Defined]` Strict separation between what an artifact *is* and what is *seen* (multi-layer interpretation):**
  - Artifacts are persisted in a structured, encoded representation decoupled from visual presentation.
  - **Simultaneous multi-layer projections over the same data:** A single artifact can be projected through multiple layers — for example, viewing the exact same `.csv` file as **raw bytes (hex)**, as **UTF-8 plain text**, or as a **structured Excel-style table**; or viewing other formats as 2D node graphs, 2D mathematical notation, instruction/token lists, DOM/style trees, or **optional raw plain text**.
  - **Configurable localization:** Built-in primitives, keywords, and UI labels can be localized per user (e.g., viewing `loop` as `bucle` in DFL) without altering a single byte of the encoded artifact.
  - **Arbitrary UTF-8 identifiers + best-practice standard:** Symbol and variable display names live as metadata attached to stable internal IDs rather than ASCII lexer tokens — allowing **any UTF-8 string** (spaces, leading digits, mathematical symbols, accents), paired with an official non-coercive **best-practice naming standard**.
  - **100% keyboard-operable by default (Vim-first):** Fully configurable modal keyboard navigation and editing across all projections, paired with full mouse support and a degraded terminal IDE (TUI) fallback for SSH environments.

### 2.4. Directly Installed Compilers & Inspectable Pipelines
- **`[Author-Defined]` Compilers and transformers live inside the environment:** Users install compilers, transpilers, analyzers, disassemblers, and format converters directly inside Data Environment rather than stitching together external CLI toolchains.
- **`[Author-Defined]` Explicit inspectable pipelines:** Users can view and compose multi-stage pipelines (`Source(s) → Format A → Transformer / Compiler / Analyzer → Format B → Output`), inspecting any intermediate stage bidirectionally and running live visual debugging.

---

## 3. Collaboration and Version Tracking

- **`[Author-Defined]` Real-time multiplayer collaboration & automatic versioning:** Multiple developers edit the same artifact simultaneously without 1980s `git pull / commit / push` workflows. The IDE tracks every edit automatically; creating a version means naming a state.
- **`[Proposals Under Evaluation]`:** Typed-ID arena storage, CRDT operation logs for live concurrent editing, immutable hash-addressed snapshots for named versions/caching, and *Typed Holes* (`?`) so graphs/trees remain structurally valid mid-edit.

---

## 4. Optional Modules Outside the Platform Core

- **`[Author-Defined]` Heterogeneous Multi-Model AI Assistant:**
  - Connects **multiple AI models simultaneously** across **different external user-configured providers and local offline models** (zero hosted AI services offered by Data Environment).
  - Supports arbitrary multi-agent role compositions — for example, pairing a high-reasoning cloud model as **orchestrator** with a **local AI model** as **executor** — operating directly over structured formats and validated immediately by compile-time/format analyzers.
- **`[Author-Defined]` Reverse Engineering (*Reverse Engineering Anything*):** Lifting external binaries (`PE`, `ELF`, firmware) back through inspectable intermediate stages inside the same IDE.
- **`[Author-Defined]` Decentralized P2P Distribution:** Sharing modules, packages, and collaborative workspaces directly between peers without central servers.

---

## 5. Open Design Questions & Proposals Under Evaluation

- **`[Proposal Under Evaluation]` Decentralized "Install Module" Flow:** A simple *"Install Module"* UI where users paste a direct **URL** (optionally pinned with a content hash for integrity) or a **cryptographic key / P2P address**, eliminating centralized stores.
- **`[Open / Undecided]` Plugin Execution & Sandboxing Model:** Whether third-party format/compiler plugins installed from URL/P2P run strictly natively for maximum speed, inside a portable sandbox (such as WebAssembly/WASI constrained by CSP effect scopes), or via a dual native + sandboxed model remains **open and undecided**.
- **`[Proposal Under Evaluation]` Dual-Speed Visual Debugging:** Combining live 60–120 FPS telemetry/sampling for full-speed native runs with stepped, slow-motion, and time-travel replay modes so nanosecond execution becomes human-observable.
