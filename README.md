# zklisp

A tiny Lisp dialect experimenting with expressing zero-knowledge circuits
directly as s-expressions. The reader/eval loop is a fork of the classic
[mal](https://github.com/kanaka/mal) (Make-a-Lisp) Rust implementation,
extended with a handful of extra primitives that emit rank-1 constraints
against a Groth16 backend.

## Status: educational project, currently paused

This is a **personal, educational side-project**. It is not intended to be
production-ready, secure, or maintained on any schedule. I've parked it while
I focus on other work and plan to come back to it eventually, when I have
more time to think carefully about the language and the runtime.

If you stumbled across this repo: enjoy poking at it, but please treat it as
an artefact of learning rather than a working system.

## What's here

- `src/` — the interpreter
  - `reader.rs`, `printer.rs`, `env.rs` — vanilla mal machinery
  - `types.rs` — `MalVal`, plus a `LispCircuit` that plugs into `bellman`
  - `core.rs` — built-in functions, including scalar arithmetic over BLS12-381
  - `bin/zklisp.rs` — the CLI driver
- `examples/` — a handful of `.lisp` files: field-arithmetic tests, a jubjub
  addition macro, a rough draft of a "mint" circuit, and so on.

## Quickstart

```sh
cargo build
cargo run --bin zklisp -- load examples/util.lisp
```

`util.lisp` is the smallest example and just defines a few helpers, so it's a
useful smoke-test that the interpreter is wired up. The other examples exercise
the ZK primitives and will take longer.

## Some ideas I want to come back to

- Cleaner separation between the Lisp core and the circuit-emission layer,
  so the language can host multiple backends.
- Better error messages — right now most failures surface as opaque strings.
- Turn the noisy `debug eval` trace into an opt-in flag.
- A proper test suite.
- Explore using this Lisp as the state-transition language for a small
  toy chain, where each contract is a program and the chain verifies a
  proof that the evaluation was correct.

## License

AGPL-3.0-or-later.
