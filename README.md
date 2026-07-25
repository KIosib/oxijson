# oxijson

A JSON parser and query language for the command line, written in Rust.

*(The `s` is silent.)*

---

> ### ⚠️ Status: early development — not usable yet
>
> This project is a few days old. There is no working binary, no query
> engine, and no released version. What exists today is the beginning of
> the lexer. Everything below describes **intent**, not shipped
> behaviour, and any part of it may change.
>
> Nothing here is ready to be depended on.

---

## What it's meant to be

Two pieces that fit together:

1. **A JSON parser.** Correct first, fast second — aiming to be strict
   about the format rather than permissive, with error messages that
   point at the exact byte that went wrong.

2. **A query language over the parsed document.** Functional in flavour:
   small composable operations rather than a path syntax bolted onto a
   pretty-printer. This is the part the project actually exists for.

The intended use is loading a JSON document — from a file or entered
directly — and then asking questions of it from the command line.

## Design notes

These are the decisions made so far, recorded mostly so future-me
remembers why things are the way they are.

**Three stages, kept separate.** A lexer turns bytes into tokens and
catches malformed tokens (unterminated strings, bad escapes, numbers
like `01`). A parser turns tokens into a tree and catches structural
errors (mismatched brackets, missing colons). The query engine works on
the tree and never sees a byte. Each stage gets a complete guarantee
from the one below it.

**Tokens carry spans, not text.** A token is a kind plus a coordinate —
a start offset and a length into the original input buffer. No copying,
no allocation, and error locations come for free. The text is resolved
from the buffer only when something actually needs the value.

**Byte scanning, not character decoding.** Every structural character in
JSON is ASCII, and UTF-8 guarantees an ASCII byte can never appear
inside a multi-byte character — so scanning raw bytes is both faster and
safe on arbitrary Unicode content.

**Nesting lives on an explicit stack**, not on the call stack, so
pathologically deep input produces a depth-limit error instead of a
crash.

**A lazy tree.** The plan is to avoid materializing values nobody asks
for — skipping a subtree should cost a scan, not an allocation. Not
built yet.

## Query syntax

Not settled. The direction is prefix-applied composable operations over
the parsed document, something in the spirit of:

```
(tail 5 (filter (has-key "trip_details")))
```

That is a sketch to convey flavour, **not** a specification. The surface
syntax will likely change several times before anything is implemented;
the evaluator matters more than the notation and is being designed
first.

## Performance

The goal is for this to be fast. It has not been benchmarked, is not
currently optimized, and has no numbers to show — treating any
performance claim as real would be premature. Correctness comes first;
speed is the ongoing exercise after that.

## Building

Requires a recent stable Rust toolchain.

```sh
git clone <repo-url>
cd oxijson
cargo build --release
```

There is nothing meaningful to run yet.

## Roadmap

- [ ] Lexer — tokens, spans, error kinds
- [ ] Parser — tree construction, structural validation
- [ ] Conformance testing against a JSON test suite
- [ ] Fuzzing the parser for panics
- [ ] Query language — AST and evaluator
- [ ] Query language — surface syntax
- [ ] Benchmarking against existing tools
- [ ] Lazy materialization
- [ ] Persistent on-disk storage (much later)

## Why this exists

It's a learning project. The point is to understand parsers, language
design, and Rust properly by building something non-trivial rather than
reading about it. Contributions aren't being sought at this stage, but
the code is public for anyone curious.

## License

Not yet chosen.
