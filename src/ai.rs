use crate::analyzer::DiffAnalyzer;
use anyhow::Result;
use log::debug;
use std::process::Command;

pub struct CopilotIntegration;

impl CopilotIntegration {
    pub fn generate_commit_message(project_tree: &str, diff: &str) -> Result<String> {
        debug!("Attempting to generate commit message");

        // Try Copilot CLI first
        let copilot_message = Self::try_copilot(&project_tree, &diff);
        
        if let Ok(msg) = copilot_message {
            if !msg.is_empty() {
                debug!("✓ Using Copilot message");
                return Ok(msg);
            }
        }

        // Fallback to analyzer if Copilot fails or returns empty
        debug!("Copilot unavailable, using smart analyzer");
        let analyzed = DiffAnalyzer::analyze(diff);
        Ok(analyzed)
    }

    fn try_copilot(project_tree: &str, diff: &str) -> Result<String> {
        let prompt = format!(
            "Generate a conventional commit message for the following changes.\n\
             Project Structure:\n{}\n\n\
             Changes:\n{}\n\n\
             Instructions:\n\
             - Use format: <type>(<scope>): <description>\n\
             - Types: feat, fix, chore, refactor, style, test, docs\n\
             - Keep description concise (under 72 chars)\n\
             - Return ONLY the commit message, no additional text or explanations or steps",
            project_tree, diff
        );

        debug!("Trying Copilot CLI with prompt ({} chars)", prompt.len());

        let message = Self::try_copilot_command(&prompt)
            .or_else(|_| Self::try_copilot_explain(&prompt))
            .or_else(|_| Self::try_gh_copilot_command(&prompt))
            .unwrap_or_default();

        Ok(message)
    }

    fn try_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: copilot --prompt ...");
        let output = Command::new("copilot")
            .args(&["--prompt", prompt])
            .output()?;

        if !output.status.success() {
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
            return Err(anyhow::anyhow!("copilot_cli command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    fn try_gh_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: gh copilot explain ...");
        let output = Command::new("gh")
            .args(&["copilot", "explain", prompt])
            .output()?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("gh copilot command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }
}

