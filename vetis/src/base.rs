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
    /// Returns server configuration
    fn config(&self) -> &ServerConfig;
    /// Returns mutable server configuration
    fn config_mut(&mut self) -> &mut ServerConfig;
    /// Returns server cache
    fn cache(&self) -> Option<&dyn VetisCache>;
    /// Returns mutable server cache
    fn cache_mut(&mut self) -> Option<&mut dyn VetisCache>;
    /// Returns server state
    fn state(&self) -> &ServerState;
    /// Start the server
    fn start(&mut self) -> impl Future<Output = VetisResult<()>>;
    /// Stop the server
    fn stop(self) -> impl Future<Output = VetisResult<()>>;
}
