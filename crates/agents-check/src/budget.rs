//! Size budgets for skills and entry pages (`agents-check --budget`).
//!
//! Reads a TOML budget file (default `budgets.toml` at the repository root).
//! Paths in the file are relative to the file's own folder, so another
//! repository can run the same check against its own budget file. Sizes are
//! UTF-8 file bytes; token figures are labelled estimates (bytes / 4).

use crate::frontmatter::front_matter;
use serde::Deserialize;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

/// A warn and/or fail limit in bytes. Either may be absent.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    pub warn: Option<u64>,
    pub fail: Option<u64>,
}

/// Budgets for every skill folder under `folder`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillBudgets {
    #[serde(default = "default_skills_folder")]
    pub folder: String,
    /// The `description` field, loaded at startup for every installed skill.
    #[serde(default)]
    pub description: Limit,
    /// The whole `SKILL.md`, loaded whenever the skill is used.
    #[serde(default)]
    pub skill_md: Limit,
    /// Each `references/*.md`, loaded on demand.
    #[serde(default)]
    pub reference: Limit,
}

fn default_skills_folder() -> String {
    "skills".into()
}

/// One entry page with its own limit.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub path: String,
    pub warn: Option<u64>,
    pub fail: Option<u64>,
}

/// The budget file.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budgets {
    pub skills: Option<SkillBudgets>,
    #[serde(default, rename = "entry")]
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

/// One measured item.
#[derive(Debug, Clone)]
pub struct Measured {
    pub label: String,
    pub bytes: u64,
    pub limit: Limit,
    pub status: Status,
}

/// The outcome of a budget run.
#[derive(Debug, Default)]
pub struct Report {
    pub entries: Vec<Measured>,
    pub skills: Vec<Measured>,
    pub errors: Vec<String>,
    pub skill_count: usize,
    pub description_total: u64,
    pub skill_md_total: u64,
    pub reference_total: u64,
}

impl Report {
    pub fn worst(&self) -> Status {
        if !self.errors.is_empty() {
            return Status::Fail;
        }
        self.entries
            .iter()
            .chain(self.skills.iter())
            .map(|m| m.status)
            .max()
            .unwrap_or(Status::Ok)
    }
}

pub fn parse_budgets(text: &str) -> Result<Budgets, String> {
    let budgets: Budgets = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut problems = Vec::new();
    let mut check = |what: &str, l: Limit| {
        if let (Some(w), Some(f)) = (l.warn, l.fail) {
            if w > f {
                problems.push(format!("{what}: warn {w} is above fail {f}"));
            }
        }
    };
    if let Some(s) = &budgets.skills {
        check("skills.description", s.description);
        check("skills.skill_md", s.skill_md);
        check("skills.reference", s.reference);
    }
    for e in &budgets.entries {
        check(
            &e.path,
            Limit {
                warn: e.warn,
                fail: e.fail,
            },
        );
    }
    if problems.is_empty() {
        Ok(budgets)
    } else {
        Err(problems.join("; "))
    }
}

fn classify(bytes: u64, limit: Limit) -> Status {
    if limit.fail.is_some_and(|f| bytes > f) {
        Status::Fail
    } else if limit.warn.is_some_and(|w| bytes > w) {
        Status::Warn
    } else {
        Status::Ok
    }
}

fn measured(label: String, bytes: u64, limit: Limit) -> Measured {
    let status = classify(bytes, limit);
    Measured {
        label,
        bytes,
        limit,
        status,
    }
}

fn file_bytes(path: &Path) -> Result<u64, String> {
    fs::metadata(path)
        .map(|m| m.len())
        .map_err(|e| e.to_string())
}

fn rel(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn sorted_dirs(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out: Vec<PathBuf> = fs::read_dir(path)
        .map_err(|e| e.to_string())?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    out.sort();
    Ok(out)
}

/// Measure everything the budget file names. `base` is the file's folder.
pub fn measure(budgets: &Budgets, base: &Path) -> Report {
    let mut report = Report::default();

    for e in &budgets.entries {
        let path = base.join(&e.path);
        match file_bytes(&path) {
            Ok(b) => report.entries.push(measured(
                e.path.clone(),
                b,
                Limit {
                    warn: e.warn,
                    fail: e.fail,
                },
            )),
            Err(err) => report.errors.push(format!("{}: {err}", e.path)),
        }
    }

    let Some(sk) = &budgets.skills else {
        return report;
    };
    let folder = base.join(&sk.folder);
    let dirs = match sorted_dirs(&folder) {
        Ok(d) => d,
        Err(err) => {
            report.errors.push(format!("{}: {err}", sk.folder));
            return report;
        }
    };
    for dir in dirs.into_iter().filter(|d| d.is_dir()) {
        let skill_md = dir.join("SKILL.md");
        if !skill_md.is_file() {
            continue;
        }
        report.skill_count += 1;
        let label = rel(&skill_md, base);
        match fs::read_to_string(&skill_md) {
            Ok(text) => {
                let bytes = text.len() as u64;
                report.skill_md_total += bytes;
                report
                    .skills
                    .push(measured(label.clone(), bytes, sk.skill_md));
                let mut ignored = Vec::new();
                let desc = front_matter(&text, &label, &mut ignored)
                    .and_then(|fm| fm.get("description").cloned())
                    .unwrap_or_default();
                let d = desc.len() as u64;
                report.description_total += d;
                report
                    .skills
                    .push(measured(format!("{label} description"), d, sk.description));
            }
            Err(err) => report.errors.push(format!("{label}: {err}")),
        }
        let refs = dir.join("references");
        if refs.is_dir() {
            match sorted_dirs(&refs) {
                Ok(files) => {
                    for f in files
                        .into_iter()
                        .filter(|f| f.is_file() && f.extension().is_some_and(|x| x == "md"))
                    {
                        let label = rel(&f, base);
                        match file_bytes(&f) {
                            Ok(b) => {
                                report.reference_total += b;
                                report.skills.push(measured(label, b, sk.reference));
                            }
                            Err(err) => report.errors.push(format!("{label}: {err}")),
                        }
                    }
                }
                Err(err) => report.errors.push(format!("{}: {err}", rel(&refs, base))),
            }
        }
    }
    report
}

fn kib(bytes: u64) -> String {
    format!("{:.1} KiB", bytes as f64 / 1024.0)
}

fn limit_text(l: Limit) -> String {
    match (l.warn, l.fail) {
        (Some(w), Some(f)) => format!("warn {w}, fail {f}"),
        (Some(w), None) => format!("warn {w}, no fail"),
        (None, Some(f)) => format!("fail {f}"),
        (None, None) => "no limit".into(),
    }
}

fn line(m: &Measured) -> String {
    let tag = match m.status {
        Status::Ok => "ok  ",
        Status::Warn => "WARN",
        Status::Fail => "FAIL",
    };
    format!(
        "{tag} {}: {} B ({}, ~{} tokens est.) [{}]",
        m.label,
        m.bytes,
        kib(m.bytes),
        m.bytes / 4,
        limit_text(m.limit)
    )
}

/// Render the report: every entry page, skill items only when over a limit,
/// then one summary line.
pub fn render(report: &Report) -> String {
    let mut out = String::new();
    for e in &report.errors {
        let _ = writeln!(out, "FAIL {e}");
    }
    for m in &report.entries {
        let _ = writeln!(out, "{}", line(m));
    }
    for m in report.skills.iter().filter(|m| m.status != Status::Ok) {
        let _ = writeln!(out, "{}", line(m));
    }
    let warns = report
        .entries
        .iter()
        .chain(report.skills.iter())
        .filter(|m| m.status == Status::Warn)
        .count();
    let fails = report
        .entries
        .iter()
        .chain(report.skills.iter())
        .filter(|m| m.status == Status::Fail)
        .count()
        + report.errors.len();
    let verdict = if fails > 0 { "FAIL" } else { "ok:" };
    let _ = writeln!(
        out,
        "{verdict} budget, {} entry pages, {} skills (descriptions {} B, SKILL.md {} B, references {} B), {warns} warnings, {fails} failures",
        report.entries.len(),
        report.skill_count,
        report.description_total,
        report.skill_md_total,
        report.reference_total,
    );
    out
}

/// Run the budget check. Prints the report; returns the exit code
/// (0 ok or warnings only, 1 any failure, 2 unreadable budget file).
pub fn run_budget(budget_file: &Path) -> i32 {
    let text = match fs::read_to_string(budget_file) {
        Ok(t) => t,
        Err(err) => {
            println!("FAIL {}: {err}", budget_file.display());
            return 2;
        }
    };
    let budgets = match parse_budgets(&text) {
        Ok(b) => b,
        Err(err) => {
            println!("FAIL {}: {err}", budget_file.display());
            return 2;
        }
    };
    let base = budget_file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let report = measure(&budgets, base);
    print!("{}", render(&report));
    match report.worst() {
        Status::Fail => 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir()
                .join(format!("agents-check-budget-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
        fn write(&self, rel: &str, bytes: usize) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "x".repeat(bytes)).unwrap();
        }
        fn write_text(&self, rel: &str, text: &str) {
            let p = self.0.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, text).unwrap();
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const CONFIG: &str = r#"
[skills]
folder = "skills"
description = { warn = 20 }
skill_md = { warn = 100, fail = 200 }
reference = { warn = 50, fail = 80 }

[[entry]]
path = "STATE.md"
warn = 10
fail = 20

[[entry]]
path = "program.md"
warn = 10
"#;

    fn skill(dir: &TempDir, name: &str, desc: &str, pad: usize) {
        let body = format!(
            "---\nname: {name}\ndescription: >\n  {desc}\n---\n{}",
            "y".repeat(pad)
        );
        dir.write_text(&format!("skills/{name}/SKILL.md"), &body);
    }

    #[test]
    fn classify_bounds_are_strictly_greater() {
        let l = Limit {
            warn: Some(10),
            fail: Some(20),
        };
        assert_eq!(classify(10, l), Status::Ok);
        assert_eq!(classify(11, l), Status::Warn);
        assert_eq!(classify(20, l), Status::Warn);
        assert_eq!(classify(21, l), Status::Fail);
        assert_eq!(classify(u64::MAX, Limit::default()), Status::Ok);
    }

    #[test]
    fn rejects_unknown_fields_and_inverted_limits() {
        assert!(parse_budgets("[[entry]]\npath = \"a\"\nmax = 3\n").is_err());
        let err = parse_budgets("[[entry]]\npath = \"a\"\nwarn = 9\nfail = 3\n").unwrap_err();
        assert!(err.contains("warn 9 is above fail 3"), "{err}");
    }

    #[test]
    fn all_within_budget_passes() {
        let d = TempDir::new("pass");
        d.write("STATE.md", 10);
        d.write("program.md", 5);
        skill(&d, "alpha", "short", 10);
        d.write("skills/alpha/references/mode.md", 50);
        let b = parse_budgets(CONFIG).unwrap();
        let r = measure(&b, &d.0);
        assert_eq!(r.worst(), Status::Ok);
        assert_eq!(r.skill_count, 1);
        assert_eq!(r.reference_total, 50);
        assert_eq!(r.description_total, 5);
        assert!(render(&r).ends_with("0 warnings, 0 failures\n"));
    }

    #[test]
    fn warn_only_entry_never_fails() {
        let d = TempDir::new("warn-only");
        d.write_text("skills/.keep", "");
        d.write("STATE.md", 1);
        d.write("program.md", 100_000);
        let b = parse_budgets(CONFIG).unwrap();
        let r = measure(&b, &d.0);
        assert_eq!(r.worst(), Status::Warn);
        let out = render(&r);
        assert!(out.contains("WARN program.md: 100000 B"), "{out}");
        assert!(out.contains("[warn 10, no fail]"), "{out}");
        assert!(out.starts_with("ok   STATE.md"), "{out}");
    }

    #[test]
    fn over_fail_limits_fail() {
        let d = TempDir::new("fail");
        d.write("STATE.md", 21);
        d.write("program.md", 1);
        skill(&d, "alpha", "a description longer than twenty bytes", 300);
        d.write("skills/alpha/references/big.md", 81);
        d.write("skills/alpha/references/notes.txt", 10_000);
        let b = parse_budgets(CONFIG).unwrap();
        let r = measure(&b, &d.0);
        assert_eq!(r.worst(), Status::Fail);
        let out = render(&r);
        assert!(out.contains("FAIL STATE.md: 21 B"), "{out}");
        assert!(out.contains("FAIL skills/alpha/SKILL.md:"), "{out}");
        assert!(
            out.contains("WARN skills/alpha/SKILL.md description:"),
            "{out}"
        );
        assert!(
            out.contains("FAIL skills/alpha/references/big.md: 81 B"),
            "{out}"
        );
        assert!(
            !out.contains("notes.txt"),
            "non-Markdown files are not references: {out}"
        );
        assert!(out.contains("3 failures"), "{out}");
    }

    #[test]
    fn missing_entry_page_is_a_failure() {
        let d = TempDir::new("missing");
        d.write_text("skills/.keep", "");
        d.write("program.md", 1);
        let b = parse_budgets(CONFIG).unwrap();
        let r = measure(&b, &d.0);
        assert_eq!(r.worst(), Status::Fail);
        assert!(render(&r).starts_with("FAIL STATE.md:"));
    }

    #[test]
    fn missing_skills_folder_is_a_failure() {
        let d = TempDir::new("no-skills");
        d.write("STATE.md", 1);
        d.write("program.md", 1);
        let r = measure(&parse_budgets(CONFIG).unwrap(), &d.0);
        assert_eq!(r.worst(), Status::Fail);
        assert!(render(&r).starts_with("FAIL skills:"));
    }

    #[test]
    fn run_budget_exit_codes() {
        let d = TempDir::new("run");
        d.write("STATE.md", 1);
        d.write("program.md", 1);
        d.write_text("skills/.keep", "");
        d.write_text("budgets.toml", CONFIG);
        assert_eq!(run_budget(&d.0.join("budgets.toml")), 0);
        d.write("STATE.md", 30);
        assert_eq!(run_budget(&d.0.join("budgets.toml")), 1);
        assert_eq!(run_budget(&d.0.join("absent.toml")), 2);
        d.write_text("bad.toml", "[[entry]]\nwarn = 1\n");
        assert_eq!(run_budget(&d.0.join("bad.toml")), 2);
    }
}
