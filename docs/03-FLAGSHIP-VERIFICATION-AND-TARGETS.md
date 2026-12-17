# Dataflow Language (DFL) — Verification, Effect Scopes, and Layered Targets v0.1

> **Scope:** Type system, static domain/codomain/image verification, `unsafe` contracts, hierarchical effect scopes, wire ownership, and layered native targets for **Dataflow Language (DFL)**.
> **Status:** Consolidated v0.1 based on author decisions.

---

## 1. Mathematical Numeric Types (Sets, Ranges, and Cardinalities)

- **`[Author-Defined]` Value sets decoupled from physical bit widths:**
  - Numeric types are defined by mathematical sets, ranges, and cardinalities (`x ∈ [0, 255]`, `y ∈ [-100, 100]`, `z ∈ [0, +∞)`, `ℕ`, `ℤ`, `ℚ`) rather than starting from fixed machine bit widths.
  - **Exact `ℤ` and `ℚ` by default:** Arbitrary-size integers and exact rationals (`ℚ = {a/b : a, b ∈ ℤ, b ≠ 0}`) are the default numeric semantics instead of IEEE 754 floating-point (floating-point remains available only as an explicit choice).
  - **Transparent hardware lowering:** Whenever static analysis proves a value fits within native registers, the compiler lowers it automatically to fixed-width native hardware instructions with zero runtime overflow checks.
  - **Custom arbitrary-precision arithmetic (no GMP):** Unbounded values use DFL's own arbitrary-precision library rather than GMP (LGPLv3).
  - **Target/ABI aliases:** Platform- and ABI-dependent aliases (e.g., Linux x86-64 LP64 or Windows x86-64 C types) are supported for low-level interoperability.

---

## 2. Static Verification of Domain, Codomain, and Image

- **`[Author-Defined]` Connection-level domain/image checking:**
  - Every function may have completely different input domains and output codomains/images (a function's output is of course not required to stay inside its own input domain).
  - Static verification checks **connections between two nodes**: when a data arrow connects an output port of **producer node `A`** into an input port of **consumer node `B`**, the values `A` can produce (**`Image(A)`**) must fit inside the values `B` accepts (**`Domain(B)`**), i.e., `Image(A) ⊆ Domain(B)`.
  - Applies uniformly across **all** domain constraints: division (`div : ℚ × (ℚ \ {0}) → ℚ`), array/slice bounds (`i ∈ [0, len - 1]`), square roots (`x ≥ 0`), logarithms (`x > 0`, `b ∈ (0, 1) ∪ (1, +∞)`), and user-defined domain predicates.
- **`[Author-Defined]` Safe ways to satisfy domain obligations:** Constants, expression image propagation (e.g., `x² + 1 → [1, +∞)`), flow narrowing via `match`/`if`, and constraining the enclosing function's input domain.
- **`[Author-Defined]` Undecidable / complex obligations — Phased Rollout (Target = Option B):**
  - **Target architecture (Option B):** Programmer-written **compile-time verified proof steps** (100% safe, zero runtime cost) alongside explicit **`unsafe`** blocks.
  - **v0.1 rollout:** Start with decidable automatic verification + safe `match`/`if`/input-domain narrowing + explicit **`unsafe`** escape hatches, adding compile-time proof steps in subsequent iterations.

---

## 3. Safe Explicit Range Conversions vs. `unsafe` Contracts

- **`[Author-Defined]` Safe explicit range conversions (no `unsafe`):** Truncating/wrapping (`mod 2ⁿ`), saturating (`clamp`), and checked conversions (`Option`/`Result` handled via `match`) are mathematically total and safe.
- **`[Author-Defined]` `unsafe` blocks and explicit contracts:**
  - Reserved strictly for unverified domain assumptions and raw low-level hardware, register, memory, or syscall/ABI operations, governed by explicit contracts over registers, memory, observable state, and out-of-range behavior.
  - **Debug Mode:** Contracts can be checked at runtime, halting at the exact failing node in visual debug mode.
  - **Release Mode:** Trusted at **zero runtime cost** (violation = undefined / hardware-dependent behavior).

---

## 4. Hierarchical Effect-Scope System and Physical `RAM` Precision

- **`[Author-Defined]` Physical realism & dependency hierarchy:**
  - No runtime execution is effect-free (even `1 + 1` exercises `CPU`). DFL infers **effect scopes** across a **dependency hierarchy** (`COMPILE TIME` vs. `RUNTIME`; touching a child scope implies its ancestor scopes), with optional per-function/per-module constraints.
- **`[Author-Defined]` Physical `RAM` precision (`RAM` vs. `Stack` / `Heap`):**
  - Only values kept purely in **`CPU` registers** (including locals optimized out of the stack) avoid `RAM`.
  - Once memory belongs to a process, **physical `RAM` itself does not distinguish between `Stack` and `Heap`** (both are ordinary accesses to owned `RAM`).
  - Requesting additional dynamic memory (`Heap`) from an operating system depends on **`KERNEL`** (which depends on `RUNTIME` and `CPU`).
- **`[Proposal Under Evaluation — Open / Extensible Taxonomy]`:**
  - The concrete catalog of scopes is **not frozen** (may later be organized around hardware primitives, kernel abstractions, or target/OS modules). The compiler core implements the extensible dependency-hierarchy mechanism rather than hardcoding a single OS-specific enum.
  - **Author's exploratory hierarchy sketch:**
    ```text
    COMPILE TIME

    RUNTIME
      ├── CPU
      │     └── KERNEL   (depends on RUNTIME, CPU)
      │           ├── FILE
      │           ├── NET
      │           ├── TERMINAL
      │           └── HEAP
      └── RAM            (physical memory owned by the process; does not distinguish stack vs. heap)
    ```

---

## 5. Algebraic Short-Circuiting, Parallelism, and Wire Ownership

- **`[Author-Defined]` Algebraic short-circuiting & cost-aware parallelism:** e.g., `log(number, base)` returning `0` when `number = 1` without evaluating an expensive pure `base` (justified statically by valid domain and effect scopes); automatic parallelism and partial-argument progress only when estimated work outweighs synchronization overhead.
- **`[Author-Defined]` Wire move semantics:** Data arrows **MOVE** ownership by default.
- **`[Deferred / Configurable]`** References/borrowing (`&T` / `&mut T`), explicit duplication nodes, and whether small register-sized values copy implicitly or via configuration.
- **`[Under Evaluation]`** Exact data-arrow representation for ordering stateful external operations (`TERMINAL`, `FILE`, etc.).

---

## 6. Layered Bottom-Up Executable and OS Architecture (`Zero-Cost`, Zero Lock-In)

- **`[Author-Defined]` Specific-to-general native layering:**
  1. **Target-Specific Base Modules:** Dedicated modules per executable container (`PE`, `ELF`, `WASM`, bare-metal) and per OS/kernel interface (maximum low-level control).
  2. **Unified Cross-Platform Generalization Modules (Built On Top):** Modules built over the specific base modules exposing common portable interfaces (such as `read_file`) while allowing OS/kernel-specific dispatch (e.g., via `match` resolved at compile time) at **zero runtime cost**.
  - Programmers freely choose portable generality or raw target specificity at any point with **zero lock-in**.
