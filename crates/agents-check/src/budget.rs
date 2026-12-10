//! Size budgets for skills and entry pages (`agents-check --budget`).
//!
//! Reads a TOML budget file (default `budgets.toml` at the repository root).
//! Sizes are UTF-8 file bytes, read in full; token figures are labelled
//! estimates (bytes / 4). The budget check measures size only; it does not
//! replace the module check (`scripts/check.sh` or `agents-check`).
//!
//! # Trust and path policy
//!
//! The budget file is trusted repository content, but its paths are confined:
//! every path must be relative, non-empty and free of `..`, and must resolve
//! (after following symlinks) inside the folder that holds the budget file.
//! Inside the skills folder no symlink is followed: a symlinked skill folder,
//! `SKILL.md`, `references` folder or reference fails the check.
//!
//! # Fail-closed rules
//!
//! A configured input that is missing, of the wrong type, unreadable or not
//! UTF-8 (for `SKILL.md`), a `SKILL.md` without parseable front matter or a
//! non-empty `description`, an empty skill scan and enumeration errors fail,
//! never silent skips. A budget file that checks nothing, or names an entry
//! or a skills section with no limit, is rejected.
//!
//! Deliberately not measured, matching the module check: regular files directly
//! in the skills folder (for example a `README.md`), and non-Markdown files in
//! a `references` folder.

use crate::frontmatter::front_matter;
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// A warn and/or fail limit in bytes. Either may be absent.
#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Limit {
    pub warn: Option<u64>,
    pub fail: Option<u64>,
}

impl Limit {
    fn is_empty(self) -> bool {
        self.warn.is_none() && self.fail.is_none()
    }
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

/// Lexical path policy: relative, non-empty, no `..`, no root or prefix.
fn check_relative(what: &str, raw: &str) -> Result<(), String> {
    if raw.trim().is_empty() {
        return Err(format!("{what}: empty path"));
    }
    let mut normal = 0;
    for c in Path::new(raw).components() {
        match c {
            Component::Normal(_) => normal += 1,
            Component::CurDir => {}
            Component::ParentDir => {
                return Err(format!(
                    "{what}: `..` is not allowed; paths stay inside the budget file's folder"
                ))
            }
            Component::RootDir | Component::Prefix(_) => {
                return Err(format!(
                    "{what}: absolute paths are not allowed; paths are relative to the budget file"
                ))
            }
        }
    }
    if normal == 0 {
        return Err(format!("{what}: path names no file or folder"));
    }
    Ok(())
}

fn normalized(raw: &str) -> PathBuf {
    Path::new(raw)
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect()
}

fn push_if_inverted(what: &str, l: Limit, problems: &mut Vec<String>) {
    if let (Some(w), Some(f)) = (l.warn, l.fail) {
        if w > f {
            problems.push(format!("{what}: warn {w} is above fail {f}"));
        }
    }
}

pub fn parse_budgets(text: &str) -> Result<Budgets, String> {
    let budgets: Budgets = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut problems = Vec::new();
    if budgets.skills.is_none() && budgets.entries.is_empty() {
        problems.push("budget file checks nothing: add [skills] or [[entry]]".into());
    }
    if let Some(s) = &budgets.skills {
        if let Err(e) = check_relative("skills.folder", &s.folder) {
            problems.push(e);
        }
        if s.description.is_empty() && s.skill_md.is_empty() && s.reference.is_empty() {
            problems.push("[skills] sets no limit".into());
        }
        push_if_inverted("skills.description", s.description, &mut problems);
        push_if_inverted("skills.skill_md", s.skill_md, &mut problems);
        push_if_inverted("skills.reference", s.reference, &mut problems);
    }
    let mut seen = HashSet::new();
    for e in &budgets.entries {
        let limit = Limit {
            warn: e.warn,
            fail: e.fail,
        };
        if let Err(err) = check_relative(&format!("entry {:?}", e.path), &e.path) {
            problems.push(err);
            continue;
        }
        if limit.is_empty() {
            problems.push(format!("entry {}: sets no limit", e.path));
        }
        if !seen.insert(normalized(&e.path)) {
            problems.push(format!("entry {}: listed twice", e.path));
        }
        push_if_inverted(&e.path, limit, &mut problems);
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

/// Resolve `rel` under the canonical `base`, following symlinks, and require
/// the result to stay inside `base`.
fn resolve_contained(base: &Path, rel: &str) -> Result<PathBuf, String> {
    let resolved = fs::canonicalize(base.join(rel)).map_err(|e| e.to_string())?;
    if resolved.starts_with(base) {
        Ok(resolved)
    } else {
        Err("resolves outside the budget file's folder".into())
    }
}

/// Read a regular file in full (proving it is readable) and return its bytes.
fn read_regular(path: &Path) -> Result<Vec<u8>, String> {
    let meta = fs::metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_file() {
        return Err("not a regular file".into());
    }
    fs::read(path).map_err(|e| e.to_string())
}

#[derive(PartialEq, Eq)]
enum Kind {
    Missing,
    Symlink,
    Dir,
    File,
    Other,
}

/// `lstat` without following symlinks. Errors other than absence are failures.
fn kind(path: &Path) -> Result<Kind, String> {
    match fs::symlink_metadata(path) {
        Ok(m) => {
            let t = m.file_type();
            Ok(if t.is_symlink() {
                Kind::Symlink
            } else if t.is_dir() {
                Kind::Dir
            } else if t.is_file() {
                Kind::File
            } else {
                Kind::Other
            })
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Kind::Missing),
        Err(e) => Err(e.to_string()),
    }
}

/// List a folder's entries, sorted. Any enumeration error is returned.
fn list(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        out.push(entry.map_err(|e| e.to_string())?.path());
    }
    out.sort();
    Ok(out)
}

fn rel(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .display()
        .to_string()
}

const NO_SYMLINKS: &str = "symlink; budgets don't follow symlinks in skills";

fn measure_skill(dir: &Path, base: &Path, sk: &SkillBudgets, report: &mut Report) {
    report.skill_count += 1;
    let skill_md = dir.join("SKILL.md");
    let label = rel(&skill_md, base);
    match kind(&skill_md) {
        Ok(Kind::File) => match fs::read(&skill_md) {
            Ok(bytes) => {
                let n = bytes.len() as u64;
                report.skill_md_total += n;
                report.skills.push(measured(label.clone(), n, sk.skill_md));
                match String::from_utf8(bytes) {
                    Ok(text) => measure_description(&text, &label, sk, report),
                    Err(_) => report.errors.push(format!("{label}: not valid UTF-8")),
                }
            }
            Err(e) => report.errors.push(format!("{label}: {e}")),
        },
        Ok(Kind::Missing) => report.errors.push(format!("{label}: missing")),
        Ok(Kind::Symlink) => report.errors.push(format!("{label}: {NO_SYMLINKS}")),
        Ok(_) => report.errors.push(format!("{label}: not a regular file")),
        Err(e) => report.errors.push(format!("{label}: {e}")),
    }

    let refs = dir.join("references");
    let refs_label = rel(&refs, base);
    match kind(&refs) {
        Ok(Kind::Missing) => {}
        Ok(Kind::Dir) => match list(&refs) {
            Ok(files) => {
                for f in files
                    .into_iter()
                    .filter(|f| f.extension().is_some_and(|x| x == "md"))
                {
                    let label = rel(&f, base);
                    match kind(&f) {
                        Ok(Kind::File) => match fs::read(&f) {
                            Ok(bytes) => {
                                let n = bytes.len() as u64;
                                report.reference_total += n;
                                report.skills.push(measured(label, n, sk.reference));
                            }
                            Err(e) => report.errors.push(format!("{label}: {e}")),
                        },
                        Ok(Kind::Symlink) => report.errors.push(format!("{label}: {NO_SYMLINKS}")),
                        Ok(_) => report.errors.push(format!("{label}: not a regular file")),
                        Err(e) => report.errors.push(format!("{label}: {e}")),
                    }
                }
            }
            Err(e) => report.errors.push(format!("{refs_label}: {e}")),
        },
        Ok(Kind::Symlink) => report.errors.push(format!("{refs_label}: {NO_SYMLINKS}")),
        Ok(_) => report.errors.push(format!("{refs_label}: not a folder")),
        Err(e) => report.errors.push(format!("{refs_label}: {e}")),
    }
}

fn measure_description(text: &str, label: &str, sk: &SkillBudgets, report: &mut Report) {
    let mut fm_errors = Vec::new();
    let Some(fields) = front_matter(text, label, &mut fm_errors) else {
        report.errors.push(format!("{label}: no front matter"));
        return;
    };
    if !fm_errors.is_empty() {
        report.errors.extend(fm_errors);
        return;
    }
    match fields.get("description").map(|d| d.trim()) {
        Some(d) if !d.is_empty() => {
            let n = d.len() as u64;
            report.description_total += n;
            report
                .skills
                .push(measured(format!("{label} description"), n, sk.description));
        }
        _ => report.errors.push(format!("{label}: no description")),
    }
}

/// Measure everything the budget file names. `base` is the file's folder.
pub fn measure(budgets: &Budgets, base: &Path) -> Report {
    let mut report = Report::default();
    let base = match fs::canonicalize(base) {
        Ok(b) => b,
        Err(e) => {
            report.errors.push(format!("{}: {e}", base.display()));
            return report;
        }
    };

    for e in &budgets.entries {
        let limit = Limit {
            warn: e.warn,
            fail: e.fail,
        };
        match resolve_contained(&base, &e.path).and_then(|p| read_regular(&p)) {
            Ok(bytes) => report
                .entries
                .push(measured(e.path.clone(), bytes.len() as u64, limit)),
            Err(err) => report.errors.push(format!("{}: {err}", e.path)),
        }
    }

    let Some(sk) = &budgets.skills else {
        return report;
    };
    let folder = match resolve_contained(&base, &sk.folder) {
        Ok(f) if f.is_dir() => f,
        Ok(_) => {
            report.errors.push(format!("{}: not a folder", sk.folder));
            return report;
        }
        Err(err) => {
            report.errors.push(format!("{}: {err}", sk.folder));
            return report;
        }
    };
    let children = match list(&folder) {
        Ok(c) => c,
        Err(err) => {
            report.errors.push(format!("{}: {err}", sk.folder));
            return report;
        }
    };
    for child in children {
        let label = rel(&child, &base);
        match kind(&child) {
            Ok(Kind::Dir) => measure_skill(&child, &base, sk, &mut report),
            Ok(Kind::Symlink) => report
                .errors
                .push(format!("{label}: symlinked skill folder; {NO_SYMLINKS}")),
            // Regular files directly in the skills folder are not skills.
            Ok(Kind::File) => {}
            Ok(Kind::Missing) => report
                .errors
                .push(format!("{label}: disappeared during enumeration")),
            Ok(Kind::Other) => report.errors.push(format!("{label}: not a folder")),
            Err(e) => report.errors.push(format!("{label}: {e}")),
        }
    }
    if report.skill_count == 0 {
        report
            .errors
            .push(format!("{}: no skill folders found", sk.folder));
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

/// Render the report: errors, every entry page, skill items only when over a
/// limit, then one summary line.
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
    let all = || report.entries.iter().chain(report.skills.iter());
    let warns = all().filter(|m| m.status == Status::Warn).count();
    let fails = all().filter(|m| m.status == Status::Fail).count() + report.errors.len();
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
/// (0 ok or warnings only, 1 any failure, 2 unreadable or invalid budget file).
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
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let p = std::env::temp_dir().join(format!(
                "agents-check-budget-{name}-{}-{}",
                std::process::id(),
                SEQ.fetch_add(1, Ordering::SeqCst)
            ));
            let _ = fs::remove_dir_all(&p);
            fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
        fn path(&self, rel: &str) -> PathBuf {
            self.0.join(rel)
        }
        fn write(&self, rel: &str, bytes: usize) {
            self.write_bytes(rel, &vec![b'x'; bytes]);
        }
        fn write_text(&self, rel: &str, text: &str) {
            self.write_bytes(rel, text.as_bytes());
        }
        fn write_bytes(&self, rel: &str, bytes: &[u8]) {
            let p = self.path(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, bytes).unwrap();
        }
        fn mkdir(&self, rel: &str) {
            fs::create_dir_all(self.path(rel)).unwrap();
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                // Restore permissions so cleanup works after the chmod test.
                for rel in ["skills/alpha/references/mode.md", "STATE.md"] {
                    let _ =
                        fs::set_permissions(self.0.join(rel), fs::Permissions::from_mode(0o644));
                }
            }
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

    /// A tree that passes CONFIG.
    fn passing() -> TempDir {
        let d = TempDir::new("tree");
        d.write("STATE.md", 10);
        d.write("program.md", 5);
        skill(&d, "alpha", "short", 10);
        d.write("skills/alpha/references/mode.md", 50);
        d
    }

    fn run(d: &TempDir) -> (Report, String) {
        let r = measure(&parse_budgets(CONFIG).unwrap(), &d.0);
        let out = render(&r);
        (r, out)
    }

    fn assert_fails_with(d: &TempDir, needle: &str) {
        let (r, out) = run(d);
        assert_eq!(r.worst(), Status::Fail, "{out}");
        assert!(out.contains(needle), "expected {needle:?} in:\n{out}");
    }

    // --- thresholds -------------------------------------------------------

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
    fn exact_limits_end_to_end() {
        let d = passing();
        d.write("STATE.md", 20); // exactly fail: warns, doesn't fail
        d.write("skills/alpha/references/mode.md", 80);
        let (r, out) = run(&d);
        assert_eq!(r.worst(), Status::Warn, "{out}");
        assert!(out.contains("WARN STATE.md: 20 B"), "{out}");
        assert!(
            out.contains("WARN skills/alpha/references/mode.md: 80 B"),
            "{out}"
        );
        d.write("STATE.md", 10); // exactly warn: ok
        assert!(run(&d).1.contains("ok   STATE.md: 10 B"));
    }

    #[test]
    fn counts_utf8_bytes_not_characters() {
        let d = passing();
        d.write_text("STATE.md", "ééééé"); // 5 characters, 10 bytes
        skill(&d, "alpha", "ünïcødé", 0); // 7 characters, 11 bytes
        let (r, out) = run(&d);
        assert!(out.contains("STATE.md: 10 B"), "{out}");
        assert_eq!(r.description_total, 11, "{out}");
    }

    // --- config -----------------------------------------------------------

    fn config_err(text: &str) -> String {
        parse_budgets(text).expect_err(text)
    }

    #[test]
    fn rejects_malformed_and_unknown_config() {
        config_err("[[entry]\npath = ");
        config_err("[[entry]]\npath = \"a\"\nmax = 3\n");
        config_err("[[entry]]\npath = \"a\"\nwarn = -1\n");
        config_err("[skills]\nskill_md = { warn = 1, limit = 2 }\n");
        let err = config_err("[[entry]]\npath = \"a\"\nwarn = 9\nfail = 3\n");
        assert!(err.contains("warn 9 is above fail 3"), "{err}");
    }

    #[test]
    fn rejects_no_op_config() {
        assert!(config_err("").contains("checks nothing"));
        assert!(config_err("# only a comment\n").contains("checks nothing"));
        assert!(config_err("[[entry]]\npath = \"a\"\n").contains("sets no limit"));
        assert!(config_err("[skills]\nfolder = \"skills\"\n").contains("[skills] sets no limit"));
        let dup = "[[entry]]\npath = \"a\"\nwarn = 1\n[[entry]]\npath = \"./a\"\nwarn = 2\n";
        assert!(config_err(dup).contains("listed twice"));
    }

    #[test]
    fn rejects_paths_outside_the_budget_folder() {
        for (path, want) in [
            ("/etc/passwd", "absolute"),
            ("../x.md", "`..`"),
            ("wiki/../../x.md", "`..`"),
            ("", "empty path"),
            ("  ", "empty path"),
            (".", "names no file"),
        ] {
            let err = config_err(&format!("[[entry]]\npath = {path:?}\nwarn = 1\n"));
            assert!(err.contains(want), "{path:?}: {err}");
        }
        assert!(
            config_err("[skills]\nfolder = \"../skills\"\nskill_md = { warn = 1 }\n")
                .contains("`..`")
        );
        assert!(
            config_err("[skills]\nfolder = \"/skills\"\nskill_md = { warn = 1 }\n")
                .contains("absolute")
        );
    }

    #[cfg(unix)]
    #[test]
    fn symlink_out_of_the_budget_folder_fails_and_inside_is_allowed() {
        use std::os::unix::fs::symlink;
        let outside = TempDir::new("outside");
        outside.write("secret.md", 3);
        let d = passing();
        fs::remove_file(d.path("STATE.md")).unwrap();
        symlink(outside.path("secret.md"), d.path("STATE.md")).unwrap();
        assert_fails_with(&d, "STATE.md: resolves outside the budget file's folder");

        fs::remove_file(d.path("STATE.md")).unwrap();
        d.write("real/STATE.md", 4);
        symlink(d.path("real/STATE.md"), d.path("STATE.md")).unwrap();
        let (r, out) = run(&d);
        assert_eq!(r.worst(), Status::Ok, "{out}");
    }

    // --- outcomes ---------------------------------------------------------

    #[test]
    fn all_within_budget_passes() {
        let d = passing();
        d.write_text("skills/README.md", "not a skill"); // deliberately ignored
        d.write("skills/alpha/references/notes.txt", 10_000); // not Markdown: ignored
        let (r, out) = run(&d);
        assert_eq!(r.worst(), Status::Ok, "{out}");
        assert_eq!(r.skill_count, 1);
        assert_eq!(r.reference_total, 50);
        assert_eq!(r.description_total, 5);
        assert!(out.ends_with("0 warnings, 0 failures\n"), "{out}");
        assert!(
            !out.contains("README") && !out.contains("notes.txt"),
            "{out}"
        );
    }

    #[test]
    fn warn_only_entry_never_fails() {
        let d = passing();
        d.write("program.md", 100_000);
        let (r, out) = run(&d);
        assert_eq!(r.worst(), Status::Warn);
        assert!(out.contains("WARN program.md: 100000 B"), "{out}");
        assert!(out.contains("[warn 10, no fail]"), "{out}");
        assert!(out.starts_with("ok   STATE.md"), "{out}");
    }

    #[test]
    fn over_fail_limits_fail() {
        let d = passing();
        d.write("STATE.md", 21);
        skill(&d, "alpha", "a description longer than twenty bytes", 300);
        d.write("skills/alpha/references/big.md", 81);
        let (r, out) = run(&d);
        assert_eq!(r.worst(), Status::Fail);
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
        assert!(out.contains("3 failures"), "{out}");
    }

    // --- fail closed: entries ---------------------------------------------

    #[test]
    fn missing_entry_page_fails() {
        let d = passing();
        fs::remove_file(d.path("STATE.md")).unwrap();
        assert_fails_with(&d, "FAIL STATE.md:");
    }

    #[test]
    fn directory_as_entry_page_fails() {
        let d = passing();
        fs::remove_file(d.path("STATE.md")).unwrap();
        d.mkdir("STATE.md");
        assert_fails_with(&d, "STATE.md: not a regular file");
    }

    // --- fail closed: skills ----------------------------------------------

    #[test]
    fn missing_or_wrong_type_skills_folder_fails() {
        let d = passing();
        fs::remove_dir_all(d.path("skills")).unwrap();
        assert_fails_with(&d, "FAIL skills:");
        d.write_text("skills", "a file");
        assert_fails_with(&d, "skills: not a folder");
    }

    #[test]
    fn empty_configured_skills_folder_fails() {
        let d = passing();
        fs::remove_dir_all(d.path("skills/alpha")).unwrap();
        d.write_text("skills/README.md", "not a skill");
        assert_fails_with(&d, "skills: no skill folders found");
    }

    #[test]
    fn skill_folder_without_core_fails() {
        let d = passing();
        d.mkdir("skills/beta/references");
        assert_fails_with(&d, "skills/beta/SKILL.md: missing");
    }

    #[test]
    fn core_of_wrong_type_fails() {
        let d = passing();
        d.mkdir("skills/beta/SKILL.md");
        assert_fails_with(&d, "skills/beta/SKILL.md: not a regular file");
    }

    #[test]
    fn malformed_front_matter_or_description_fails() {
        let d = passing();
        d.write_text("skills/beta/SKILL.md", "no front matter here\n");
        assert_fails_with(&d, "skills/beta/SKILL.md: no front matter");
        d.write_text("skills/beta/SKILL.md", "---\nname: beta\n---\nbody\n");
        assert_fails_with(&d, "skills/beta/SKILL.md: no description");
        d.write_text(
            "skills/beta/SKILL.md",
            "---\nname: beta\ndescription:\n---\n",
        );
        assert_fails_with(&d, "skills/beta/SKILL.md: no description");
    }

    #[test]
    fn non_utf8_core_fails() {
        let d = passing();
        d.write_bytes(
            "skills/beta/SKILL.md",
            b"---\nname: beta\ndescription: \xff\xfe\n---\n",
        );
        assert_fails_with(&d, "skills/beta/SKILL.md: not valid UTF-8");
    }

    #[test]
    fn references_of_wrong_type_fail() {
        let d = passing();
        d.mkdir("skills/alpha/references/sub.md");
        assert_fails_with(&d, "skills/alpha/references/sub.md: not a regular file");
        fs::remove_dir_all(d.path("skills/alpha/references")).unwrap();
        d.write_text("skills/alpha/references", "a file");
        assert_fails_with(&d, "skills/alpha/references: not a folder");
    }

    #[cfg(unix)]
    #[test]
    fn symlinks_inside_skills_fail() {
        use std::os::unix::fs::symlink;
        let d = passing();
        symlink(d.path("skills/alpha"), d.path("skills/linked")).unwrap();
        assert_fails_with(&d, "skills/linked: symlinked skill folder");
        fs::remove_file(d.path("skills/linked")).unwrap();
        symlink(
            d.path("program.md"),
            d.path("skills/alpha/references/link.md"),
        )
        .unwrap();
        assert_fails_with(&d, "skills/alpha/references/link.md: symlink");
        fs::remove_file(d.path("skills/alpha/references/link.md")).unwrap();
        symlink(
            d.path("nowhere.md"),
            d.path("skills/alpha/references/dangling.md"),
        )
        .unwrap();
        assert_fails_with(&d, "skills/alpha/references/dangling.md: symlink");
    }

    /// Permission bits don't stop root, so this test only asserts when the
    /// process really can't read the file.
    #[cfg(unix)]
    #[test]
    fn unreadable_files_fail_when_permissions_apply() {
        use std::os::unix::fs::PermissionsExt;
        let d = passing();
        for rel in ["skills/alpha/references/mode.md", "STATE.md"] {
            let p = d.path(rel);
            fs::set_permissions(&p, fs::Permissions::from_mode(0o000)).unwrap();
            if fs::read(&p).is_ok() {
                eprintln!("skipped: permissions don't apply to this user (root)");
                return;
            }
            assert_fails_with(&d, &format!("{rel}: "));
            fs::set_permissions(&p, fs::Permissions::from_mode(0o644)).unwrap();
        }
    }

    // --- exit codes -------------------------------------------------------

    #[test]
    fn run_budget_exit_codes() {
        let d = passing();
        d.write_text("budgets.toml", CONFIG);
        assert_eq!(run_budget(&d.path("budgets.toml")), 0);
        d.write("STATE.md", 30);
        assert_eq!(run_budget(&d.path("budgets.toml")), 1);
        assert_eq!(run_budget(&d.path("absent.toml")), 2);
        d.write_text("bad.toml", "[[entry]]\nwarn = 1\n");
        assert_eq!(run_budget(&d.path("bad.toml")), 2);
        d.write_text("empty.toml", "");
        assert_eq!(run_budget(&d.path("empty.toml")), 2);
    }
}
