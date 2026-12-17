# Data Environment & Dataflow Language (DFL) — Stage 0 Modular Rust Architecture v0.1

> **Scope:** Environment-First Rust workspace architecture for Stage 0, starting from the **Data Environment Core** and hosting **Starter Basic Formats** alongside **Dataflow Language (DFL)** targeting **Windows 11 `x86-64` `PE` (`.exe`)**.
> **Status:** Clean Stage 0 blueprint (`[Prototype #0 Implemented: crates/csp-core, crates/csp-formats-basic, crates/csp-web]` — Flagship Language & PE compiler crates await final sign-off).
> **Prototype #0 Note:** To validate multi-layer file inspection rapidly, Prototype #0 provides a zero-dependency Rust HTTP server + embedded Web IDE (`cargo run -p csp-web` at `http://127.0.0.1:7878`) implementing the `raw` (8-bit binary / decimal / 2-digit hex), `unicode` (UTF-8 active, UTF-16/UTF-32 planned), and `csv` (configurable column/row separators, literal escaping planned) modules over shared `ByteSpan` provenance.
> **Rigor Convention:** Distinguishes explicitly between **`[Author-Defined]`** and **`[Proposal Under Evaluation]`**.

---

## 1. Author-Defined Stage 0 Decisions

- **`[Author-Defined]` Pragmatic reuse first (functional before from-scratch):** Stage 0 aggressively reuses battle-tested permissive (**MIT / Apache-2.0**) Rust crates behind clean internal interfaces — never hand-writing solved boilerplate (such as BigInt, CSV parsers, x86-64 disassemblers, or PE parsers) prematurely — while keeping every external dependency replaceable for clean from-scratch rebuilds once the environment is mature and self-hosted.
- **`[Author-Defined]` Bootstrap language:** **Rust** for Stage 0 toward eventual *self-hosting* in **Dataflow Language (DFL)**.
- **`[Author-Defined]` Replaceable Rust codegen backend (`Cranelift`):** Uses `Cranelift` (Apache-2.0 with LLVM exception) behind an internal `CodegenBackend` interface so we do not hand-write throwaway instruction selection/register allocation in Stage 0, while keeping the path clean for a self-hosted backend later.
- **`[Author-Defined]` Visual IDE from Day 1:** Built with a native GPU visual editor from the first function (zero temporary text syntax).
- **`[Author-Defined]` Initial native executable target:** **Windows 11 `x86-64` `PE` (`.exe`)** first, structured cleanly so `ELF` and unified *zero-cost* cross-platform modules layer on top later.
- **`[Author-Defined]` Explicit inspectable pipelines:** Multi-source / multi-stage pipelines (`Source(s) → Format A → Transformer/Compiler → Format B → Output`) are first-class citizens inside the IDE.

---

## 2. `[Proposal Under Evaluation]` Modular Rust Workspace (9 Crates in 4 Layers)

### Layer 1 — Format-Agnostic Data Environment Core
1. **`csp-core`**
   - Defines `Source` (`SingleFile`, `MultiFile`, `InMemory`, extensible to `RemoteUrl`/`P2P`), `FormatModule`, `TransformPass`, `Artifact`, and `Pipeline` DAGs.
   - Shared typed-ID arena utilities, arbitrary UTF-8 display-label metadata + best-practice naming lints, and fast structured persistence backed by `serde` + binary encoding (e.g., `postcard` / `bincode`, MIT/Apache-2.0).
2. **`csp-projection`**
   - UI-independent projection and editing controller supporting heterogeneous views: 2D node/math canvases, structured tables, token/instruction sequences, hex/header views, and optional raw plain-text views.
   - Auto-layout, localization packs (e.g., `en` / `es`: `loop` ↔ `bucle`), and Vim-style modal keyboard command routing.
3. **`csp-inspect`**
   - Bidirectional cross-format traceability (`Element ↔ Stage N ↔ Byte Offset`) across any pipeline, plus the Visual Debug execution/trace model (step-by-step, slow-motion replay, live arrow inspection, halting on violated `unsafe` contracts in Debug Mode).

### Layer 2 — Starter Non-Graph Format Modules (Proving Multi-Layer Generality on Day 1)
4. **`csp-formats-basic`**
   - Implements `FormatModule` + `TransformPass` for **Raw Bytes (Hex)**, **UTF-8 Plain Text**, and **CSV** (using proven MIT/Unlicense parsing such as `csv`, simultaneously projectable over the same `.csv` artifact as raw bytes, UTF-8 plain text, or an Excel-style structured table, plus an inspectable filter/transform pass) — proving from Day 1 that CSP handles multi-layer interpretation and non-Blueprint formats natively.

### Layer 3 — Dataflow Language (DFL) + Replaceable Codegen + Native `PE` Target
5. **`csp-math`**
   - Exposes DFL's mathematical interface (`BigInt`, `BigRat`, exact interval/set operations), wrapping proven MIT/Apache-2.0 crates (`num-bigint` + `num-rational`) in Stage 0 (zero GMP/LGPL) so exact `ℤ`/`ℚ` works immediately and can be swapped cleanly for DFL's custom implementation during self-hosting.
6. **`csp-lang`**
   - Implements `FormatModule` for **Dataflow Language (DFL)**: Blueprint-style pure dataflow graph (`Function`/`match`/`loop`, `if`/`while`/`for` derivations, Rust-style `struct`/`enum`, first-class functions, module tree) + 2D math node grouping.
   - Static `Image(A) ⊆ Domain(B)` verification, safe explicit range conversions vs. `unsafe` contracts, extensible hierarchical effect-scope inference, default `MOVE` semantics, and lowering to **`DFL-IR`** (structured SSA/token format independent of Cranelift).
7. **`csp-codegen-cranelift`**
   - Implements `CodegenBackend` translating `DFL-IR → Cranelift IR → Windows x86-64 machine code` (`cranelift-codegen` / `cranelift-object` / `cranelift-jit`, Apache-2.0 w/ LLVM exception) + instant accurate `x86-64` disassembly via `iced-x86` (MIT), feeding full traceability back to `csp-inspect`.
8. **`csp-target-pe`**
   - Dedicated, inspectable **Windows 11 `x86-64` `PE` (`.exe`)** format & emitter + minimal `kernel32.dll` bindings, using `object` / `goblin` (MIT/Apache-2.0) for structured `PE` header/section/import inspection and producing runnable `.exe` binaries without hand-writing PE parser boilerplate.

### Layer 4 — Native Windows 11 Desktop IDE
9. **`csp-app`**
   - Native Windows 11 desktop IDE built with **`eframe` / `egui` over `wgpu`** (MIT/Apache-2.0) for windowing, DPI, UTF-8/IME input, pipeline graph view, and split multi-format inspector panels, hosting **our own decoupled custom 2D node & mathematical canvas** driven by `csp-projection` (keeping Layers 1–3 100% free of `egui` lock-in).

---

## 3. `[Proposal Under Evaluation]` Vertical MVP #1 (End-to-End Validation)

1. **Multi-Layer Non-Executable Format Pipeline (`csp-formats-basic`):** Load a `.csv` source, switch live between its **Raw Bytes (Hex)**, **UTF-8 Plain Text**, and **Structured Excel-style Table** projections over the same data, run an inspectable filter/transform pass, and trace rows across stages.
2. **Dataflow Language Visual Authoring (`csp-app` + `csp-projection` + `csp-lang`):** Create and edit a DFL function graph using Vim-style keyboard navigation + one-keystroke output chaining + mouse support, with live `en`/`es` localization (`loop` ↔ `bucle`), arbitrary UTF-8 variable labels, and toggling between compact 2D math and expanded nodes.
3. **Static Verification:** Watch `Image(A) ⊈ Domain(B)` catch unguarded division by zero on the wire, then pass via `match`/`if` (`b ≠ 0`) or `x² + 1`, with inferred hierarchical effect scopes visible.
4. **Live Visual Debug & Glass-Box Pipeline Inspection (`csp-inspect`):** Step through data moving across nodes in Visual Debug Mode, and inspect all 4 formats in the DFL pipeline (`Dataflow Language [nodes + 2D math] ↔ DFL-IR [structured SSA/tokens] ↔ x86-64 Assembly [instruction table/text] ↔ Windows 11 PE [headers + hex bytes]`).
5. **Native Execution:** Emit a real **Windows 11 `x86-64` `PE` (`.exe`)** and run it natively on Windows 11.
