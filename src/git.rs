use anyhow::Result;
use git2::{Repository, Status};
use log::debug;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct FileStatus {
    pub path: PathBuf,
    pub status: FileState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileState {
    Modified,
    Deleted,
    Untracked,
}

pub struct GitContext {
    repo: Repository,
}

impl GitContext {
    pub fn new() -> Result<Self> {
        let repo = Repository::open(".")?;
        Ok(GitContext { repo })
    }

    pub fn get_file_status(&self) -> Result<Vec<FileStatus>> {
        let mut statuses = Vec::new();
        let status = self.repo.statuses(None)?;

        for entry in status.iter() {
            let path = PathBuf::from(entry.path().unwrap_or(""));
            let flags = entry.status();

            debug!("File: {}, Flags: {:?}", path.display(), flags);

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

    pub fn get_diff(&self, staged_files: &[PathBuf]) -> Result<String> {
        let mut diff = String::new();

        for file_path in staged_files {
            // Use git command directly - simpler and more reliable
            debug!("Getting diff for: {}", file_path.display());
            
            let git_diff = self.get_diff_via_git(&file_path)?;
            
            if !git_diff.is_empty() {
                diff.push_str(&format!("\n=== {} ===\n", file_path.display()));
                diff.push_str(&git_diff);
            }
        }

        Ok(diff)
    }

    fn get_diff_via_git(&self, file_path: &PathBuf) -> Result<String> {
        use std::process::Command;

        // Use --cached to get diff of staged changes
        let output = Command::new("git")
            .args(&["diff", "--cached", "--", file_path.to_str().unwrap_or("")])
            .output()?;

        if output.status.success() {
            let stdout = String::from_utf8(output.stdout)?;
            if stdout.is_empty() {
                debug!("No staged changes for {}", file_path.display());
            } else {
                debug!("Got {} bytes of diff for {}", stdout.len(), file_path.display());
            }
            Ok(stdout)
        } else {
            let stderr = String::from_utf8(output.stderr)?;
            debug!("git diff failed: {}", stderr);
            Err(anyhow::anyhow!("git diff failed: {}", stderr))
        }
    }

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

        // Skip hidden and common non-essential directories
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

    pub fn stage_files(&self, files: &[PathBuf]) -> Result<()> {
        let mut index = self.repo.index()?;

        for file_path in files {
            index.add_path(file_path)?;
        }

        index.write()?;
        Ok(())
    }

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
