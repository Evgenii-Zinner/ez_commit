//! Lightweight git helpers built on top of `git2` for status, diffs, staging,
//! and committing. The module is intentionally small: it exposes the subset of
//! operations needed by the TUI and AI integration.

use anyhow::Result;
use git2::{Repository, Status};
use log::debug;
use std::path::{Path, PathBuf};

/// Representation of a repository file and its current state.
#[derive(Debug, Clone)]
pub struct FileStatus {
    /// Path to the file relative to repository root.
    pub path: PathBuf,
    /// Logical state used by the UI to drive selection and staging.
    pub status: FileState,
}

/// Logical states used to present file information to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    Modified,
    Deleted,
    Untracked,
}

/// Small context object that holds an opened `git2::Repository` and exposes
/// convenience methods used by the rest of the application.
pub struct GitContext {
    repo: Repository,
}

impl GitContext {
    /// Open the repository at the current working directory and return a new
    /// `GitContext`.
    pub fn new() -> Result<Self> {
        let repo = Repository::open(".")?;
        Ok(GitContext { repo })
    }

    /// Return a vector of `FileStatus` for files that are relevant (modified,
    /// deleted, untracked). The function maps `git2::Status` flags to the
    /// simpler `FileState` used by the TUI.
    pub fn get_file_status(&self) -> Result<Vec<FileStatus>> {
        let mut statuses = Vec::new();
        let status = self.repo.statuses(None)?;

        for entry in status.iter() {
            let path = PathBuf::from(entry.path().unwrap_or(""));
            let flags = entry.status();

            let file_state = if flags.contains(Status::WT_DELETED) {
                Some(FileState::Deleted)
            } else if flags.contains(Status::WT_MODIFIED) {
                Some(FileState::Modified)
            } else if flags.contains(Status::WT_NEW) {
                Some(FileState::Untracked)
            } else if flags.contains(Status::INDEX_NEW) {
                Some(FileState::Modified)
            } else if flags.contains(Status::INDEX_MODIFIED) {
                Some(FileState::Modified)
            } else if flags.contains(Status::INDEX_DELETED) {
                Some(FileState::Deleted)
            } else {
                None
            };

            if let Some(state) = file_state {
                statuses.push(FileStatus { path, status: state });
            }
        }

        Ok(statuses)
    }

    /// Build a combined diff string for the provided `staged_files`. Each file's
    /// diff is separated with a `=== filename ===` header to make parsing and
    /// prompting simpler for downstream code.
    pub fn get_diff(&self, staged_files: &[PathBuf]) -> Result<String> {
        let mut diff = String::new();

        for file_path in staged_files {
            let git_diff = self.get_diff_via_git(&file_path)?;

            if !git_diff.is_empty() {
                diff.push_str(&format!("\n=== {} ===\n", file_path.display()));
                diff.push_str(&git_diff);
            }
        }

        Ok(diff)
    }

    /// Execute `git diff --cached -- <file>` to obtain the staged diff for a
    /// single file. Returns the stdout on success or an error containing stderr
    /// if the git process failed.
    fn get_diff_via_git(&self, file_path: &PathBuf) -> Result<String> {
        use std::process::Command;

        let output = Command::new("git")
            .args(&["diff", "--cached", "--", file_path.to_str().unwrap_or("")])
            .output()?;

        if output.status.success() {
            let stdout = String::from_utf8(output.stdout)?;
            Ok(stdout)
        } else {
            let stderr = String::from_utf8(output.stderr)?;
            debug!("git diff failed: {}", stderr);
            Err(anyhow::anyhow!("git diff failed: {}", stderr))
        }
    }

    /// Walk the repository working tree up to `max_depth` and return a compact
    /// textual representation suitable for inclusion in prompts.
    pub fn get_project_tree(&self, max_depth: usize) -> Result<String> {
        let mut tree = String::new();
        self.walk_directory(self.repo.workdir().unwrap(), &mut tree, 0, max_depth)?;
        Ok(tree)
    }

    fn walk_directory(
        &self,
        path: &Path,
        tree: &mut String,
        depth: usize,
        max_depth: usize,
    ) -> Result<()> {
        if depth > max_depth {
            return Ok(());
        }

        // Common directories we don't want to include in the tree output.
        let skip_dirs = [".git", "node_modules", "target", ".idea", "dist", "build"];

        for entry in path.read_dir()? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name();
            let name_str = name.to_string_lossy();

            if skip_dirs.contains(&name_str.as_ref()) {
                continue;
            }

            let indent = "  ".repeat(depth);
            if path.is_dir() {
                tree.push_str(&format!("{}{}/\n", indent, name_str));
                self.walk_directory(&path, tree, depth + 1, max_depth)?;
            } else {
                tree.push_str(&format!("{}{}\n", indent, name_str));
            }
        }

        Ok(())
    }

    /// Stage the provided files in the index. This writes the index back to disk
    /// but does not create a commit.
    pub fn stage_files(&self, files: &[PathBuf]) -> Result<()> {
        let mut index = self.repo.index()?;

        for file_path in files {
            index.add_path(file_path)?;
        }

        index.write()?;
        Ok(())
    }

    /// Create a commit with the provided `message`. Uses the repository's
    /// default signature and the current INDEX as the commit tree.
    pub fn commit(&self, message: &str) -> Result<()> {
        let signature = self.repo.signature()?;
        let tree_id = {
            let mut index = self.repo.index()?;
            index.write_tree()?
        };

        let tree = self.repo.find_tree(tree_id)?;
        let head = self.repo.head()?;
        let parent_commit = self.repo.find_commit(head.target().unwrap())?;

        self.repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &[&parent_commit],
        )?;

        Ok(())
    }
}
