# Repository Guidelines

## Project Structure & Module Organization

This repository is a collection of Rust learning samples. Each numbered child directory is one learning topic.

- `01_basic/`: basic Rust syntax examples.
- `01_basic/basic_syntax.rs`: standalone Rust source file with inline tests.
- `LICENSE`: project license.
- `.gitignore`: excludes Rust build output such as `target/`, `debug/`, and `*.rs.bk`.

Keep new topics in numbered directories such as `02_ownership/` or `03_collections/`. Simple topics may use standalone `.rs` files; more complex topics may use Cargo projects. Choose the structure that best fits the lesson.

## Build, Test, and Development Commands

For the current standalone example:

```bash
cd 01_basic
rustc basic_syntax.rs && ./basic_syntax
```

Builds and runs the sample.

```bash
cd 01_basic
rustc --test basic_syntax.rs -o basic_syntax_test && ./basic_syntax_test
```

Compiles and runs inline `#[test]` tests.

```bash
rustfmt 01_basic/basic_syntax.rs
```

Formats the Rust file. Build commands are topic-specific: use `rustc` for standalone files and `cargo build`, `cargo test`, and `cargo fmt` from a topic directory when that topic is a Cargo project.

## Coding Style & Naming Conventions

Use standard Rust formatting via `rustfmt`. Use 4-space indentation and keep lines readable. Follow Rust naming conventions:

- Functions, modules, and variables: `snake_case`.
- Types, structs, enums, and traits: `PascalCase`.
- Constants: `SCREAMING_SNAKE_CASE`.

Because this is a learning repo, comments should explain why a feature matters. The learner knows C/C++ and Python, so add concise comparisons where they clarify ownership, borrowing, memory management, null/error handling, collections, or iteration.

## Testing Guidelines

Use Rust’s built-in test framework with `#[cfg(test)]` modules and `#[test]` functions. Name tests after the behavior being checked, for example `first_word_works` or `parse_number_rejects_invalid_input`.

Keep tests near the sample code they validate. For standalone files, use `rustc --test`. For Cargo-based topics, use `cargo test` from that topic directory.

## Commit & Pull Request Guidelines

The current history only contains `Initial commit`, so no strict convention is established. Use short, imperative commit messages, for example:

- `Add ownership examples`
- `Document basic syntax commands`
- `Fix iterator sample`

Pull requests should include a concise description, list changed lesson directories, mention how the examples were tested, and link any relevant issue. Include terminal output or screenshots only when they clarify behavior.

## Agent-Specific Instructions

Do not commit compiled binaries or generated test executables. Keep examples beginner-friendly and runnable with standard Rust tooling. Avoid large refactors when adding a new topic; preserve the numbered-topic structure and document each topic's own build/run commands when they differ.

When the learner adds inline comments that start with `Q` or `TODO`, treat them as study notes to answer in place. Prefer adding concise explanatory comments directly next to `Q` comments, and complete `TODO` items with small runnable code examples when that is clearer than prose. Preserve the learner's original question/comment, keep explanations beginner-friendly, and run `rustfmt` plus the relevant `rustc` or `cargo test` command after editing when feasible.
