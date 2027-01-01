# agents-lint

[Source](https://github.com/SuperInstance/agents-lint) · [API docs](https://docs.rs/agents-lint) · [crates.io](https://crates.io/crates/agents-lint)

`agents-lint` reads a crate directory and checks that the agent-contract docs are present. It looks for `README.md`, `docs/guide.md`, and `docs/agents.md`. In `docs/agents.md` it looks for the headings `Call`, `Success`, `Failure`, `Invariants`, and `Out of scope`, plus a sentence or heading that names what a pass does not prove.

The lint reads files. It does not compile the crate, run tests, or call the library.

This is an independent crate. It has no dependencies.

## Install

```sh
cargo add agents-lint
```

The library name is `agents_lint`. The crate is independent.

```rust
use agents_lint::check_dir;

let report = check_dir("/path/to/crate");
if report.passed {
    println!("docs present");
} else {
    for finding in &report.findings {
        println!("{}", finding.detail);
    }
}
```

Optional CLI: `agents-lint PATH`.

## Level 1 — pass

`check_dir(path)` returns `Report { passed: true, findings: [] }` when the three files exist, the five headings are present as exact markdown headings, and `docs/agents.md` contains `does-not-prove` or `Does not prove`.

`## Call` counts. `## Call signature` does not count as `Call`.

## Level 2 — fail

A missing file is one finding. A missing heading is one finding. A missing does-not-prove marker is one finding. The lint does not invent the missing section.

## Level 3 — heading and marker rules

Required headings are exact text after the `#` marks. The does-not-prove marker may be a heading or a sentence. Sitting crates use both `does-not-prove` and `Does not prove`.

A README Level 4 paragraph is not a substitute for that marker in `docs/agents.md`.

## Level 4 — what a successful lint does not prove

A pass shows that the named files exist and that `docs/agents.md` has the required headings and a does-not-prove marker. It does not show that the documented call is the implemented call, that published crates.io docs match the working tree, or that an agent will follow the contract. A pass is a docs-presence check.

## For agents

1. Call `check_dir` with the crate directory. Do not compile the crate from this lint.
2. On `passed: false`, read each finding. Do not invent the missing section.
3. Do not treat a README Level 4 paragraph as a substitute for the marker in `docs/agents.md`.
4. Read [docs/guide.md](docs/guide.md) for the heading rules and [docs/agents.md](docs/agents.md) for the call contract.

## Related crates

- [`frozen-guard`](https://crates.io/crates/frozen-guard): an example of a crate whose docs follow this contract
- [`closed-kb`](https://crates.io/crates/closed-kb): another example

## License

MIT OR Apache-2.0.
