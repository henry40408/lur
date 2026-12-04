//! `lur` — a sandboxed Lua (Luau) script runtime.
//!
//! This crate exposes the shared core used by both execution modes (one-shot
//! and server). The binary in `main.rs` is a thin CLI on top of it.

mod async_call;
pub mod capabilities;
mod client_io;
pub mod color;
pub mod config;
mod coroutine_cap;
pub mod diagnostics;
pub mod docs;
mod host_memory;
pub mod policy;
pub mod runtime;
pub mod serve;
pub mod stdin;
pub mod units;
