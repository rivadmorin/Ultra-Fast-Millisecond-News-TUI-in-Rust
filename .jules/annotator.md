## 09-08-2024 - Initializing Annotator Journal
**Discovery:** Codebase requires documentation for key data models and async operations in core modules like `scraper.rs`, `db.rs`, `weather.rs`, and `rss_parser.rs`. Rust documentation standard requires using `///` for struct/method doc blocks and `//` for inline logic.
**Analysis:** Standard block documentation is necessary to ensure the maintainability of complex structs, data structures and state machines for future updates.
**Action:** Always verify logic boundaries before annotating `///` documentation blocks above functions/structs. Ensure `cargo doc` compatibility.

## 10-08-2026 - SQLite WAL and FTS Trigger Documentation
**Discovery:** The `Db` struct extensively uses PRAGMA WAL mode configurations and complex FTS5 trigger synchronizations inside `db.rs`.
**Analysis:** These lower-level SQL operations are critical for maintaining non-blocking UI behavior but can be difficult for future developers to decipher without inline comments explaining the *why*.
**Action:** When working on raw SQL string executions (such as pragmas or triggers), always ensure that line-by-line `//` comments are added explaining the business logic or execution intent before the `execute` call.
