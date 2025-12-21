pub mod client;
pub mod types;
pub mod service;
pub mod oauth;

#[cfg(test)]
mod tests;

pub use client::InstagramClient;
pub use types::*;
pub use service::InstagramService;

