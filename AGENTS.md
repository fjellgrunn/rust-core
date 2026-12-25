# Using fjell-core 0.1.0-alpha.1 with an agent

Several implementations need the same answer to the question of which Item was requested. Agree on identity before moving values.

**Read first.** Open [FJELL_AGENT.json](FJELL_AGENT.json) beside this file. Check `distribution` against the application before selecting `Reader`, `Collection`, `Store`, `copy_verified`. This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

Use a Reader bound for a lookup and a Store bound for writes. Match Result and Option separately. For copy_verified, test an identical retry and verify the source again after a conflict.

**Skip it when appropriate.** A single store with no conversion step already has a tested primary-key comparison.

**First test.** Substitute an otherwise identical record with a different parent. Stop before exposing it. A local-ID-only comparison would incorrectly accept it.

Choose the [API references](agent/api.md), [integration guide](agent/use.md), [verification steps](agent/verify.md) or [task instructions](agent/SKILL.md). Use the source instructions only in a matching checkout. This guidance grants no access or permission to change a service.

---

## Working in the source repository

The following project notes apply to the source checkout. Some commands and links refer to tests or tools omitted from installed packages. Check the cited revision before comparing results.

# Fjell core for Rust

Work in `src/lib.rs` and its tests. Keep changes within this component. Keep readers and writes separate. Preserve the source even when verification fails.

Read [the playbooks](docs/playbooks.md) and the public API in [README.md](README.md).
Use Rust 1.89+. Keep direct Fjell dependencies pinned to reviewed commits. Do not
introduce a dependency on the integration package or reach into a sibling working tree.
Exercise failure paths with synthetic data in a disposable environment. Keep credentials
and real customer data out of code, fixtures, logs and test output.

Add a failing regression for the smallest relevant input, implement the fix and run
the commands below. Report revisions, enabled features, backend versions, skipped
checks and residual risks. Publishing and deployments are separate tasks.

```sh
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```
