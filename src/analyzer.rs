//! Simple diff analyzer that generates a conventional commit string from a provided
//! unified diff snippet. This module implements lightweight heuristics to detect a
//! change type, scope, and a short description used as a fallback when AI is
//! unavailable.

/// Analyzer that inspects diffs and produces a conventional commit header.
pub struct DiffAnalyzer;

impl DiffAnalyzer {
    /// Generate a conventional commit header string from `diff` content.
    ///
    /// Returns a string like `feat(scope): description` or `fix: description`.
    pub fn analyze(diff: &str) -> String {
        let change_type = Self::detect_change_type(diff);
        let scope = Self::detect_scope(diff);
        let description = Self::generate_description(diff, &change_type);

        if let Some(scope) = scope {
            format!("{}({}): {}", change_type, scope, description)
        } else {
            format!("{}: {}", change_type, description)
        }
    }

    /// Heuristic to detect the change type (feat, fix, refactor, test, chore).
    ///
    /// The implementation counts added/removed lines and looks for common tokens
    /// such as `test`, `.toml`, or `unwrap()` to infer the most likely type.
    fn detect_change_type(diff: &str) -> String {
        let lines: Vec<&str> = diff.lines().collect();

        let mut added = 0;
        let mut removed = 0;
        let mut test_changes = false;
        let mut config_changes = false;

        for line in &lines {
            if line.starts_with('+') && !line.starts_with("+++") {
                added += 1;
            } else if line.starts_with('-') && !line.starts_with("---") {
                removed += 1;
            }

            if line.contains("test") || line.contains("spec") || line.contains("#[test]") {
                test_changes = true;
            }
            if line.contains("Config") || line.contains("config") || line.contains(".toml") || line.contains(".json") {
                config_changes = true;
            }
        }

        if test_changes {
            return "test".to_string();
        }

        if config_changes {
            return "chore".to_string();
        }

        if removed > added * 2 {
            return "refactor".to_string();
        }

        if added > removed * 3 {
            return "feat".to_string();
        }

        if removed > 0 && added > 0 {
            if removed > added {
                return "refactor".to_string();
            } else {
                return "fix".to_string();
            }
        }

        if added > 0 {
            return "feat".to_string();
        }

        if removed > 0 {
            return "refactor".to_string();
        }

        "chore".to_string()
    }

    /// Detect a probable scope for the change based on file path patterns.
    fn detect_scope(diff: &str) -> Option<String> {
        let file_patterns = [
            (r"src/git\.rs", "git"),
            (r"src/tui\.rs", "tui"),
            (r"src/ai\.rs", "ai"),
            (r"src/editor\.rs", "editor"),
            (r"src/analyzer\.rs", "analyzer"),
            (r"src/main\.rs", "main"),
            (r"Cargo\.toml", "deps"),
            (r"README\.md", "docs"),
            (r"\\.github/", "ci"),
        ];

        for (pattern, scope) in &file_patterns {
            if diff.contains(pattern) {
                return Some(scope.to_string());
            }
        }

        None
    }

    /// Create a short, human-friendly description for the detected change type.
    fn generate_description(diff: &str, change_type: &str) -> String {
        if change_type == "feat" {
            if diff.contains("fn ") || diff.contains("struct ") {
                return "add new functionality".to_string();
            }
            return "add new feature".to_string();
        }

        if change_type == "fix" {
            if diff.contains("Error") || diff.contains("error") || diff.contains("unwrap") {
                return "improve error handling".to_string();
            }
            return "resolve issue".to_string();
        }

        if change_type == "refactor" {
            if diff.contains("pub fn") || diff.contains("fn ") {
                return "refactor code structure".to_string();
            }
            return "improve code organization".to_string();
        }

        if change_type == "test" {
            return "add tests".to_string();
        }

        if change_type == "chore" {
            if diff.contains("Cargo.toml") {
                return "update dependencies".to_string();
            }
            if diff.contains("README") || diff.contains(".md") {
                return "update documentation".to_string();
            }
            return "maintenance update".to_string();
        }

        "update code".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_feat() {
        let diff = r#"
+pub fn new_function() {
+    println!("hello");
+}
"#;
        assert_eq!(DiffAnalyzer::detect_change_type(diff), "feat");
    }

    #[test]
    fn test_detect_fix() {
        let diff = r#"
-    unwrap()
+    .ok()?
"#;
        assert_eq!(DiffAnalyzer::detect_change_type(diff), "fix");
    }

    #[test]
    fn test_detect_refactor() {
        let diff = r#"
-    let mut x = 10;
-    x = x + 5;
-    x = x * 2;
+    let x = (10 + 5) * 2;
"#;
        assert_eq!(DiffAnalyzer::detect_change_type(diff), "refactor");
    }
}
