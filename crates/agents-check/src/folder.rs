//! Skills-folder validation and root leftover checks.

use crate::skill::check_skill;
use crate::util::{lexists, shown};
use std::os::unix::fs::FileTypeExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Whether the Git repository whose top level is `root` tracks `name`:
/// `Ok(true)` / `Ok(false)`, or `Err(detail)` when that can't be told.
///
/// A root without its own `.git` (a source export) has no tracked files; a
/// repository above `root` is never asked. Matches `scripts/check.sh` `git_tracks`.
fn git_tracks(root: &Path, name: &str) -> Result<bool, String> {
    if !lexists(&root.join(".git")) {
        return Ok(false);
    }

    let git_env: Vec<(String, String)> = std::env::vars()
        .filter(|(k, _)| !k.starts_with("GIT_"))
        .collect();

    let run_git = |argv: &[&str]| -> Result<std::process::Output, String> {
        let mut cmd = Command::new("git");
        cmd.arg("-C")
            .arg(root)
            .arg("-c")
            .arg("core.fsmonitor=false")
            .args(argv)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env_clear();
        for (k, v) in &git_env {
            cmd.env(k, v);
        }
        cmd.output()
            .map_err(|e| format!("git did not run: {e}"))
    };

    let top = run_git(&["rev-parse", "--show-toplevel"])?;
    if !top.status.success() {
        let code = top.status.code().unwrap_or(-1);
        let err = String::from_utf8_lossy(&top.stderr);
        return Err(format!(
            "git rev-parse exit {code}: {}",
            err.trim_end()
        ));
    }
    let top_path = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim());
    let top_real = top_path
        .canonicalize()
        .unwrap_or(top_path);
    let root_real = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if top_real != root_real {
        return Err("the repository's top level is not the checked root".into());
    }

    let listed = run_git(&["ls-files", "-z", "--", name])?;
    if !listed.status.success() {
        let code = listed.status.code().unwrap_or(-1);
        let err = String::from_utf8_lossy(&listed.stderr);
        return Err(format!(
            "git ls-files exit {code}: {}",
            err.trim_end()
        ));
    }
    Ok(!listed.stdout.is_empty())
}

/// Why the root's `.gitmodules` fails the M0 check, or `None` when it may stay.
///
/// Absent is fine, and so is an empty untracked placeholder: a zero-length
/// file, or the zero-size character device a sandbox binds over a path it
/// hides. The file is only stat'ed, never opened. Matches `scripts/check.sh`.
fn gitmodules_problem(root: &Path) -> Option<String> {
    let path = root.join(".gitmodules");
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => return None,
    };
    let ft = meta.file_type();
    let ok_type = ft.is_file() || ft.is_char_device();
    if !ok_type || meta.len() != 0 {
        return Some(
            ".gitmodules: not an empty placeholder; the upstream machinery was removed in M0"
                .into(),
        );
    }
    match git_tracks(root, ".gitmodules") {
        Ok(true) => Some(
            ".gitmodules: tracked by Git; the upstream machinery was removed in M0".into(),
        ),
        Ok(false) => None,
        Err(detail) => Some(format!(
            ".gitmodules: can't tell whether Git tracks it ({detail})"
        )),
    }
}

/// Errors, warnings and the number of skills checked for a skills folder.
///
/// `display_root` is the repository root used for path display (Python global ROOT).
/// `leftover_root` is where upstream leftovers are checked when `root_checks` is set.
pub fn check_folder(
    folder: &Path,
    namespaces: Option<&[&str]>,
    root_checks: bool,
    required: bool,
    leftover_root: &Path,
    display_root: &Path,
) -> (Vec<String>, Vec<String>, usize) {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut count = 0usize;

    if root_checks {
        for leftover in ["upstream", "upstream.toml"] {
            if lexists(&leftover_root.join(leftover)) {
                errors.push(format!(
                    "{leftover}: the upstream machinery was removed in M0"
                ));
            }
        }
        if let Some(problem) = gitmodules_problem(leftover_root) {
            errors.push(problem);
        }
    }

    if !lexists(folder) {
        if required {
            errors.push(format!("{}: no such folder", shown(folder, display_root)));
        }
        return (errors, warnings, count);
    }

    let is_symlink = folder
        .symlink_metadata()
        .map(|m| m.file_type().is_symlink())
        .unwrap_or(false);
    if is_symlink || !folder.is_dir() {
        errors.push(format!("{}: not a folder", shown(folder, display_root)));
        return (errors, warnings, count);
    }

    let mut children: Vec<_> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .collect();
    children.sort();
    for child in children {
        let is_symlink = child
            .symlink_metadata()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false);
        if is_symlink || child.is_dir() {
            let (e, w) = check_skill(&child, namespaces, display_root);
            errors.extend(e);
            warnings.extend(w);
            count += 1;
        }
    }
    (errors, warnings, count)
}
