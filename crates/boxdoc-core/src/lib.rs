//! Core logic for boxdoc: no UI and no container-engine client, so everything
//! here can be unit-tested without Docker.
//!
//! - [`sample`]: the data model (one point-in-time measurement of a container).
//! - [`cgroup`]: reads cgroup v2 files (`memory.events`, PSI, `cpu.stat`).
//! - [`rules`]: turns a window of samples into plain-English findings.
//! - [`exit`]: explains why a container stopped.
//! - [`store`]: SQLite storage for recorded crashes.
//! - [`report`]: Markdown post-mortems.

pub mod cgroup;
pub mod exit;
pub mod report;
pub mod rules;
pub mod sample;
pub mod store;

/// Version of the `boxdoc check --json` output. Bump it, and note the change
/// in CHANGELOG.md, whenever the JSON changes shape. Independent of
/// [`DB_SCHEMA_VERSION`]: a database migration must not break JSON consumers.
pub const JSON_SCHEMA_VERSION: u32 = 1;

/// Version of the crash database schema, stored in SQLite's `user_version`.
/// Bump it when the tables change, and add a migration in [`store`].
pub const DB_SCHEMA_VERSION: u32 = 1;

/// Old name from when one number versioned both the JSON and the database.
#[deprecated(since = "0.1.4", note = "use JSON_SCHEMA_VERSION or DB_SCHEMA_VERSION")]
pub const SCHEMA_VERSION: u32 = JSON_SCHEMA_VERSION;
