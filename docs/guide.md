# agents-lint guide

## Why this lint exists

`packaging-hygiene-lint` checks packaging fields. It does not open `docs/agents.md`. Many published family crates lack `docs/agents.md`. An agent that needs the call still needs those files on disk.

`agents-lint` reads a crate directory. It does not compile the crate, run tests, or call the library.

## Required files

- `README.md`
- `docs/guide.md`
- `docs/agents.md`

Each missing file is one finding.

## Required headings

`docs/agents.md` must contain these markdown headings. The heading text after the `#` marks must match exactly:

- `Call`
- `Success`
- `Failure`
- `Invariants`
- `Out of scope`

`## Call` counts. `# Call` counts. `## Call signature` does not count as `Call`. A plain paragraph `Call` is not a heading.

Each missing heading is one finding. The lint does not invent the missing section.

## The does-not-prove rule

`docs/agents.md` must contain a sentence or heading that names what a pass does not prove. The accepted markers are:

- `does-not-prove`
- `Does not prove`

Sitting crates use both. A heading `## does-not-prove` counts. A heading `## Does not prove` counts. A sentence that contains `Does not prove` counts even when that sentence lives under `Invariants`.

A missing marker is a finding.

A README Level 4 paragraph is not a substitute. The marker must appear in `docs/agents.md`.

## What a pass is

`Report { passed: true, findings: [] }` means the three files exist, the five headings are present, and `docs/agents.md` contains one of the two markers.

A pass is a docs-presence check. It does not prove that the documented call is the implemented call. It does not prove that published crates.io docs match the working tree. It does not prove that an agent will follow the contract.

## Call

```rust
agents_lint::check_dir(path) -> Report
```

Optional CLI: `agents-lint PATH`.
