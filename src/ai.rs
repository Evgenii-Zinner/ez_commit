//! Integration layer for invoking GitHub Copilot CLI and extracting a conventional commit
//! message from its output. This module attempts several possible local CLI invocations
//! (in decreasing order of preference) and falls back to the built-in `DiffAnalyzer`
//! when Copilot is unavailable or fails to produce a usable message.

use crate::analyzer::DiffAnalyzer;
use anyhow::Result;
use log::debug;
use std::process::Command;

/// Thin wrapper for Copilot CLI usage and message extraction.
///
/// `CopilotIntegration` provides a single high-level entry point, `generate_commit_message`,
/// which will try to obtain a high-quality conventional commit message from a Copilot
/// invocation. If Copilot cannot be used (not installed, fails, or output is unusable),
/// the module falls back to the deterministic `DiffAnalyzer`.
pub struct CopilotIntegration;

impl CopilotIntegration {
    /// Generate a conventional commit message for the given `project_tree` and `diff`.
    ///
    /// This will first attempt to call local Copilot/`gh copilot` tooling and extract a
    /// message wrapped between explicit markers. If no valid message is produced, the
    /// fallback analyzer is used to build a sensible conventional commit string.
    pub fn generate_commit_message(project_tree: &str, diff: &str) -> Result<String> {
        let copilot_message = Self::try_copilot(&project_tree, &diff);

        if let Ok(msg) = copilot_message {
            if !msg.is_empty() {
                return Ok(msg);
            }
        }

        let analyzed = DiffAnalyzer::analyze(diff);
        Ok(analyzed)
    }

    /// Compose a structured prompt and attempt to call available Copilot CLIs.
    ///
    /// Returns the raw extracted commit message or an empty string on failure.
    fn try_copilot(project_tree: &str, diff: &str) -> Result<String> {
        let prompt = format!(
            "Generate a conventional commit message for the following changes.\n\
             Project Structure:\n{}\n\n\
             Changes:\n{}\n\n\
             Instructions:\n\
             - First line: <type>(<scope>): <description> (max 72 chars)\n\
             - Blank line\n\
             - Body: Explain WHAT was changed and WHY, with bullet points\n\
             - Use bullet points to list each group of changes\n\
             - Types: feat, fix, chore, refactor, style, test, docs\n\n\
             Format your response EXACTLY like this:\n\
             [COMMIT_MESSAGE_START]\n\
             <type>(<scope>): <short description>\n\
             \n\
             - <where what was changed and why>\n\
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

        let message = Self::extract_commit_message(&response);

        Ok(message)
    }

    /// Extract a commit message from a Copilot CLI response string.
    ///
    /// This prefers the explicit marker format `[COMMIT_MESSAGE_START]...` but falls
    /// back to a heuristic extraction that picks sensible first lines from the response.
    fn extract_commit_message(response: &str) -> String {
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

        // Heuristic: collect non-header lines up to a reasonable limit and return them.
        let mut lines = Vec::new();
        for line in response.lines() {
            let trimmed = line.trim();

            if trimmed.starts_with("---") || trimmed.starts_with("===") {
                break;
            }

            if trimmed.is_empty() {
                if !lines.is_empty() && lines.len() > 1 {
                    lines.push("");
                }
            } else if !trimmed.starts_with('[') && !trimmed.starts_with('#') {
                lines.push(trimmed);
            }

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

    /// Try calling the standalone `copilot` CLI with `--prompt`.
    fn try_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: copilot --prompt ...");
        let output = Command::new("copilot").args(&["--prompt", prompt]).output()?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("copilot command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    /// Try calling an alternative `copilot_cli explain` command.
    fn try_copilot_explain(prompt: &str) -> Result<String> {
        debug!("Trying: copilot_cli explain ...");
        let output = Command::new("copilot_cli").args(&["explain", prompt]).output()?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("copilot_cli command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }

    /// Try calling the GitHub CLI `gh copilot explain` command as a last resort.
    fn try_gh_copilot_command(prompt: &str) -> Result<String> {
        debug!("Trying: gh copilot explain ...");
        let output = Command::new("gh").args(&["copilot", "explain", prompt]).output()?;

        if !output.status.success() {
            return Err(anyhow::anyhow!("gh copilot command failed"));
        }

        Ok(String::from_utf8(output.stdout)?.trim().to_string())
    }
}

