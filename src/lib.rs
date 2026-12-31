//! Lint a crate directory for the agent-contract docs.
//!
//! The lint reads files. It does not compile the crate, run tests, or call
//! the library under check.
//!
//! ```
//! use agents_lint::check_dir;
//!
//! let report = check_dir(env!("CARGO_MANIFEST_DIR"));
//! assert!(report.passed);
//! assert!(report.findings.is_empty());
//! ```

#![forbid(unsafe_code)]

use std::fs;
use std::path::Path;

const REQUIRED_FILES: &[&str] = &["README.md", "docs/guide.md", "docs/agents.md"];
const REQUIRED_HEADINGS: &[&str] = &["Call", "Success", "Failure", "Invariants", "Out of scope"];
const DOES_NOT_PROVE_MARKERS: &[&str] = &["does-not-prove", "Does not prove"];

/// Result of linting one crate directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// True only when every required file and heading is present and
    /// `docs/agents.md` names what a pass does not prove.
    pub passed: bool,
    /// One finding per missing file, unreadable file, missing heading, or
    /// missing does-not-prove marker. Empty on a pass.
    pub findings: Vec<Finding>,
}

/// One lint finding. The lint does not invent the missing section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// Relative path that was checked.
    pub path: String,
    /// What was missing or unreadable.
    pub kind: FindingKind,
    /// Short description of the finding.
    pub detail: String,
}

/// Kind of contract-doc finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindingKind {
    /// A required file is absent.
    MissingFile,
    /// A required file exists but could not be read.
    UnreadableFile,
    /// `docs/agents.md` lacks an exact required heading.
    MissingHeading,
    /// `docs/agents.md` lacks a does-not-prove marker.
    MissingDoesNotProve,
}

impl Finding {
    fn missing_file(path: &str) -> Self {
        Self {
            path: path.to_string(),
            kind: FindingKind::MissingFile,
            detail: format!("missing file: {path}"),
        }
    }

    fn unreadable_file(path: &str) -> Self {
        Self {
            path: path.to_string(),
            kind: FindingKind::UnreadableFile,
            detail: format!("unreadable file: {path}"),
        }
    }

    fn missing_heading(heading: &str) -> Self {
        Self {
            path: "docs/agents.md".to_string(),
            kind: FindingKind::MissingHeading,
            detail: format!("missing heading: {heading}"),
        }
    }

    fn missing_does_not_prove() -> Self {
        Self {
            path: "docs/agents.md".to_string(),
            kind: FindingKind::MissingDoesNotProve,
            detail: "missing does-not-prove marker: expected `does-not-prove` or `Does not prove`"
                .to_string(),
        }
    }
}

/// Lint `path` for the agent-contract docs.
///
/// Success is `Report { passed: true, findings: [] }` when `README.md`,
/// `docs/guide.md`, and `docs/agents.md` exist, `docs/agents.md` contains
/// the headings `Call`, `Success`, `Failure`, `Invariants`, and
/// `Out of scope`, and `docs/agents.md` contains `does-not-prove` or
/// `Does not prove`.
///
/// A README Level 4 paragraph is not a substitute for the marker in
/// `docs/agents.md`. Heading match is exact: `## Call` counts, and
/// `## Call signature` does not.
pub fn check_dir(path: impl AsRef<Path>) -> Report {
    let root = path.as_ref();
    let mut findings = Vec::new();

    for rel in REQUIRED_FILES {
        let full = root.join(rel);
        if !full.is_file() {
            findings.push(Finding::missing_file(rel));
        }
    }

    let agents_rel = "docs/agents.md";
    let agents_path = root.join(agents_rel);
    if agents_path.is_file() {
        match fs::read_to_string(&agents_path) {
            Ok(text) => {
                let headings = markdown_headings(&text);
                for heading in REQUIRED_HEADINGS {
                    if !headings.iter().any(|found| found == heading) {
                        findings.push(Finding::missing_heading(heading));
                    }
                }
                if !has_does_not_prove_marker(&text) {
                    findings.push(Finding::missing_does_not_prove());
                }
            }
            Err(_) => findings.push(Finding::unreadable_file(agents_rel)),
        }
    }

    Report {
        passed: findings.is_empty(),
        findings,
    }
}

fn has_does_not_prove_marker(text: &str) -> bool {
    DOES_NOT_PROVE_MARKERS
        .iter()
        .any(|marker| text.contains(marker))
}

fn markdown_headings(text: &str) -> Vec<String> {
    let mut headings = Vec::new();
    let mut fence: Option<char> = None;

    for line in text.lines() {
        if let Some(marker) = fence_marker(line) {
            match fence {
                Some(open) if open == marker => fence = None,
                None => fence = Some(marker),
                Some(_) => {}
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if let Some(heading) = atx_heading_text(line) {
            headings.push(heading);
        }
    }

    headings
}

fn fence_marker(line: &str) -> Option<char> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        Some('`')
    } else if trimmed.starts_with("~~~") {
        Some('~')
    } else {
        None
    }
}

fn atx_heading_text(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < 3 && bytes[i] == b' ' {
        i += 1;
    }
    let hashes_start = i;
    while i < bytes.len() && bytes[i] == b'#' {
        i += 1;
    }
    let hash_count = i - hashes_start;
    if hash_count == 0 || hash_count > 6 {
        return None;
    }
    if i < bytes.len() && bytes[i] != b' ' && bytes[i] != b'\t' {
        return None;
    }
    while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
        i += 1;
    }
    let mut text = line[i..].trim_end().to_string();
    if let Some(stripped) = strip_closing_hashes(&text) {
        text = stripped;
    }
    Some(text)
}

fn strip_closing_hashes(text: &str) -> Option<String> {
    let trimmed = text.trim_end();
    let without_hashes = trimmed.trim_end_matches('#');
    if without_hashes.len() == trimmed.len() {
        return None;
    }
    let without_hashes = without_hashes.trim_end();
    if without_hashes.is_empty() {
        return Some(String::new());
    }
    Some(without_hashes.to_string())
}

/// Paths this lint requires, relative to the crate directory.
pub fn required_files() -> &'static [&'static str] {
    REQUIRED_FILES
}

/// Exact headings required in `docs/agents.md`.
pub fn required_headings() -> &'static [&'static str] {
    REQUIRED_HEADINGS
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static FIXTURE_SEQ: AtomicU64 = AtomicU64::new(0);

    fn complete_agents() -> &'static str {
        "\
# sample agent contract

## Call

`sample::call()`

## Success

The call returned.

## Failure

The call refused.

## Invariants

The lint reads files.

## Out of scope

Compiling the crate.

## does-not-prove

A pass is a docs-presence check.
"
    }

    fn write_fixture(agents: Option<&str>, readme: &str, guide: bool) -> PathBuf {
        let n = FIXTURE_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("agents-lint-unit-{}-{}", std::process::id(), n));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("docs")).unwrap();
        fs::write(dir.join("README.md"), readme).unwrap();
        if guide {
            fs::write(dir.join("docs/guide.md"), "# guide\n").unwrap();
        }
        if let Some(agents) = agents {
            fs::write(dir.join("docs/agents.md"), agents).unwrap();
        }
        dir
    }

    #[test]
    fn complete_fixture_passes() {
        let dir = write_fixture(Some(complete_agents()), "# sample\n", true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(report.passed);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn missing_agents_md_is_one_file_finding() {
        let dir = write_fixture(None, "# sample\n", true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(!report.passed);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].kind, FindingKind::MissingFile);
        assert_eq!(report.findings[0].path, "docs/agents.md");
    }

    #[test]
    fn missing_call_heading_is_a_finding() {
        let agents = complete_agents().replace("## Call\n", "## Call signature\n");
        let dir = write_fixture(Some(&agents), "# sample\n", true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(!report.passed);
        assert!(report.findings.iter().any(|finding| {
            finding.kind == FindingKind::MissingHeading && finding.detail.contains("Call")
        }));
        assert!(!report
            .findings
            .iter()
            .any(|finding| finding.detail.contains("Call signature")));
    }

    #[test]
    fn missing_does_not_prove_is_a_finding() {
        let agents = complete_agents().replace(
            "## does-not-prove\n\nA pass is a docs-presence check.\n",
            "",
        );
        let dir = write_fixture(Some(&agents), "# sample\n", true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(!report.passed);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].kind, FindingKind::MissingDoesNotProve);
    }

    #[test]
    fn readme_level_4_is_not_a_substitute() {
        let agents = complete_agents().replace(
            "## does-not-prove\n\nA pass is a docs-presence check.\n",
            "",
        );
        let readme = "\
# sample

## Level 4 — what a pass does not prove

A pass does not prove that the documented call is the implemented call.
";
        let dir = write_fixture(Some(&agents), readme, true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(!report.passed);
        assert!(report
            .findings
            .iter()
            .any(|finding| finding.kind == FindingKind::MissingDoesNotProve));
    }

    #[test]
    fn does_not_prove_sentence_counts_without_that_heading() {
        let agents = complete_agents().replace(
            "## does-not-prove\n\nA pass is a docs-presence check.\n",
            "A pass is a docs-presence check. Does not prove that an agent will follow the contract.\n",
        );
        let dir = write_fixture(Some(&agents), "# sample\n", true);
        let report = check_dir(&dir);
        let _ = fs::remove_dir_all(&dir);
        assert!(report.passed);
        assert!(report.findings.is_empty());
    }

    #[test]
    fn exact_call_heading_counts() {
        assert_eq!(atx_heading_text("## Call").as_deref(), Some("Call"));
        assert_eq!(
            atx_heading_text("## Call signature").as_deref(),
            Some("Call signature")
        );
        assert_eq!(atx_heading_text("Call"), None);
    }

    #[test]
    fn crate_docs_pass_own_lint() {
        let report = check_dir(env!("CARGO_MANIFEST_DIR"));
        assert!(report.passed, "{:?}", report.findings);
        assert!(report.findings.is_empty());
    }
}
