pub mod cli;
pub mod config;
pub mod datadog;
pub mod error;
pub mod handlers;
pub mod pagination;
pub mod time;
pub mod utils;

mod diagnostics;

pub use config::Config;
pub use datadog::DatadogClient;
pub use error::{DatadogError, Result};

pub(crate) mod output;

mod auth;
mod lookup;
mod schema;

pub mod catalog;
pub mod query;

pub mod mcp;
