mod ai;
mod analyzer;
mod editor;
mod git;
mod tui;

use anyhow::Result;
use clap::Parser;
use log::{debug, info, warn};
use std::path::PathBuf;

#[derive(Parser)]
#[command(author, version, about = "Interactive commit helper with AI", long_about = None)]
struct Args {
    /// Limit diff size to this many characters
    #[arg(short, long, default_value = "5000")]
    diff_limit: usize,

    /// Maximum depth for project tree
    #[arg(short, long, default_value = "3")]
    tree_depth: usize,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    if args.verbose {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .format_timestamp(None)
            .init();
    } else {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Info)
            .format_timestamp(None)
            .init();
    }

    info!("ez_commit v{}", env!("CARGO_PKG_VERSION"));
    debug!("Verbose mode enabled");
    debug!("Diff limit: {} chars, Tree depth: {}", args.diff_limit, args.tree_depth);

    // Initialize git context
    debug!("Initializing git context...");
    let git_ctx = git::GitContext::new()?;
    info!("✓ Git repository found");

    // Get file statuses
    debug!("Fetching git file statuses...");
    let files = git_ctx.get_file_status()?;
    
    if files.is_empty() {
        warn!("No changes detected in working directory");
        return Ok(());
    }

    info!("Found {} file(s) with changes:", files.len());
    for file in &files {
        debug!("  - {} ({:?})", file.path.display(), file.status);
    }

    // Show TUI for file selection
    info!("Opening file selection UI...");
    let mut selector = tui::FileSelector::new(files.clone());
    let selected_indices = selector.run()?;

    if selected_indices.is_empty() {
        warn!("No files selected");
        return Ok(());
    }

    let selected_files: Vec<PathBuf> = selected_indices
        .iter()
        .map(|&i| files[i].path.clone())
        .collect();

    info!("Selected {} file(s) for commit:", selected_files.len());
    for file in &selected_files {
        debug!("  - {}", file.display());
    }

    // Stage the selected files
    debug!("Staging selected files...");
    git_ctx.stage_files(&selected_files)?;
    info!("✓ Files staged");

    // Get diff and project tree for AI
    debug!("Generating diff...");
    let diff = git_ctx.get_diff(&selected_files)?;
    let diff_size = diff.len();
    debug!("Diff size: {} bytes", diff_size);

    debug!("Scanning project tree...");
    let tree = git_ctx.get_project_tree(args.tree_depth)?;
    debug!("Project tree size: {} bytes", tree.len());

    // Limit diff size
    let diff = if diff.len() > args.diff_limit {
        warn!("Diff exceeds limit ({}), truncating to {} chars", diff_size, args.diff_limit);
        format!("{}...[truncated]", &diff[..args.diff_limit])
    } else {
        diff
    };

    // Generate commit message
    info!("Generating commit message...");
    let generated_message = ai::CopilotIntegration::generate_commit_message(&tree, &diff)?;
    info!("✓ Generated: {}", generated_message);

    // Let user edit the message
    info!("Opening editor for commit message review...");
    let final_message = editor::EditorIntegration::edit_message(&generated_message)?;

    if final_message.is_empty() {
        warn!("Commit message is empty. Aborting.");
        return Ok(());
    }

    if final_message != generated_message {
        debug!("User modified commit message");
    }

    // Commit
    info!("Committing changes...");
    git_ctx.commit(&final_message)?;

    info!("✓ Commit created successfully!");
    info!("Message: {}", final_message);

    Ok(())
}

