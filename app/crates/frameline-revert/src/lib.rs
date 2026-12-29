// SPDX-License-Identifier: Apache-2.0

//! Persistent SQLite-WAL transactional revert journal, SHA-256 file backup manager,
//! drift-safe rollback engine, and crash replay for Frameline.
//!
//! Ordering invariant: every mutation writes a `PENDING` intent row and commits with
//! `PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;` BEFORE calling
//! [`frameline_core::PlatformAdapter::apply_setting`].

#![forbid(unsafe_code)]

pub mod backup;
pub mod engine;
pub mod error;
pub mod journal;

pub use backup::{BackupManager, hex_encode, sha256_bytes, sha256_file};
pub use engine::{
    RevertEngine, RevertOutcomeItem, RevertReport, SettingDiff, TransactionOutcomeItem,
    TransactionReport,
};
pub use error::RevertError;
pub use journal::{Journal, JournalEntry, JournalState};
