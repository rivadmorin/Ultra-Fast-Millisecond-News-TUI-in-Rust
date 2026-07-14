## 2024-05-18 - Adding Environment News Sources
**Feature Expansion Gap:** Need to add 200 verified active RSS feed sources for the "Environment" topic, with a 50/50 mix of global and Indonesian sources.
**Integration Obstacle:** The codebase hardcodes categories and feed generations in `src/sources.rs`. We must extend `get_sources` and `get_categories` manually.
**Modular Design Strategy:** Created a python script to dynamically check RSS feeds in parallel (both direct RSS and Google News search queries) before modifying `src/sources.rs` to guarantee that all injected feeds respond with a 200 OK. Modified `get_sources` to include our verified direct feeds and google search keyword feeds. Also updated `get_categories` to include "Environment".
## 2024-10-27 - Static feed population for large datasets
**Feature Expansion Gap:** Adding 200 hardcoded news feeds specifically for a single category to complement dynamic feed generation without causing side effects.
**Integration Obstacle:** Injecting hundreds of `FeedSource` structs containing `&'static str` fields. Using dynamic `.to_string().into_boxed_str()` via `Box::leak` at runtime for static literal strings introduces memory leaks because it executes on every function invocation.
**Modular Design Strategy:** Isolated all 200 feeds into static `sources.push` instructions at the end of the `get_sources` method. Used strict static literal mapping (avoiding runtime `Box::leak` allocations for `&'static str` literals entirely). Ensuring edits are constrained strictly to the instructed file by rejecting multi-file formatting passes during pre-commit.
## 2024-05-18 - Expanding Legal News Sources
**Feature Expansion Gap:** Added 200 verified active RSS feed sources for the topic: Legal, including law enforcement, courts, legal issues, regulations, and justice, with a 50/50 mix of Indonesian and global sources.
**Integration Obstacle:** The feed URLs needed to be dynamically tested to ensure they return HTTP 200 before being added to `src/sources.rs`. We successfully verified global direct feeds, Indonesian direct feeds, and generated search feeds using Google News. Also `Box::leak` must be applied properly for dynamic Strings but literals just need `&static str`.
**Modular Design Strategy:** Appended a verified list of ~200 feeds mapped to the `"Legal"` category directly to the `sources.push` vector inside `src/sources.rs`, leveraging existing Google News URL formatting rules and verifying them via Python `urllib`.
## 2024-05-24 - Avoid clippy --fix side-effects
**Feature Expansion Gap:** Adding verified external RSS sources to a hardcoded list in a Rust CLI application.
**Integration Obstacle:** The project runs an unstable rust version or lacks `#![feature(let_chains)]`. Running `cargo clippy --fix` globally refactored nested `if let` statements into `let_chains` syntax in files outside of my scope, breaking compilation and violating boundary rules.
**Modular Design Strategy:** Isolated the verified feed source list inside `src/sources.rs`. Used `git checkout` to discard out-of-scope clippy fixes to ensure only the target file was updated, preserving build integrity while fulfilling the exact requirement.
## 2024-05-24 - Modular Source Expansion
**Feature Expansion Gap:** Adding 200 active RSS feeds for Science category.
**Integration Obstacle:** Ensuring feeds are verified and categorized appropriately without cluttering the main loop.
**Modular Design Strategy:** Used dynamic generation for Google News RSS via keywords while statically appending verified direct URLs into the central `sources.rs` vector.
## 2025-02-20 - Adding Feeds Dynamically
**Feature Expansion Gap:** Add 200 Geopolitics feeds.
**Integration Obstacle:** The feed URLs needed to be manually verified with HTTP requests to ensure they are active before they could be safely integrated into the in-memory array (`src/sources.rs`).
**Modular Design Strategy:** Kept logic isolated by appending new definitions under the existing `"Geopolitics"` category in the `get_sources` method of `src/sources.rs` avoiding any schema or runtime architecture changes.
