# hero-rust 🦀

My daily log of learning Rust from zero to a working Rust engineer.

This repo follows my **Rust Mastery Guide**: 10 phases and 40 topics in learning order (based on the Programiz Rust syllabus), then 8 projects and interview prep. Each topic folder will hold the example I typed myself and my answers to its practice problems.

> Started: 7 December 2026 · Goal: one commit every day.

## How each topic gets done

1. Read the explanation and the steps.
2. Type the example myself. No pasting. Change one thing and predict the result.
3. Solve every practice problem in the topic folder (`cargo new` or a single `.rs` file).
4. Only then compare with the guide's solution and write down what I did differently.
5. Run `cargo clippy` and fix what it reports.
6. Tick the topic below when I can redo it from a blank file.

## Layout

```
hero-rust/
├── phase-01-foundations/          # one folder per topic: 01-getting-started, 02-hello-world, ...
├── phase-02-control-flow/
├── ...
├── phase-10-files-threads/
├── projects/                      # 8 projects, each its own Cargo project
└── interview-prep/                # notes and code for the interview questions
```

Inside a topic folder:

```
01-hello-world/
├── example.rs        # the guide's example, typed by me
├── q1.rs, q2.rs ...  # my practice answers
└── notes.md          # what tripped me up, compiler errors I met
```

Run a single file with `rustc q1.rs && ./q1`, or `cargo run` for folders that have a `Cargo.toml`.

## Progress: 0 / 40 topics

### Phase 1: Foundations (0/8)
- [ ] Getting started
- [ ] Hello world
- [ ] Comments
- [ ] Print output
- [ ] Variables and mutability
- [ ] Data types
- [ ] Type casting
- [ ] Operators

### Phase 2: Control flow (0/6)
- [ ] if...else
- [ ] loop
- [ ] while loop
- [ ] for loop
- [ ] break and continue
- [ ] Pattern matching

### Phase 3: Compound data (0/5)
- [ ] Array
- [ ] Tuple
- [ ] Slice
- [ ] Struct
- [ ] Enum

### Phase 4: Functions and closures (0/3)
- [ ] Functions
- [ ] Variable scope
- [ ] Closures

### Phase 5: Memory and ownership (0/3)
- [ ] Stack and heap
- [ ] Ownership
- [ ] References and borrowing

### Phase 6: Collections and iterators (0/5)
- [ ] Vector
- [ ] String
- [ ] HashMap
- [ ] HashSet
- [ ] Iterators

### Phase 7: Error handling (0/2)
- [ ] Error handling (`Result`, `?`, custom errors)
- [ ] unwrap and expect

### Phase 8: Modules, crates and Cargo (0/3)
- [ ] Modules
- [ ] Crates and packages
- [ ] Cargo

### Phase 9: Generics, traits and macros (0/3)
- [ ] Generics
- [ ] Traits
- [ ] Macros

### Phase 10: Files and threads (0/2)
- [ ] File handling
- [ ] Threads

## Projects (0/8)

Each project uses only what I have learned up to that point. Every one gets tests, a clean `cargo clippy` and its own README explaining the design.

| # | Project | Start after | Done when |
|---|---------|-------------|-----------|
| 1 | [Calculator and unit converter](projects/01-calculator) | Control flow | 20 test inputs, good and bad, give correct output and none panics |
| 2 | [Student grade book](projects/02-grade-book) | Memory and ownership | Everything borrows instead of cloning, clippy is clean |
| 3 | [Library management system](projects/03-library-system) | Error handling | Every error case has a test, no `unwrap()` outside tests |
| 4 | [minigrep](projects/04-minigrep) | Modules + Files | Matches `grep` output on real log files, tests pass |
| 5 | [Todo CLI with saved data](projects/05-todo-cli) | Modules + Cargo + Files | Tasks survive restarts, a corrupt JSON file gives a clear error |
| 6 | [Bank ledger](projects/06-bank-ledger) | Generics, traits, macros | A new account type needs no change to the ledger code |
| 7 | [Parallel log analyzer](projects/07-log-analyzer) | Files + Threads | Multi-threaded is faster and gives the same numbers |
| 8 | [Capstone: key-value server](projects/08-kv-server) | Everything | 100 parallel clients work without errors, data survives a restart |

## 12-week plan (1–2 hours a day)

| Week | Focus | Build |
|------|-------|-------|
| 1 | Foundations | |
| 2 | Control flow | Calculator |
| 3 | Compound data + Functions | |
| 4–5 | Memory and ownership | Grade book |
| 6 | Collections and iterators | |
| 7 | Error handling | Library system |
| 8 | Modules, crates, Cargo | minigrep, Todo CLI |
| 9 | Generics, traits, macros | Bank ledger |
| 10 | Files and threads | Log analyzer |
| 11–12 | Capstone | Key-value server |

## Setup

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustc --version && cargo --version
rustup component add clippy rustfmt
```

When a compiler error makes no sense: `rustc --explain E0382` (use the code from the error).
