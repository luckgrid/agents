//! CLI tests for `agents-check --budget` (AG-R02, AG-R03): path resolution
//! from another working directory, option conflicts, exit codes, and that the
//! module-check CLI is unchanged.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_agents-check");

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

struct Fixture(PathBuf);
impl Fixture {
    /// `<tmp>/<name>/site/` holds budgets.toml, STATE.md and skills/alpha.
    fn new(name: &str, state_bytes: usize) -> Self {
        let root = std::env::temp_dir().join(format!(
            "agents-check-budget-cli-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let site = root.join("site");
        fs::create_dir_all(site.join("skills/alpha/references")).unwrap();
        fs::write(
            site.join("budgets.toml"),
            "[skills]\nskill_md = { warn = 100, fail = 200 }\n\n[[entry]]\npath = \"STATE.md\"\nwarn = 10\nfail = 20\n",
        )
        .unwrap();
        fs::write(site.join("STATE.md"), "x".repeat(state_bytes)).unwrap();
        fs::write(
            site.join("skills/alpha/SKILL.md"),
            "---\nname: alpha\ndescription: A test skill.\n---\nbody\n",
        )
        .unwrap();
        fs::write(site.join("skills/alpha/references/mode.md"), "mode\n").unwrap();
        Fixture(root)
    }
    fn site(&self) -> PathBuf {
        self.0.join("site")
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run(cwd: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(cwd)
        // Point root discovery away from the fixture; budgets must not depend on it.
        .env("AGENTS_CHECK_ROOT", repo_root())
        .output()
        .unwrap()
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn absolute_budget_file_resolves_from_its_own_folder() {
    let f = Fixture::new("abs", 5);
    let file = f.site().join("budgets.toml");
    let o = run(
        &std::env::temp_dir(),
        &["--budget", "--budget-file", file.to_str().unwrap()],
    );
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("ok   STATE.md: 5 B"), "{}", text(&o));
    assert!(text(&o).contains("1 skills"), "{}", text(&o));
}

#[test]
fn relative_budget_file_resolves_against_the_working_directory() {
    let f = Fixture::new("rel", 5);
    let o = run(&f.0, &["--budget", "--budget-file", "site/budgets.toml"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("ok   STATE.md: 5 B"), "{}", text(&o));
    // From inside the site folder, a bare file name works too.
    let o = run(&f.site(), &["--budget", "--budget-file", "budgets.toml"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
}

#[test]
fn exit_codes() {
    let f = Fixture::new("exit", 21);
    let file = f.site().join("budgets.toml");
    let file = file.to_str().unwrap();
    let o = run(&f.0, &["--budget", "--budget-file", file]);
    assert_eq!(o.status.code(), Some(1), "{}", text(&o));
    assert!(text(&o).contains("FAIL STATE.md: 21 B"), "{}", text(&o));

    fs::write(f.site().join("budgets.toml"), "[[entry]\n").unwrap();
    assert_eq!(
        run(&f.0, &["--budget", "--budget-file", file])
            .status
            .code(),
        Some(2)
    );
    fs::write(f.site().join("budgets.toml"), "").unwrap();
    let o = run(&f.0, &["--budget", "--budget-file", file]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("checks nothing"), "{}", text(&o));
    let missing = f.site().join("absent.toml");
    let o = run(
        &f.0,
        &["--budget", "--budget-file", missing.to_str().unwrap()],
    );
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
}

#[test]
fn budget_rejects_module_check_options() {
    let root = repo_root();
    for args in [
        &["--budget", "--engine", "baseline"][..],
        &["--budget", "--engine", "native"],
        &["--budget", "--self-test"],
        &["--budget", "--namespaces", "grill"],
        &["--budget", "skills"],
        &["--budget-file", "budgets.toml"],
    ] {
        let o = run(&root, args);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {}", text(&o));
        assert!(
            o.stdout.is_empty(),
            "{args:?} must not run a check: {}",
            text(&o)
        );
    }
}

#[test]
fn repository_budgets_pass_from_the_repository_root() {
    let o = run(&repo_root(), &["--budget"]);
    assert_eq!(o.status.code(), Some(0), "{}", text(&o));
    assert!(text(&o).contains("0 failures"), "{}", text(&o));
}

#[test]
fn module_check_cli_is_unchanged() {
    let root = repo_root();
    let native = run(&root, &[]);
    let explicit = run(&root, &["--engine", "native"]);
    let baseline = run(&root, &["--engine", "baseline"]);
    for o in [&native, &explicit, &baseline] {
        assert_eq!(o.status.code(), Some(0), "{}", text(o));
    }
    assert_eq!(native.stdout, explicit.stdout);
    assert_eq!(native.stdout, baseline.stdout);
    assert!(String::from_utf8_lossy(&native.stdout).starts_with("ok: "));
}
