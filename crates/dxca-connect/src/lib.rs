//! I/O engines (plan §1). Landed in M2: the WSJT-X UDP source listener,
//! the UDP broadcaster (cluster / wsjtx / passthrough formats, v1.8.3
//! counter semantics), and the built-in telnet cluster server (1.x
//! parity: banner + fan-out, no login — Meridian's login-capable server
//! comes with per-user feeds, plan §5 phase 2).
//!
//! M3 added `dxcluster`: the DX-cluster telnet **client** lifted from
//! `meridian-core/src/dxcluster/` with the v1.8.x honest-status graft
//! (password auth, proven-live tracking, fixed backoff schedule reset only
//! on proof, auth/silence watchdog, Telnet IAC stripping).
//!
//! M4 added `clublog` (log + cty.xml download) and `telegram` (bot-API
//! notifier); M5 added `lotw` (users-list download + lookup). `update`
//! reads GitHub's latest-release record for the release check.
//!
//! Lift rules (plan §6): lifted meridian code stays diff-minimal with
//! `// DXCA:` divergence markers. This crate never imports axum, SQLite,
//! or auth.

pub mod broadcast;
pub mod clublog;
pub mod dxcluster;
pub mod fcc;
pub mod flex;
mod http_error;
pub mod iota;
pub mod lotw;
pub mod lotwreport;
pub mod mqtt;
pub mod tci;
pub mod telegram;
pub mod telnet;
pub mod update;
pub mod wsjtx_udp;
