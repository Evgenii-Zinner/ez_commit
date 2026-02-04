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
             - First line: <type>(<scope>): <description> (max 72 chars)\n\
             - Blank line\n\
             - Body: Explain WHAT was changed and WHY, with bullet points\n\
             - Use bullet points to list each change\n\
             - Types: feat, fix, chore, refactor, style, test, docs\n\n\
             Format your response EXACTLY like this:\n\
             [COMMIT_MESSAGE_START]\n\
             <type>(<scope>): <short description>\n\
             \n\
             - <what was changed and why>\n\
             - <another change>\n\
             - <reason for change>\n\
             [COMMIT_MESSAGE_END]\n\n\
             Return ONLY the markers and message content. No explanations.",
            project_tree, diff
        );

        debug!("Trying Copilot CLI with prompt ({} chars)", prompt.len());

        let response = Self::try_copilot_command(&prompt)
            .or_else(|_| Self::try_copilot_explain(&prompt))
            .or_else(|_| Self::try_gh_copilot_command(&prompt))
            .unwrap_or_default();

        // Extract message from markers
        let message = Self::extract_commit_message(&response);

        Ok(message)
    }

    fn extract_commit_message(response: &str) -> String {
        // Try to extract from markers (including multi-line content)
        if let Some(start) = response.find("[COMMIT_MESSAGE_START]") {
            if let Some(end) = response.find("[COMMIT_MESSAGE_END]") {
                if start < end {
                    let msg = response[start + "[COMMIT_MESSAGE_START]".len()..end]
                        .trim()
                        .to_string();
                    if !msg.is_empty() && msg.len() > 4 {
                        debug!("Extracted multi-line message from markers ({} chars)", msg.len());
                        return msg;
                    }
                }
            }
        }

        // Fallback: get first valid lines (up to a reasonable limit)
        let mut lines = Vec::new();
        for line in response.lines() {
            let trimmed = line.trim();
            
            // Stop at common delimiters
            if trimmed.starts_with("---") || trimmed.starts_with("===") {
                break;
            }
            
            // Skip header-like lines but allow regular content
            if trimmed.is_empty() {
                if !lines.is_empty() && lines.len() > 1 {
                    lines.push(""); // Preserve blank lines in body
                }
            } else if !trimmed.starts_with('[') && !trimmed.starts_with('#') {
                lines.push(trimmed);
            }
            
            // Stop after collecting a reasonable amount
            if lines.len() > 20 {
                break;
            }
        }

        if !lines.is_empty() {
            let result = lines.join("\n").trim().to_string();
            if result.len() > 4 {
                debug!("Extracted fallback message ({} chars)", result.len());
                return result;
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

