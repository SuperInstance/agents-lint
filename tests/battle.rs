use agents_lint::{check_dir, FindingKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static FIXTURE_SEQ: AtomicU64 = AtomicU64::new(0);

fn complete_agents() -> &'static str {
    "\
# battle agent contract

## Call

`battle::call()`

## Success

The call returned.

## Failure

The call refused.

## Invariants

The lint reads files. It does not compile the crate.

## Out of scope

Running tests of the crate under check.

## Does not prove

A pass is a docs-presence check. Does not prove that the documented call is the implemented call.
"
}

fn write_tree(readme: &str, guide: Option<&str>, agents: Option<&str>) -> PathBuf {
    let n = FIXTURE_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("agents-lint-battle-{}-{}", std::process::id(), n));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("README.md"), readme).unwrap();
    if guide.is_some() || agents.is_some() {
        fs::create_dir_all(dir.join("docs")).unwrap();
    }
    if let Some(guide) = guide {
        fs::write(dir.join("docs/guide.md"), guide).unwrap();
    }
    if let Some(agents) = agents {
        fs::write(dir.join("docs/agents.md"), agents).unwrap();
    }
    dir
}

fn cleanup(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn complete_fixture_pass() {
    let dir = write_tree("# battle\n", Some("# guide\n"), Some(complete_agents()));
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(report.passed);
    assert!(report.findings.is_empty());
}

#[test]
fn missing_agents_md() {
    let dir = write_tree("# battle\n", Some("# guide\n"), None);
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(!report.passed);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].kind, FindingKind::MissingFile);
    assert_eq!(report.findings[0].path, "docs/agents.md");
}

#[test]
fn missing_call_heading() {
    let agents = complete_agents().replace("## Call\n", "## Call signature\n");
    let dir = write_tree("# battle\n", Some("# guide\n"), Some(&agents));
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(!report.passed);
    assert!(report.findings.iter().any(|finding| {
        finding.kind == FindingKind::MissingHeading
            && finding.path == "docs/agents.md"
            && finding.detail == "missing heading: Call"
    }));
}

#[test]
fn missing_does_not_prove() {
    let agents = "\
# battle agent contract

## Call

`battle::call()`

## Success

The call returned.

## Failure

The call refused.

## Invariants

The lint reads files.

## Out of scope

Compiling the crate.
";
    let dir = write_tree("# battle\n", Some("# guide\n"), Some(agents));
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(!report.passed);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].kind, FindingKind::MissingDoesNotProve);
}

#[test]
fn readme_level_4_is_not_a_substitute() {
    let agents = "\
# battle agent contract

## Call

`battle::call()`

## Success

The call returned.

## Failure

The call refused.

## Invariants

The lint reads files.

## Out of scope

Compiling the crate.
";
    let readme = "\
# battle

## Level 4 — what a successful lint does not prove

A pass does not prove that published crates.io docs match the working tree.
Does not prove that an agent will follow the contract.
";
    let dir = write_tree(readme, Some("# guide\n"), Some(agents));
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(!report.passed);
    assert!(report
        .findings
        .iter()
        .any(|finding| finding.kind == FindingKind::MissingDoesNotProve));
}

#[test]
fn missing_guide_and_readme_are_separate_findings() {
    let dir = write_tree("# battle\n", None, Some(complete_agents()));
    fs::remove_file(dir.join("README.md")).unwrap();
    let report = check_dir(&dir);
    cleanup(&dir);
    assert!(!report.passed);
    let paths: Vec<_> = report
        .findings
        .iter()
        .filter(|finding| finding.kind == FindingKind::MissingFile)
        .map(|finding| finding.path.as_str())
        .collect();
    assert!(paths.contains(&"README.md"));
    assert!(paths.contains(&"docs/guide.md"));
}

#[test]
fn dpt_surface_fixture_passes() {
    let report = check_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/dpt-surface"
    ));
    assert!(report.passed, "dpt-surface findings: {:?}", report.findings);
    assert!(report.findings.is_empty());
}

#[test]
fn ais_lines_fixture_reports_what_the_tree_holds() {
    let agents = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ais-lines/docs/agents.md"
    ))
    .expect("ais-lines docs/agents.md is a read-only fixture");
    let report = check_dir(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ais-lines"
    ));
    let has_marker = agents.contains("does-not-prove") || agents.contains("Does not prove");
    if has_marker {
        assert!(report.passed, "ais-lines findings: {:?}", report.findings);
    } else {
        assert!(!report.passed);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::MissingDoesNotProve));
        for heading in ["Call", "Success", "Failure", "Invariants", "Out of scope"] {
            assert!(
                !report
                    .findings
                    .iter()
                    .any(|finding| finding.detail == format!("missing heading: {heading}")),
                "ais-lines already has heading {heading}"
            );
        }
    }
}

#[test]
fn own_crate_docs_pass() {
    let report = check_dir(env!("CARGO_MANIFEST_DIR"));
    assert!(report.passed, "{:?}", report.findings);
}
