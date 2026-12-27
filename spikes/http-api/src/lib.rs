//! A local HTTP API over pneuma's thin server (`docs/spikes/http-api.md`).
//! It adds no decision logic: each route is one of the thin server's calls,
//! run by the one thread that holds the vault.

pub mod http;
pub mod routes;
pub mod serve;
