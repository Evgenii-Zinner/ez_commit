use anyhow::Result;
use log::debug;
use std::env;
use std::fs;
use std::process::Command;
use tempfile::NamedTempFile;

pub struct EditorIntegration;

impl EditorIntegration {
    pub fn edit_message(initial_message: &str) -> Result<String> {
        let editor = Self::get_editor();
        debug!("Using editor: {}", editor);

        let temp_file = NamedTempFile::new()?;
        debug!("Created temp file: {}", temp_file.path().display());
        fs::write(temp_file.path(), initial_message)?;

        let mut cmd = Command::new(&editor);
        cmd.arg(temp_file.path());

        debug!("Launching editor...");
        cmd.status()?;

        let final_message = fs::read_to_string(temp_file.path())?;
        debug!("Editor returned: {} bytes", final_message.len());
        Ok(final_message.trim().to_string())
    }

    fn get_editor() -> String {
        let editor = env::var("EDITOR")
            .or_else(|_| env::var("VISUAL"))
            .unwrap_or_else(|_| {
                if cfg!(target_os = "windows") {
                    "notepad".to_string()
                } else {
                    "vi".to_string()
                }
            });
        
        debug!("Editor selection: {}", editor);
        editor
    }
}
