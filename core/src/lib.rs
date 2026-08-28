// src/lib.rs
mod models;
mod ssh_client;
mod auth;
mod shell;
mod tunnel;
mod metrics;
mod screen; // <- Nuevo módulo para Fase 4
pub mod supabase;

uniffi::setup_scaffolding!();

pub use models::*;
pub use ssh_client::*;
pub use auth::*;
pub use shell::*;
pub use tunnel::*;
pub use metrics::*;
pub use screen::*;  // <- Exportado para UniFFI
