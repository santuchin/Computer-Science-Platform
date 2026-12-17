# Dataflow Language (DFL) — Language Model Specification v0.1

> **Scope:** **Dataflow Language (DFL)** — the author's compiled visual dataflow programming language hosted on **Data Environment**.
> **Status:** Consolidated v0.1 based on author decisions.
> **Visual Reference:** [`docs/assets/initial-node-draft.jpg`](assets/initial-node-draft.jpg) *(initial exploratory sketch only; its semantic ambiguity is not specification)*.

---

## 1. Design Philosophy: Rust-Inspired by Technical Merit

- **`[Author-Defined]`** Dataflow Language (DFL) draws inspiration from Rust — **never out of dogma**, but because Rust's core engineering choices (zero-cost abstractions, ownership/memory safety, algebraic data types, exhaustive pattern matching, expression-oriented control flow, modularity, and functional expressiveness) fit together cleanly and match the goals of a compiled dataflow language.

---

## 2. Fundamental Model: Pure Dataflow

- **`[Author-Defined]` Nodes as functions:** Every node represents a function or transformation with typed inputs and outputs.
- **`[Author-Defined]` Data-only arrows:** Everything flowing along graph arrows is **data** (numbers, composite structures, collections, functions). There are no separate "execution-order wires" of the kind used in *Unreal Blueprints*.

---

## 3. The 3 Core Internal Structural Primitives

To avoid compiler and verifier technical debt, all control and computation structures reduce internally to **three primitives** connected by data arrows:

1. **`[Author-Defined]` Function Node:**
   - Receives data on its input ports, performs an operation or call, and emits resulting data on its output ports.
2. **`[Author-Defined]` `match` Block (Exhaustive Branching):**
   - Rust-style container block node: receives an input value, holds one internal branch subgraph per possible value or value subset, evaluates **only** the matching branch, and emits the resulting value on its output arrow.
   - **Derivation of `if`:** `if` is not a separate core primitive; it derives conceptually as syntactic sugar / macro over a boolean `match` (`{true, false}`).
3. **`[Author-Defined]` `loop` Block (Stateful Iteration):**
   - Container block node: receives initial state on its input arrows, iteratively evaluates its internal subgraph passing updated state to the next iteration until termination (`break`), and emits the final result on its output arrow.
   - **Derivation of `while` and `for`:** Both `while` and `for` derive from `loop` (combined with `match`).
   - **Expressive freedom:** Programmers may express repetition however they prefer — loops (`loop`, `while`, `for`), recursion, or functional/mathematical operators (`map`, `fold`, summations, products) — all lowering internally to the same verifiable primitives.

---

## 4. 2D Mathematical Notation as Visual Node Grouping

- **`[Author-Defined]` One unified internal graph:** Expressions rendered in 2D mathematical notation (`+`, `-`, `×`, `÷`, `^`, roots, fractions, comparisons `=`, `≠`, `≤`, `≥`) are **not a separate internal language**. They are a **compact visual projection/grouping of nodes**, while **internally remaining standard function nodes connected by data arrows**.
- Users can toggle between viewing an expression compactly as a 2D mathematical formula or expanded into individual nodes with intermediate types, domains, and live debug values — without altering the underlying program.
- *(LaTeX is strictly a rendering reference for 2D math projection, never the compiler's internal format.)*

---

## 5. Composite Data Types, First-Class Functions, and Module Tree

- **`[Author-Defined]` Rust-inspired algebraic data types:**
  - Product types (`struct`) with typed fields.
  - Tagged sum types (`enum`) whose variants may carry associated data and are exhaustively destructured via `match` blocks.
- **`[Author-Defined]` First-class functions:** Functions (including anonymous functions / *closures*) are data values that can travel along graph arrows into higher-order functions (`map`, `fold`, summations, integrals).
- **`[Author-Defined]` Hierarchical module tree:** Projects organize functions, `struct`s, and `enum`s in a navigable **tree of modules with public/private visibility** (analogous to Rust's `mod` and `pub`), with no dependence on plain-text source files.

---

## 6. Keyboard Fluidity and Live Visual Dataflow Debugging

- **`[Author-Defined]` Three pillars for Vim-style mouse-free editing:**
  1. **Default/optional auto-layout:** Creating and connecting nodes via keyboard automatically arranges clean node positions and arrow routing (manual adjustment remains available).
  2. **One-keystroke output chaining:** Positioned on a node's output port, a shortcut creates the next node already connected to that data arrow.
  3. **Direct on-the-fly 2D math entry:** Rapid keystrokes (`/`, `sqrt`, `<=`, `!=`, `^`) directly construct 2D notation — and its underlying internal nodes — without dropdown menus.
- **`[Author-Defined]` Live visual dataflow debugging:** Execute programs in visual debug mode and watch data values move across nodes, arrows, active `match` branches, and `loop` iterations (including expanding 2D formulas to inspect intermediate sub-nodes).
