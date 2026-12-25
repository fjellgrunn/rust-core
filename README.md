[![Fjell Core · Rust. Keys and shared operations.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-core.jpg)](https://getfjell.com/core.html?language=rust)

[Field guide](https://getfjell.com/core.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-core) · [Connections](https://getfjell.com/architecture.html?language=rust#part-core) · [Playbook](https://github.com/fjellgrunn/rust-core/blob/a602d1ae9855724473ce6608e3fe611f3bc51943/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell core for Rust

> Use the shared key operations when several layers name the same record. Keep the order of parents intact through a round trip.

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
