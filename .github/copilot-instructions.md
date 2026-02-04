# Copilot Instructions for ez_commit

## Project Overview

`ez_commit` is a Rust CLI tool that streamlines the git commit workflow. It provides an interactive TUI for staging files and uses GitHub Copilot to generate conventional commit messages based on code diffs and project context.

**Key differentiator:** Human-in-the-loop workflow where generated messages are always reviewed/edited before committing.

## Build & Test Commands

### Setup
```bash
cargo build
cargo build --release
```

### Testing
```bash
cargo test              # Run all tests
cargo test <test_name> # Run a specific test
cargo test -- --show-output  # See println! output
```

### Linting & Formatting
```bash
cargo fmt              # Format code
cargo clippy           # Lint check
cargo clippy --fix     # Auto-fix issues
```

### Running the Tool
```bash
cargo run -- <args>
```

## Architecture

### Core Layers

1. **Git Integration**
   - Hybrid approach: `git2` for fast status/diff queries, `std::process::Command` for final commits (respects user hooks/configs)
   - Context gathering via `git diff --cached` and file tree walk
   - File tree excludes: `.git`, `node_modules`, and other common build artifacts

2. **TUI Layer** (ratatui + crossterm)
   - Stateful list widget for file selection
   - Multi-select with `Space` bar, "select all" with `a` key
   - Visual indicators: `[x]` for selected files
   - Modes: Modified, Deleted, Untracked files

3. **AI Integration** (GitHub Copilot CLI)
   - Wraps `gh copilot explain` or uses `copilot-sdk-rust` (TBD)
   - Prompt format includes project structure + diff
   - Generates conventional commit messages only
   - Fallback: blank editor with warning if Copilot unavailable

4. **Editor Integration** (`edit` crate)
   - Detects user's default editor via `$EDITOR` → `$VISUAL` → `vi`
   - Creates temporary `COMMIT_EDITMSG` file for user review/editing
   - User can modify AI suggestion before final commit

### User Journey
1. Run `ez_commit`
2. Select files in TUI (Space to toggle, `a` for all)
3. Tool stages files, generates diff + project context
4. Copilot generates commit message
5. User reviews/edits in `$EDITOR`
6. Tool executes final commit respecting git hooks

## Implementation Notes

### Git Diff Extraction
- Uses `git diff` command-line tool for reliable diff retrieval
- Extracts actual code changes (not just file names) for AI context
- Each file diff is clearly marked with `=== filename ===` header
- Diff size is limited before sending to Copilot to avoid context overflow

## Key Conventions & Decisions

### Commit Message Format
- **Convention:** Conventional Commits (feat:, fix:, chore:, etc.)
- **Scope:** Optional, derived from project structure context
- **Description:** Concise, single line
- **AI constraint:** Output must be ONLY the commit message (no additional text)

### Diff Limiting
- Character limit on diffs to avoid overwhelming LLM context windows
- If diff is too large, warn user or prompt to split commit

### Error Handling
- Copilot auth failure → graceful fallback to blank editor
- Git operation failures → display error and exit safely
- No auto-recovery; user must fix issue manually

### Dependencies (Expected)
- `git2` or equivalent for git operations
- `ratatui` + `crossterm` for TUI
- `edit` crate for editor integration
- Copilot SDK (via CLI or Rust binding)

## Commit Message Generation

### Smart Multi-Layer Approach
1. **Copilot CLI (if available)**
   - Requests conventional commit with **summary + detailed body**
   - First line: `<type>(<scope>): <description>` (max 72 chars)
   - Blank line
   - Body: Bullet-point list of changes with reasons
   - Uses marker-based extraction: `[COMMIT_MESSAGE_START]...[COMMIT_MESSAGE_END]`
   - Automatically filters out explanations and reasoning

2. **Built-in Analyzer (fallback)**
   - Analyzes diff patterns (additions, removals, file types)
   - Detects change type: feat, fix, refactor, chore, test, docs
   - Identifies scope from file names
   - Generates description based on context
   - Instant results, no external dependencies

### Commit Message Format
```
feat(module): add new feature

- Implemented X functionality for Y reason
- Refactored Z to improve performance
- Added tests for edge cases
- Updated documentation
```

## Notes for Implementers

- Always allow human review of AI output (non-negotiable design requirement)
- Keep TUI minimal and focused (not a full Git GUI)
- Performance: prioritize quick file selection + diff generation
- Testing: include integration tests with git repositories
- Excluded from scope: branch management, remote handling
