# Design Document: ez_commit

**Status:** Draft | **Author:** Evgenii Zinner | **Language:** Rust

## 1. Overview
`ez_commit` is a CLI tool designed to replace the manual `git add` and `git commit -m "..."` loop. It provides an interactive interface for staging files and utilizes GitHub Copilot’s LLM capabilities to generate high-quality, context-aware commit messages based on code changes and project structure.

## 2. Goals & Non-Goals
### Goals
- **Selective Staging:** Interactive TUI to pick files (like `git add -p` but for whole files).
- **AI Intelligence:** Use GitHub Copilot to understand *what* changed.
- **Conventional Commits:** Enforce `feat:`, `fix:`, `chore:`, etc.
- **Human-in-the-loop:** Always allow manual editing before the final commit.

### Non-Goals
- Full Git GUI (not a replacement for `gitui` or `lazygit`).
- Managing branches or remotes.

## 3. User Journey
1. **Initialize:** User runs `ez_commit`.
2. **Select:** A TUI list shows "Modified", "Deleted", and "Untracked" files.
   - User toggles files using `Space`.
   - User can press `a` to select all.
3. **Analyze:** 
   - Tool stages selected files internally and generates a diff.
   - Tool reads the project tree to give Copilot context on where the changes sit.
   - Tool calls GitHub Copilot CLI with a specialized prompt.
4. **Review:** The generated message opens in the user’s `$EDITOR`.
5. **Commit:** Upon saving and closing, the tool executes `git commit -m "<message>"`.

## 4. Architecture & Technical Stack

### A. Git Integration (`git2-rs` or CLI Wrapper)
- **Decision:** Use a mix of `git2` (for fast status/diff) and `std::process::Command` (for the final commit to respect user hooks/configs).
- **Context Gathering:** 
  - `git diff --cached`: To get the actual code changes.
  - `tree` or a recursive file walk (excluding `.git`, `node_modules`, etc.) to provide "Project Tree" context to the AI.

### B. TUI Layer (`ratatui` + `crossterm`)
- A simple stateful list for file selection.
- Multi-select capability with visual indicators (`[x]`).

### C. AI Integration (GitHub Copilot CLI)
- **Mechanism:** The tool will wrap `gh copilot explain` or use the `copilot-sdk-rust`.
- **Prompt Engineering:**
  ```text
  Generate a conventional commit message for the following diff.
  Project Structure: {tree_structure}
  Diff: {diff_content}
  Format: <type>(<scope>): <description>
  Keep it concise.
  Answer should contain ONLY commit message
  ```

### D. Editor Integration (`edit` crate)
- Uses the `edit` crate to find the user's default editor (`$EDITOR`, `$VISUAL`, or fallback to `vi`).
- Creates a temporary file `COMMIT_EDITMSG` with the AI's suggestion for the user to modify.

## 5. Implementation Details
- **Error Handling:** If Copilot is not authenticated, fallback to a blank editor with a warning.
- **Performance:** Diff generation should be limited to a specific character count to avoid blowing out LLM context windows.