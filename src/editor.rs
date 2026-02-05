//! Utilities to open the user's preferred editor for reviewing and editing
//! generated commit messages. The implementation writes the initial message to a
//! temporary file, invokes the editor, and returns the final contents.

use anyhow::Result;
use std::env;
use std::fs;
use std::process::Command;

/// Small helper used to open the user's editor and return the edited message.
pub struct EditorIntegration;

impl EditorIntegration {
    /// Write `initial_message` to a temporary file, open the user's editor, then
    /// return the final contents as a trimmed `String`.
    ///
    /// The editor is resolved from the `EDITOR` or `VISUAL` environment variables
    /// and falls back to `notepad` on Windows or `vi` on Unix-like systems.
    pub fn edit_message(initial_message: &str) -> Result<String> {
        let editor = Self::get_editor();

        let temp_dir = env::temp_dir();
        let temp_path = temp_dir.join("ez_commit_msg.txt");

        fs::write(&temp_path, initial_message)?;

        let mut cmd = Command::new(&editor);
        cmd.arg(&temp_path);

        // Wait for the editor process to finish before reading the file.
        cmd.status()?;

        let final_message = fs::read_to_string(&temp_path)?;

        // Best-effort cleanup of the temporary file.
        let _ = fs::remove_file(&temp_path);

        Ok(final_message.trim().to_string())
    }

    /// Resolve the user's editor preference from environment variables with a
    /// sensible platform-specific default.
    fn get_editor() -> String {
        env::var("EDITOR")
            .or_else(|_| env::var("VISUAL"))
            .unwrap_or_else(|_| {
                if cfg!(target_os = "windows") {
                    "notepad".to_string()
                } else {
                    "vi".to_string()
                }
            })
    }
}

