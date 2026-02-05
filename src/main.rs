//! ez_commit - small driver that wires together the TUI, git helpers, editor and
//! AI integration to provide an interactive commit flow.

mod ai;
mod analyzer;
mod editor;
mod git;
mod tui;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

/// CLI arguments for the application.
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

    // Initialize logging according to verbosity flag.
    if args.verbose {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Debug)
            .format_timestamp(None)
            .init();
    } else {
        env_logger::Builder::from_default_env()
            .filter_level(log::LevelFilter::Warn)
            .format_timestamp(None)
            .init();
    }

    println!("\n🚀 ez_commit v{}\n", env!("CARGO_PKG_VERSION"));

    let git_ctx = git::GitContext::new()?;

    let files = git_ctx.get_file_status()?;

    if files.is_empty() {
        println!("\n✗ No changes detected");
        return Ok(());
    }

    println!("\n📝 Found {} file(s) with changes\n", files.len());
    for file in &files {
        println!("  • {}", file.path.display());
    }

    println!("\n→ Select files to commit (↑/↓ navigate, Space to toggle, Enter to confirm)\n");
    let mut selector = tui::FileSelector::new(files.clone());
    let selected_indices = selector.run()?;

    if selected_indices.is_empty() {
        println!("\n✗ No files selected");
        return Ok(());
    }

    let selected_files: Vec<PathBuf> = selected_indices
        .iter()
        .map(|&i| files[i].path.clone())
        .collect();

    println!("\n✓ {} file(s) selected for commit\n", selected_files.len());
    for file in &selected_files {
        println!("  ✓ {}", file.display());
    }

    print!("\n⚙️  Staging files...");
    std::io::Write::flush(&mut std::io::stdout())?;
    git_ctx.stage_files(&selected_files)?;
    println!(" done\n");

    print!("⚙️  Analyzing changes...");
    std::io::Write::flush(&mut std::io::stdout())?;
    let diff = git_ctx.get_diff(&selected_files)?;
    let tree = git_ctx.get_project_tree(args.tree_depth)?;

    let diff = if diff.len() > args.diff_limit {
        format!("{}...[truncated]", &diff[..args.diff_limit])
    } else {
        diff
    };
    println!(" done\n");

    print!("🤖 Generating commit message...");
    std::io::Write::flush(&mut std::io::stdout())?;
    let generated_message = ai::CopilotIntegration::generate_commit_message(&tree, &diff)?;
    println!(" done\n");

    println!("📄 Generated commit message:\n");
    println!("  {}\n", generated_message.replace('\n', "\n  "));

    println!("✏️  Opening editor for review...\n");
    let final_message = editor::EditorIntegration::edit_message(&generated_message)?;

    if final_message.is_empty() {
        println!("✗ Commit message is empty. Aborting.");
        return Ok(());
    }

    print!("📤 Creating commit...");
    std::io::Write::flush(&mut std::io::stdout())?;
    git_ctx.commit(&final_message)?;
    println!(" done\n");

    println!("✅ Commit created successfully!\n");
    println!("Message:\n  {}\n", final_message.replace('\n', "\n  "));

    Ok(())
}

