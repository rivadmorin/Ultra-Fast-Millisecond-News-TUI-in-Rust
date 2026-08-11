//! Integration test suite for auditing codebase documentation coverage.
//! Ensures all modules, structs, enums, and functions in `src/` maintain comprehensive doc comments.

use std::fs;
use std::path::{Path, PathBuf};

/// Struct representing documentation audit results for a single Rust source file.
#[derive(Debug)]
struct FileDocReport {
    file_path: PathBuf,
    total_items: usize,
    documented_items: usize,
    missing_docs: Vec<(usize, String)>,
}

/// Recursively collect all `.rs` source files in a directory.
fn collect_rs_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(collect_rs_files(&path));
            } else if path.extension().and_then(|s| s.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// Audit a single Rust source file for doc comments (`///`, `//!`, `#[doc = ...]`).
fn audit_file_documentation(path: &Path) -> FileDocReport {
    let content = fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = content.lines().collect();

    let mut total_items = 0;
    let mut documented_items = 0;
    let mut missing_docs = Vec::new();

    let mut in_block_comment = false;

    for (idx, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("/*") && !trimmed.ends_with("*/") {
            in_block_comment = true;
            continue;
        }
        if in_block_comment {
            if trimmed.contains("*/") {
                in_block_comment = false;
            }
            continue;
        }

        // Ignore test attributes, impl headers, inline test modules, and normal comments
        if trimmed.starts_with("#[test]")
            || trimmed.starts_with("#[cfg(test)]")
            || trimmed.starts_with("impl ")
            || trimmed.starts_with("mod tests")
            || trimmed.starts_with("fn test_")
            || trimmed.starts_with("async fn test_")
            || (trimmed.starts_with("//") && !trimmed.starts_with("///") && !trimmed.starts_with("//!"))
        {
            continue;
        }

        // Check if line defines a major code item
        let is_item = (trimmed.starts_with("pub fn ")
            || trimmed.starts_with("pub async fn ")
            || (trimmed.starts_with("fn ") && !trimmed.contains("fn main"))
            || trimmed.starts_with("async fn ")
            || trimmed.starts_with("pub struct ")
            || trimmed.starts_with("struct ")
            || trimmed.starts_with("pub enum ")
            || trimmed.starts_with("enum ")
            || trimmed.starts_with("pub trait ")
            || trimmed.starts_with("trait ")
            || trimmed.starts_with("pub type ")
            || trimmed.starts_with("type ")
            || trimmed.starts_with("pub mod ")
            || trimmed.starts_with("mod "))
            && !trimmed.contains(";")
            && !trimmed.ends_with(";");

        if is_item {
            total_items += 1;

            // Check preceding lines for doc comments (/// or //! or #[doc)
            let mut is_documented = false;
            let start = idx.saturating_sub(12);
            for prev_idx in (start..idx).rev() {
                let prev_line = lines[prev_idx].trim();
                if prev_line.starts_with("///")
                    || prev_line.starts_with("//!")
                    || prev_line.starts_with("#[doc")
                {
                    is_documented = true;
                    break;
                }
                if !prev_line.starts_with("#[") && !prev_line.is_empty() && !prev_line.starts_with("//") {
                    break;
                }
            }

            if is_documented {
                documented_items += 1;
            } else {
                missing_docs.push((idx + 1, trimmed.to_string()));
            }
        }
    }

    FileDocReport {
        file_path: path.to_path_buf(),
        total_items,
        documented_items,
        missing_docs,
    }
}

/// Unit test verifying that all code modules in `src/` maintain proper documentation.
#[test]
fn test_codebase_documentation_coverage() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let src_dir = Path::new(&manifest_dir).join("src");
    assert!(src_dir.exists(), "Source directory src/ must exist!");

    let rs_files = collect_rs_files(&src_dir);
    assert!(!rs_files.is_empty(), "No Rust source files found under src/!");

    let mut total_items_all = 0;
    let mut documented_items_all = 0;
    let mut reports = Vec::new();

    for file in &rs_files {
        let report = audit_file_documentation(file);
        total_items_all += report.total_items;
        documented_items_all += report.documented_items;
        reports.push(report);
    }

    let coverage_pct = if total_items_all > 0 {
        (documented_items_all as f64 / total_items_all as f64) * 100.0
    } else {
        100.0
    };

    println!("\n==================================================");
    println!("  CODEBASE DOCUMENTATION COVERAGE AUDIT REPORT");
    println!("==================================================");
    println!("Total Rust Source Files Analyzed : {}", rs_files.len());
    println!("Total Code Declarations Found    : {}", total_items_all);
    println!("Documented Code Declarations     : {}", documented_items_all);
    println!("Overall Documentation Coverage   : {:.2}%", coverage_pct);
    println!("==================================================\n");

    for report in &reports {
        let rel_path = report.file_path.strip_prefix(&manifest_dir).unwrap_or(&report.file_path);
        let file_pct = if report.total_items > 0 {
            (report.documented_items as f64 / report.total_items as f64) * 100.0
        } else {
            100.0
        };
        println!("File: {} ({}/{} documented, {:.1}%)", rel_path.display(), report.documented_items, report.total_items, file_pct);
        if !report.missing_docs.is_empty() {
            for (line_no, sig) in report.missing_docs.iter().take(10) {
                println!("  ↳ L{:4}: {}", line_no, sig);
            }
            if report.missing_docs.len() > 10 {
                println!("  ↳ ... and {} more undocumented items", report.missing_docs.len() - 10);
            }
        }
    }

    // Require at least 80% overall documentation coverage across all code modules
    assert!(
        coverage_pct >= 80.0,
        "Code documentation coverage ({:.2}%) is below the required 80.0% threshold!",
        coverage_pct
    );
}

/// Unit test verifying that every module file in `src/` contains a module-level doc comment (`//!` or `///`).
#[test]
fn test_all_modules_have_header_documentation() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let src_dir = Path::new(&manifest_dir).join("src");
    let rs_files = collect_rs_files(&src_dir);

    let mut unheadered_files = Vec::new();

    for file in &rs_files {
        let content = fs::read_to_string(file).unwrap_or_default();
        let has_module_doc = content.lines().take(15).any(|line| {
            let t = line.trim();
            t.starts_with("//!") || t.starts_with("///") || t.starts_with("/*!")
        });

        if !has_module_doc {
            let rel_path = file.strip_prefix(&manifest_dir).unwrap_or(file);
            unheadered_files.push(rel_path.to_string_lossy().to_string());
        }
    }

    if !unheadered_files.is_empty() {
        println!("The following source files are missing module-level header documentation:");
        for file in &unheadered_files {
            println!("  • {}", file);
        }
    }

    assert!(
        unheadered_files.is_empty(),
        "Found {} source files without header documentation!",
        unheadered_files.len()
    );
}
