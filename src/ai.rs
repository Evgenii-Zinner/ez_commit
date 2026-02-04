use anyhow::Result;
use log::debug;
use std::process::Command;

pub struct CopilotIntegration;

impl CopilotIntegration {
    pub fn generate_commit_message(project_tree: &str, diff: &str) -> Result<String> {
        let prompt = format!(
            "Generate a conventional commit message for the following changes.\n\
             Project Structure:\n{}\n\n\
             Changes:\n{}\n\n\
             Instructions:\n\
             - Use format: <type>(<scope>): <description>\n\
             - Types: feat, fix, chore, refactor, style, test, docs\n\
             - Keep description concise (under 72 chars)\n\
             - Return ONLY the commit message, no additional text",
            project_tree, diff
        );

        debug!("Calling GitHub Copilot CLI with prompt ({} chars)", prompt.len());

        // Try the new Copilot CLI command (copilot or copilot_cli)
        let message = Self::try_copilot_command(&prompt)
            .or_else(|_| Self::try_copilot_explain(&prompt))
            .or_else(|_| Self::try_gh_copilot_command(&prompt))
            .unwrap_or_else(|_| {
                debug!("All Copilot CLI attempts failed. Using fallback message.");
                "feat: Update code".to_string()
            });

        if message.is_empty() {
            debug!("Using fallback message");
            Ok("feat: Update code".to_string())
        } else {
            debug!("Copilot response: {}", message);
            Ok(message)
        }
    }

    fn try_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: copilot --prompt ...");
        let output = Command::new("copilot")
            .args(&["--prompt", prompt])
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8(output.stderr)?;
            debug!("copilot command failed: {}", stderr);
            return Err(anyhow::anyhow!("copilot command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    fn try_copilot_explain(prompt: &str) -> Result<String> {
        debug!("Trying: copilot_cli explain ...");
        let output = Command::new("copilot_cli")
            .args(&["explain", prompt])
            .output()?;

        if !output.status.success() {
            let stderr = String::from_utf8(output.stderr)?;
            debug!("copilot_cli failed: {}", stderr);
            return Err(anyhow::anyhow!("copilot_cli command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    fn try_gh_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: gh copilot explain ...");
        let output = Command::new("gh")
            .args(&["copilot", "explain", prompt])
            .output()?;

        let stderr = String::from_utf8(output.stderr)?;
        if !output.status.success() || !stderr.is_empty() {
            debug!("gh copilot failed: {}", stderr);
            return Err(anyhow::anyhow!("gh copilot command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }
}
