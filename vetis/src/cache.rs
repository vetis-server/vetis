//! Worth to mention this module is to allow organize cache configuration only, chache initialization
//! should not be done by neither vetis or one of its runtime crates, but by any of its consumers like
//! front or vetis-server.
use crate::{Request, Response, VetisCache, VetisFutureResult, matcher::MatcherConfig};
use cel::Context;
use std::fmt::Debug;

#[typetag::serde(tag = "provider")]
/// A trait which describe Hook configuration
pub trait CacheConfig: Debug {
    /// Returns a matcher
    fn matcher(&self) -> Option<&dyn MatcherConfig>;
    /// Allow clone any type which implements CacheConfig
    fn boxed_clone(&self) -> Box<dyn CacheConfig>;

    /// Create cache out of this configuration
    fn boxed_cache(&self) -> Box<dyn VetisCache>;
}

impl Clone for Box<dyn CacheConfig> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}

#[typetag::serde(tag = "engine")]
/// A trait which describe Hook configuration
pub trait L1CacheBackendConfig: Debug {
    /// Allow clone any type which implements L1CacheBackendConfig
    fn boxed_clone(&self) -> Box<dyn L1CacheBackendConfig>;
}

impl Clone for Box<dyn L1CacheBackendConfig> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}

#[typetag::serde(tag = "engine")]
/// A trait which describe Hook configuration
pub trait L2CacheBackendConfig: Debug {
    /// Allow clone any type which implements L2CacheBackendConfig
    fn boxed_clone(&self) -> Box<dyn L2CacheBackendConfig>;
}

impl Clone for Box<dyn L2CacheBackendConfig> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}

/// A trait which allow pluggable cache solutions
pub trait Cache {
    /// Initialize a cache
    fn init<'a>(&'a mut self) -> VetisFutureResult<'a, ()>;
    /// Check if there's a match within this uri
    ///
    /// This method requires a CEL context to be provided,
    /// this Context is created at very begining of host
    /// route method.
    fn has_matches(&self, context: &Context) -> bool;
    /// Allow lookup if there's a response for a request
    ///
    /// Critical for short-circuit request lifecycle for a small
    /// period of time.
    fn lookup<'a>(&'a self, request: &'a Request) -> VetisFutureResult<'a, Option<Response>>;

    /// Store a response on cache
    fn store<'a>(
        &'a self,
        request: &'a Request,
        response: Response,
    ) -> VetisFutureResult<'a, Response>;
}

/// Converter trait from L1CacheBackendConfig to an external l1 cache backend
pub trait ToL1CacheBackend
where
    Self: L1CacheBackendConfig,
{
    /// Target L1 Backend
    type L1CacheBackend;

    /// Takes an L1CacheBackendConfig and convert to an external l1 cache backend
    fn to_l1_backend<'a>(&'a self) -> VetisFutureResult<'a, Self::L1CacheBackend>;
}

/// Converter trait from L2CacheBackendConfig to an external l2 cache backend
pub trait ToL2CacheBackend
where
    Self: L2CacheBackendConfig,
{
    /// Target L2 Backend
    type L2CacheBackend;

    /// Takes an L2CacheBackendConfig and convert to an external l2 cache backend
    fn to_l2_backend<'a>(&'a self) -> VetisFutureResult<'a, Self::L2CacheBackend>;
}
