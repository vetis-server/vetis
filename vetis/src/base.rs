use crate::{
    VetisCache, VetisResult,
    server::{ServerConfig, ServerState},
};
use std::future::Future;

/// Base trait for Vetis server
pub trait VetisServer {
    /// Async runtime listener type
    type RuntimeListener;
    /// Async runtime host type
    type RuntimeHost;
    /// Get server configuration
    fn config(&self) -> &ServerConfig;
    /// Return server cache
    fn cache(&self) -> Option<&dyn VetisCache>;
    /// Return mutable server cache
    fn cache_mut(&mut self) -> Option<&mut dyn VetisCache>;
    /// Return server state
    fn state(&self) -> &ServerState;
    /// Start the server
    fn start(&mut self) -> impl Future<Output = VetisResult<()>>;
    /// Stop the server
    fn stop(self) -> impl Future<Output = VetisResult<()>>;
}
