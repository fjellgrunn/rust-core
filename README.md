# Fjell core for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

Fjell reader, store and collection contracts with a verified copy operation.

A reader gets one complete Item by key. A store adds create-only insert,
conditional full replacement and conditional removal. A collection adds direct-child
pagination. A copy creates at the destination and reads both sides again. An identical
retry returns false. A divergence or missing source is a conflict. A failed verification
can leave a new destination record. There is no distributed transaction or source deletion.

## Try this checkout

```sh
cargo test --locked --all-features
```

Use `copy_verified(&mut source, &mut target, &key)?` with two authoritative adapters.
The [integration example](https://github.com/fjellgrunn/rust/blob/main/examples/journey.rs)
uses files, SQLite and an evictable cache.

## Component boundary

- Cargo crate `fjell-core` exposes `fjell_core`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types)
- The [component guide](https://getfjell.com/core.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-core)
