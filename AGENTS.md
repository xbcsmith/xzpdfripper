# AGENTS.md - AI Agent Development Guidelines

**CRITICAL**: This file contains mandatory rules for AI agents working on
pipeline-doc-scanner. Non-compliance will result in rejected code.

---

## Quick Reference

### Before Starting Any Task

**Verify tools are installed:**

```bash
rustup component add clippy rustfmt
```

**All commands MUST pass before claiming task complete:**

```bash
cargo fmt --all
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

---

## Critical Rules

### Rule 1: File Extensions

- Use `.yaml` for ALL YAML files (NOT `.yml`)
- Use `.md` for ALL Markdown files
- Use `.rs` for ALL Rust files

### Rule 2: Markdown File Naming

- Use `lowercase_with_underscores.md`
- Exception: `README.md` is the ONLY uppercase filename allowed

### Rule 3: No Emojis

- No emojis in code, documentation, or commit messages
- Exception: This AGENTS.md file uses emojis as visual markers

### Rule 4: Dependency Management

- Use `cargo add` for ALL new dependencies
- NEVER manually edit Cargo.toml dependency versions

```bash
cargo add serde --features derive
cargo add tokio --features full
```

### Rule 5: Code Quality Gates

All four commands MUST pass:

```bash
cargo fmt --all
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

### Rule 6: Documentation is Mandatory

- Update `docs/explanation/implementations.md` for EVERY code change
- Add `///` doc comments to ALL public items with examples
- Include: Overview, Components, Implementation Details, Testing, Examples

### Rule 7: Documentation File Location

**CRITICAL**: ALL documentation files MUST be placed in `docs/` subdirectories

- **NEVER** create `.md` files in the repository root
- **NEVER** create phase summaries, completion reports, or validation checklists
- **NEVER** create documentation unless explicitly requested by user
- **ALWAYS** update `docs/explanation/implementations.md` to track code changes

**Root-level files (ONLY these are allowed):**

- `README.md` - Project overview (user maintains)
- `AGENTS.md` - This file (AI agent guidelines)
- `PLAN.md` - Planning agent instructions (user maintains)
- `LICENSE` - License file
- `CHANGELOG.md` - Version history

**FORBIDDEN documentation patterns:**

- ❌ Creating `phase[n]_summary.md` files
- ❌ Creating `phase[n]_validation.md` files
- ❌ Creating `*_completion_report.md` files
- ❌ Creating `*_executive_summary.md` files
- ❌ Creating ANY documentation in repository root
- ❌ Creating documentation without explicit user request

**REQUIRED pattern:**

- ✅ Update `docs/explanation/implementations.md` with implementation details
- ✅ Update existing user-facing documentation when features change
- ✅ Add new documentation ONLY when user explicitly requests it

### Rule 8: Implementation Tracking

**MANDATORY**: Track ALL code changes in `docs/explanation/implementations.md`

Format for implementation entries:

```markdown
## [Feature Name] - [Date]

**Files Changed:**

- `path/to/file1.rs` - Brief description of changes
- `path/to/file2.rs` - Brief description of changes

**Summary:** One-paragraph summary of what was implemented

**Testing:** Brief note on tests added/modified
```

**DO NOT create separate summary/report files** - use implementations.md

### Rule 9: Markdown Formatting

**MANDATORY**: All Markdown files must pass linting and formatting checks:

```bash
markdownlint --fix --config .markdownlint.json "${FILE}"
prettier --write --parser markdown --prose-wrap always "${FILE}"
```

**YOU MUST:**

- Run both tools after creating or modifying any `.md` file
- Ensure all fenced code blocks have language specified (e.g., ` ```rust `)
- Keep lines under 80 characters (code blocks and tables exempt)
- Use `prose-wrap: always` for consistent line breaking
- Verify no violations with: `markdownlint --config .markdownlint.json`

**NEVER:**

- Commit markdown files that fail linting
- Use ` ``` ` without a language identifier for code blocks
- Write lines over 80 characters in prose sections
- Skip markdown formatting as a "minor" edit

**Example workflow:**

```bash
# Edit markdown file
vim docs/explanation/implementations.md

# Format and fix
markdownlint --fix --config .markdownlint.json docs/explanation/implementations.md
prettier --write --parser markdown --prose-wrap always docs/explanation/implementations.md

# Verify
markdownlint --config .markdownlint.json docs/explanation/implementations.md
```

### Rule 10: Code Block Language Types

**MANDATORY**: ALL fenced code blocks in documentation MUST have a language type
specified, including plain text output.

**Supported Language Types:**

- `bash` - Shell scripts and bash commands
- `rust` - Rust code
- `yaml` - YAML configuration files
- `json` - JSON data
- `markdown` - Markdown files
- `text` - Plain text output (console output, error messages, file contents)
- `toml` - TOML configuration files
- Language-specific: `python`, `javascript`, `typescript`, `go`, `java`, `sql`,
  etc.

**YOU MUST:**

- Use ` ```text ` for plain text output, logs, and command results
- Use ` ```bash ` for shell commands and scripts
- Specify the language for EVERY code block, no exceptions
- Review all code blocks before committing documentation

**NEVER:**

- Use bare ` ``` ` without a language identifier
- Use ` ```plaintext ` - use ` ```text ` instead
- Leave any code block untyped

**Examples:**

```bash
cargo test --all-features
```

```text
running 42 tests

test result: ok. 42 passed; 0 failed; 0 ignored
```

```rust
fn main() {
    println!("Hello, world!");
}
```

---

## Project Overview

### Identity

- **Name**: pipeline-doc-scanner
- **Type**: CLI tool for automated documentation generation
- **Purpose**: Clone git repositories, scan code, generate/enhance documentation
  using AI, commit changes, and create pull requests
- **Language**: Rust (latest stable)

### Architecture (Subcommand Design)

pipeline-doc-scanner uses a subcommand-based CLI that decomposes the pipeline
into composable stages:

- `run` - Execute the full pipeline (default, backward compatible)
- `pull` - Clone repository to workspace
- `scan` - Analyze repository structure and languages
- `generate` - Execute AI-powered documentation generation
- `pr` - Commit, push, and create pull request
- `workspace` - Manage workspace state (list, show, clean)
- `config` - Configuration management

Each subcommand can be run independently, enabling incremental execution and
debugging.

### Module Structure

```text
src/
├── main.rs                    # Entry point & subcommand routing
├── lib.rs                     # Library root
├── error.rs                   # Error types
│
├── cli/                       # CLI layer
│   ├── mod.rs
│   ├── args.rs                # Global CLI arguments
│   ├── commands.rs            # Commands enum (subcommands)
│   └── commands/              # Subcommand argument structs
│       ├── mod.rs
│       ├── run.rs
│       ├── pull.rs
│       ├── scan.rs
│       ├── generate.rs
│       ├── pr.rs
│       └── workspace.rs
│
├── workspace/                 # Workspace state management
│   ├── mod.rs
│   ├── state.rs               # WorkspaceState, WorkspaceStage
│   └── operations.rs          # create, load, save, clean operations
│
├── config/                    # Configuration management
│   ├── mod.rs
│   ├── loader.rs              # Load from files/env/CLI
│   └── merge.rs               # Merge multiple config sources
│
├── git/                       # Git operations
│   ├── mod.rs
│   ├── clone.rs               # Clone repository
│   ├── branch.rs              # Create/manage branches
│   ├── commit.rs              # Commit changes
│   └── pr.rs                  # Create GitHub PR
│
├── scanner/                   # Repository scanning
│   ├── mod.rs
│   ├── structure.rs           # Directory structure analysis
│   ├── language.rs            # Language detection
│   ├── framework.rs           # Framework detection
│   ├── existing_docs.rs       # Index existing docs
│   ├── gitignore.rs           # Parse .gitignore files
│   └── output.rs              # Scan result serialization
│
├── providers/                 # AI provider abstraction
│   ├── mod.rs
│   ├── base.rs                # Provider trait
│   ├── openai.rs
│   ├── anthropic.rs
│   ├── copilot.rs
│   ├── ollama.rs
│   └── factory.rs
│
├── analyzer/                  # Documentation analyzer
│   ├── mod.rs
│   └── analyzer.rs            # AI-powered analysis
│
├── generator/                 # Documentation generator
│   ├── mod.rs
│   ├── generator.rs           # AI-powered generation
│   ├── templates.rs           # Diataxis templates
│   └── formatter.rs           # Markdown formatting
│
├── pipeline/                  # Pipeline execution
│   ├── mod.rs
│   ├── executor.rs            # Full pipeline orchestration
│   └── commands/              # Subcommand execution logic
│       ├── mod.rs
│       ├── run.rs
│       ├── pull.rs
│       ├── scan.rs
│       ├── generate.rs
│       ├── pr.rs
│       └── workspace.rs
│
└── auth/                      # Authentication
    ├── mod.rs
    ├── github.rs
    ├── provider.rs
    └── keychain.rs
```

### Workspace State

Workspaces persist state between subcommand invocations:

**Location:** `~/.cache/pipeline-doc-scanner/workspaces/{repo_hash}/`

**State File:** `.pipeline-doc-scanner-state.json` (JSON format)

**Stages:**

1. `Pulled` - Repository cloned, branch created
2. `Scanned` - Repository analyzed, scan results cached
3. `Generated` - Documentation created
4. `Committed` - Changes committed
5. `Pushed` - Branch pushed to remote
6. `PrCreated` - Pull request created

**Cleanup Policy:** Explicit via `--cleanup` flag on `pr` command or
`workspace clean`

### Architecture Principles

**YOU MUST:**

- Use trait-based abstraction for AI providers
- Support configuration merging: CLI > env > repo config > user config >
  defaults
- NEVER commit to default branch - always require explicit target branch
- Respect existing documentation (enhance, never replace)
- Store credentials securely in system keychain
- Format generated docs according to Diataxis framework
- Ensure each subcommand is idempotent

**NEVER:**

- Store API keys in plain text
- Delete or replace existing documentation
- Hardcode provider-specific logic outside provider modules

### Configuration Merging Priority

1. **CLI Arguments** - Explicit flags override everything
2. **Environment Variables** - `DOCSCAN_*` prefixed
3. **Repository Config** - `.pipeline-doc-scanner.yaml` in target repo
4. **User Config** - `~/.config/pipeline-doc-scanner/config.yaml`
5. **Defaults** - Embedded default values

### Component Boundaries

**Allowed dependencies:**

- `main.rs` orchestrates subcommands, calls all modules
- `cli/` parses arguments, delegates to `pipeline/commands/`
- `pipeline/commands/` executes subcommand logic, calls other modules
- `workspace/` manages state, independent except for error types
- `git/` can call `auth/` for credentials
- `scanner/` is independent (no component dependencies)
- `analyzer/` can call `providers/`, `scanner/`
- `generator/` can call `providers/`, `scanner/`
- `providers/` can call `auth/`, `config/`

**Forbidden:**

- `providers/` NEVER imports from `git/`, `scanner/`, `analyzer/`, or
  `generator/`
- `scanner/` NEVER imports from any other component
- No circular dependencies between modules

---

## Rust Coding Standards

### Error Handling

**YOU MUST:**

- Use `Result<T, E>` for ALL recoverable errors
- Use `?` operator for error propagation
- Use `thiserror` for custom error types

**NEVER:**

- Use `unwrap()` without justification
- Use `expect()` without descriptive message
- Ignore errors with `let _ =`

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Failed to read config file: {0}")]
    ReadError(String),
    #[error("Invalid YAML syntax: {0}")]
    ParseError(String),
}

pub fn load_config(path: &str) -> Result<Config, ConfigError> {
    let contents = std::fs::read_to_string(path)
        .map_err(|e| ConfigError::ReadError(e.to_string()))?;
    let config: Config = serde_yaml::from_str(&contents)
        .map_err(|e| ConfigError::ParseError(e.to_string()))?;
    Ok(config)
}
```

### Testing Standards

**YOU MUST:**

- Write tests for ALL public functions
- Test success, failure, and edge cases
- Achieve >80% code coverage
- Use descriptive names: `test_{function}_{condition}_{expected}`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_config_with_valid_yaml_returns_config() {
        let yaml = "key: value";
        let result = parse_config(yaml);
        assert!(result.is_ok());
    }

    #[test]
    fn test_parse_config_with_invalid_yaml_returns_error() {
        let yaml = "invalid: : yaml";
        let result = parse_config(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_config_with_empty_string_returns_error() {
        let result = parse_config("");
        assert!(result.is_err());
    }
}
```

### Doc Comments

ALL public items must have doc comments:

````rust
/// Scans a repository and returns analysis results
///
/// # Arguments
///
/// * `repo_path` - Path to the cloned repository
/// * `config` - Scanner configuration
///
/// # Returns
///
/// Returns `ScanResult` containing structure, languages, and frameworks
///
/// # Errors
///
/// Returns `ScanError` if repository cannot be read
///
/// # Examples
///
/// ```
/// use docscan::scanner::scan_repository;
///
/// let result = scan_repository("./repo", &config)?;
/// println!("Languages: {:?}", result.languages);
/// ```
pub fn scan_repository(repo_path: &Path, config: &ScanConfig) -> Result<ScanResult, ScanError> {
    // Implementation
}
````

---

## Documentation Organization (Diataxis Framework)

| Category            | Purpose                   | Example                                        |
| ------------------- | ------------------------- | ---------------------------------------------- |
| `docs/tutorials/`   | Learning-oriented lessons | `getting_started.md`                           |
| `docs/how-to/`      | Task-oriented guides      | `use_subcommands.md`                           |
| `docs/explanation/` | Conceptual discussion     | `architecture.md`, `workspace_architecture.md` |
| `docs/reference/`   | Technical specifications  | `subcommand_reference.md`                      |

**Default for AI agents:**

- Update `docs/explanation/implementations.md` for ALL code changes
- Update existing documentation when features change
- DO NOT create new documentation files without explicit user request

---

## Git Conventions

**DO NOT RUN GIT COMMANDS** - User handles all git interactions

### Branch Naming

Format: `pr-<jira_issue>` (lowercase)

### Commit Messages

Format: `<type>(<scope>): <description> (<JIRA_ISSUE>)`

Types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `chore`

```text
feat(cli): add pull subcommand (CPIPE-1234)
fix(scanner): handle empty directories (CPIPE-5678)
```

---

## Validation Checklist

Before claiming task complete:

### Code Quality

- [ ] `cargo fmt --all` passed
- [ ] `cargo check --all-targets --all-features` passed
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passed
- [ ] `cargo test --all-features` passed with >80% coverage

### Files and Naming

- [ ] YAML files use `.yaml` extension
- [ ] Markdown files use `lowercase_with_underscores.md`
- [ ] No emojis in documentation

### Documentation

- [ ] Doc comments on all public items
- [ ] `docs/explanation/implementations.md` updated with code changes
- [ ] Existing user-facing documentation updated (if features changed)
- [ ] NO new documentation files created without user request
- [ ] NO documentation files created in repository root
- [ ] NO phase summaries, reports, or validation checklists created

### Architecture

- [ ] Component boundaries respected
- [ ] No circular dependencies
- [ ] Dependencies added with `cargo add`

---

## Emergency Procedures

### When Quality Checks Fail

```bash
# 1. Fix formatting first
cargo fmt --all

# 2. Fix compilation errors
cargo check --all-targets --all-features

# 3. Fix clippy warnings one at a time
cargo clippy --all-targets --all-features -- -D warnings

# 4. Fix failing tests
cargo test --all-features -- --nocapture

# 5. Verify all pass
cargo fmt --all && cargo check --all-targets --all-features && \
cargo clippy --all-targets --all-features -- -D warnings && \
cargo test --all-features
```

### When Tests Fail

```bash
# Run with output
cargo test -- --nocapture --test-threads=1

# Run specific test
cargo test test_name -- --nocapture

# Show backtrace
RUST_BACKTRACE=1 cargo test
```

---

## Quick Command Reference

```bash
# Quality workflow
cargo fmt --all
cargo check --all-targets --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features

# Add dependencies
cargo add serde --features derive
cargo add tokio --features full
cargo add thiserror
cargo add tempfile --dev

# Testing
cargo test                          # All tests
cargo test --lib                    # Library only
cargo test test_name                # Specific test
cargo test -- --nocapture           # Show output

# Documentation
cargo doc --open
```

---

## The Golden Workflow

1. Add dependencies with `cargo add`
2. Implement code with `///` doc comments
3. Write tests (success, failure, edge cases)
4. Run: `cargo fmt --all`
5. Run: `cargo check --all-targets --all-features`
6. Run: `cargo clippy --all-targets --all-features -- -D warnings`
7. Run: `cargo test --all-features`
8. Update `docs/explanation/implementations.md` with changes made
9. Update existing user-facing documentation if features changed
10. Verify all checklist items

**Follow this workflow and your code will be accepted.**

**DO NOT:**

- Create phase summaries or completion reports
- Create validation checklists
- Create executive summaries
- Create any documentation without explicit user request

---

_Last updated: 2024_
