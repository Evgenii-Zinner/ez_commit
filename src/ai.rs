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
             - Keep description concise (under 72 chars)\n\n\
             IMPORTANT: Return your response in this format ONLY:\n\
             [COMMIT_MESSAGE_START]\n\
             <type>(<scope>): <description>\n\
             [COMMIT_MESSAGE_END]\n\n\
             Do NOT include any explanation, steps, or reasoning. Return ONLY the markers and message.",
            project_tree, diff
        );

        debug!("Trying Copilot CLI with prompt ({} chars)", prompt.len());

        let response = Self::try_copilot_command(&prompt)
            .or_else(|_| Self::try_copilot_explain(&prompt))
            .or_else(|_| Self::try_gh_copilot_command(&prompt))
            .unwrap_or_default();

        // Extract message from markers or use first line
        let message = Self::extract_commit_message(&response);

        Ok(message)
    }

    fn extract_commit_message(response: &str) -> String {
        // Try to extract from markers
        if let Some(start) = response.find("[COMMIT_MESSAGE_START]") {
            if let Some(end) = response.find("[COMMIT_MESSAGE_END]") {
                if start < end {
                    let msg = response[start + "[COMMIT_MESSAGE_START]".len()..end]
                        .trim()
                        .to_string();
                    if !msg.is_empty() {
                        debug!("Extracted message from markers");
                        return msg;
                    }
                }
            }
        }

        // Fallback: get first non-empty line that looks like a commit message
        for line in response.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() 
                && !trimmed.starts_with('[')
                && !trimmed.starts_with('-')
                && !trimmed.starts_with('#')
                && !trimmed.starts_with('*')
                && trimmed.len() > 4
                && trimmed.len() < 150 {
                debug!("Extracted first valid commit line");
                return trimmed.to_string();
            }
        }

        debug!("Could not extract clean message from response");
        String::new()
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

