use anyhow::Result;
use log::debug;
use std::env;
use std::fs;
use std::process::Command;

pub struct EditorIntegration;

impl EditorIntegration {
    pub fn edit_message(initial_message: &str) -> Result<String> {
        let editor = Self::get_editor();
        debug!("Using editor: {}", editor);

        // Create temp file with .txt extension so Windows recognizes it
        let temp_dir = env::temp_dir();
        let temp_path = temp_dir.join("ez_commit_msg.txt");
        
        debug!("Created temp file: {}", temp_path.display());
        fs::write(&temp_path, initial_message)?;

        let mut cmd = Command::new(&editor);
        cmd.arg(&temp_path);

        debug!("Launching editor...");
        cmd.status()?;

        let final_message = fs::read_to_string(&temp_path)?;
        
        // Clean up temp file
        let _ = fs::remove_file(&temp_path);
        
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

