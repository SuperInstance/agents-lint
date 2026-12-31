# agents-lint agent contract

## Call

```rust
agents_lint::check_dir(path) -> Report
```

`path` is a crate directory. `Report` has `passed: bool` and `findings: Vec<Finding>`. Optional CLI: `agents-lint PATH`.

The lint reads files. It does not compile the crate, run tests, or call the library.

## Success

`Report { passed: true, findings: [] }` when `README.md`, `docs/guide.md`, and `docs/agents.md` exist, and `docs/agents.md` contains the headings `Call`, `Success`, `Failure`, `Invariants`, and `Out of scope`, plus a sentence or heading that names what a pass does not prove.

Accepted does-not-prove markers: `does-not-prove` and `Does not prove`.

Heading match is exact. `## Call` counts. `## Call signature` does not count as `Call`.

## Failure

`passed: false` and one finding per missing file or missing heading. A missing does-not-prove marker is a finding. An unreadable `docs/agents.md` is a finding.

The lint does not invent the missing section. A README Level 4 paragraph is not a substitute for the marker in `docs/agents.md`.

## Invariants

- The lint reads files. It does not compile the crate under check.
- Required heading text is exact after the `#` marks.
- `does-not-prove` and `Does not prove` are the accepted markers.
- A README Level 4 paragraph does not satisfy the does-not-prove rule.
- The lint does not invent a missing section.
- Findings stay one per missing file, missing heading, or missing marker.

## Out of scope

Compiling the crate, running its tests, calling its library, rewriting another crate's docs, crates.io publish checks, and judging whether an agent will follow the contract.

## does-not-prove

A pass is a docs-presence check.

A pass does not prove that the documented call is the implemented call.

A pass does not prove that published crates.io docs match the working tree.

A pass does not prove that an agent will follow the contract.
