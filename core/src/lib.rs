// src/lib.rs

// Declaramos los submódulos
mod models;
mod ssh_client;

// Inicializa las macros de UniFFI
uniffi::setup_scaffolding!();

// Exportamos públicamente el contenido de los módulos para que UniFFI los procese
pub use models::*;
pub use ssh_client::*;
