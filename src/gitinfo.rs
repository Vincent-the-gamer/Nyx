//! Read-only Git context for a worker workspace.
//!
//! Nyx displays the active branch and recent history in the branch popover and a compact
//! summary on each worker card. All commands are short-lived `git -C <cwd>` calls.

use crate::omp::{self, RunOutput};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Debug, Default)]
pub struct GitCommit {
    pub short: String,
    pub author: String,
    pub date: String,
    pub subject: String,
}

#[derive(Clone, Debug, Default)]
pub struct GitInfo {
    pub root: PathBuf,
    pub branch: String,
    pub detached: bool,
    pub upstream: String,
    pub ahead: usize,
    pub behind: usize,
    pub staged: usize,
    pub modified: usize,
    pub untracked: usize,
    pub conflicts: usize,
    pub remote: Option<String>,
    pub commits: Vec<GitCommit>,
}

pub fn inspect(cwd: &Path) -> Result<Option<GitInfo>, String> {
    let root_out = run_git(cwd, &["rev-parse", "--show-toplevel"]).map_err(|e| {
        if e.to_ascii_lowercase().contains("not found") || e.to_ascii_lowercase().contains("os error 2") {
            "git is not installed or not on PATH".to_string()
        } else {
            e
        }
    })?;
    if !root_out.success {
        let err = root_out.stderr.to_ascii_lowercase();
        if err.contains("not a git repository") || err.contains("not a git work tree") {
            return Ok(None);
        }
        return Err(first_line(&root_out.stderr).unwrap_or_else(|| "git rev-parse failed".into()));
    }
    let root = root_out.stdout.trim();
    if root.is_empty() {
        return Ok(None);
    }
    let root = PathBuf::from(root);
    let repo_root = std::fs::canonicalize(&root).unwrap_or(root);

    let mut info = GitInfo {
        root: repo_root,
        ..Default::default()
    };

    if let Ok(branch) = run_git(cwd, &["symbolic-ref", "--short", "-q", "HEAD"]) {
        if branch.success {
            info.branch = branch.stdout.trim().to_string();
        }
    }
    if let Ok(head) = run_git(cwd, &["rev-parse", "--short", "HEAD"]) {
        if head.success {
            let short = head.stdout.trim().to_string();
            if info.branch.is_empty() {
                info.detached = true;
                info.branch = format!("detached @ {short}");
            }
        }
    }
    if info.branch.is_empty() {
        info.branch = "HEAD".into();
    }

    if let Ok(status) = run_git(cwd, &["status", "--porcelain=v1", "--branch"]) {
        if status.success {
            parse_status(&status.stdout, &mut info);
        }
    }

    if let Ok(log) = run_git(
        cwd,
        &["log", "-n", "8", "--date=short", "--pretty=format:%h%x1f%an%x1f%ad%x1f%s"],
    ) {
        if log.success {
            for line in log.stdout.lines() {
                let mut parts = line.splitn(4, '\x1f');
                let short = parts.next().unwrap_or("").trim();
                let author = parts.next().unwrap_or("").trim();
                let date = parts.next().unwrap_or("").trim();
                let subject = parts.next().unwrap_or("").trim();
                if short.is_empty() {
                    continue;
                }
                info.commits.push(GitCommit {
                    short: short.to_string(),
                    author: author.to_string(),
                    date: date.to_string(),
                    subject: subject.to_string(),
                });
            }
        }
    }

    if let Ok(remote) = run_git(cwd, &["remote", "get-url", "origin"]) {
        if remote.success {
            let url = remote.stdout.trim().to_string();
            if !url.is_empty() {
                info.remote = Some(url);
            }
        }
    }
    Ok(Some(info))
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<RunOutput, String> {
    let mut argv = Vec::with_capacity(args.len() + 2);
    argv.push("-C".to_string());
    argv.push(cwd.to_string_lossy().to_string());
    argv.extend(args.iter().map(|s| s.to_string()));
    omp::run_command("git", &argv, Duration::from_secs(5), None)
}

fn first_line(s: &str) -> Option<String> {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|l| l.chars().take(180).collect())
}

fn parse_status(stdout: &str, info: &mut GitInfo) {
    for (idx, line) in stdout.lines().enumerate() {
        if idx == 0 && line.starts_with("## ") {
            let branch_line = line[3..].trim();
            let mut head = branch_line;
            if head.starts_with("No commits yet on ") {
                if info.branch.is_empty() || info.branch == "HEAD" {
                    info.branch = head.trim_start_matches("No commits yet on ").to_string();
                }
                continue;
            }
            if head.starts_with("Initial commit on ") {
                if info.branch.is_empty() || info.branch == "HEAD" {
                    info.branch = head.trim_start_matches("Initial commit on ").to_string();
                }
                continue;
            }
            if let Some((local, rest)) = head.split_once("...") {
                if (info.branch.is_empty() || info.branch == "HEAD" || info.branch == "HEAD (no branch)")
                    && !local.is_empty()
                {
                    info.branch = local.to_string();
                }
                let mut upstream = rest;
                if let Some(bracket) = rest.find(" [") {
                    upstream = &rest[..bracket];
                    let flags = &rest[bracket + 2..];
                    info.ahead = parse_flag(flags, "ahead ");
                    info.behind = parse_flag(flags, "behind ");
                }
                info.upstream = upstream.trim().trim_end_matches(']').to_string();
            } else {
                head = head.trim();
                if head == "HEAD (no branch)" {
                    info.detached = true;
                }
            }
            continue;
        }
        let bytes = line.as_bytes();
        if bytes.len() < 2 {
            continue;
        }
        let x = bytes[0] as char;
        let y = bytes[1] as char;
        if x == '?' && y == '?' {
            info.untracked += 1;
        } else if x == '!' && y == '!' {
            // Ignored entries are not reported by default; avoid counting them.
        } else if x == 'U' || y == 'U' || (x == 'A' && y == 'A') || (x == 'D' && y == 'D') {
            info.conflicts += 1;
        } else {
            if x != ' ' {
                info.staged += 1;
            }
            if y != ' ' {
                info.modified += 1;
            }
        }
    }
}

fn parse_flag(s: &str, key: &str) -> usize {
    let Some(pos) = s.find(key) else { return 0 };
    s[pos + key.len()..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect::<String>()
        .parse()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_branch_ahead_behind_and_status_counts() {
        let text = "## main...origin/main [ahead 2, behind 1]\n M src/a.rs\nA  src/b.rs\n?? new.txt\nUU conflict.rs\n";
        let mut info = GitInfo::default();
        parse_status(text, &mut info);
        assert_eq!(info.branch, "main");
        assert_eq!(info.upstream, "origin/main");
        assert_eq!(info.ahead, 2);
        assert_eq!(info.behind, 1);
        assert_eq!(info.modified, 1);
        assert_eq!(info.staged, 1);
        assert_eq!(info.untracked, 1);
        assert_eq!(info.conflicts, 1);
    }

    #[test]
    fn parses_initial_and_detached_branch_lines() {
        let mut info = GitInfo::default();
        parse_status("## No commits yet on trunk\n?? a\n", &mut info);
        assert_eq!(info.branch, "trunk");
        assert_eq!(info.untracked, 1);
        let mut detached = GitInfo::default();
        parse_status("## HEAD (no branch)\n", &mut detached);
        assert!(detached.detached);
    }
}
