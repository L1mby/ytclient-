pub mod api;
pub mod config;
pub mod ffi;
pub mod playlist;
pub mod proxy;
pub mod strategy;

// Единая точка входа FFI: макрос генерирует scaffolding для всех #[uniffi::export].
uniffi::setup_scaffolding!();

pub use api::PipedClient;
pub use config::ProxyConfig;
pub use proxy::ProxyManager;
pub use strategy::{DesyncMode, StrategyProfile};
