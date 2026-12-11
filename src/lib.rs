//! CartaColibri — a 100% local AI library. Apache-2.0 licensed, clean-room.
//!
//! * [`library`] — RAG-fetch: incremental SQLite-FTS5 index, filters, groups
//! * [`carta`]   — RAG-CARTA: summarize / extract / synthesize with citations
//! * [`grab`]    — web-grab: web pages into the library
//! * [`api`], [`server`] — the local UI

pub mod api;
pub mod api_ideas;
pub mod carta;
pub mod digest;
pub mod doctor;
pub mod extract;
pub mod feeds;
pub mod grab;
pub mod handwriting;
pub mod hwimage;
pub mod hwtext;
pub mod i18n;
pub mod import;
pub mod insight;
pub mod legatorocr;
pub mod library;
pub mod mcp;
pub mod organize;
pub mod providers;
pub mod semantic;
pub mod server;
pub mod tour;
pub mod devil;
pub mod exam;
pub mod gaps;
pub mod hands;
pub mod ladder;
pub mod lend;
pub mod locate;
pub mod night;
pub mod receipt;
pub mod standing;
pub mod trail;
pub mod xlang;
