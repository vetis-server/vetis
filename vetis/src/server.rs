use crate::{cache::CacheConfig, errors::ConfigError, host::HostConfig, log::LogConfig};
use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
/// Define server state
pub enum ServerState {
    /// Server is starting
    Starting,
    /// Server is running
    Running,
    /// Server is going to shutdown
    ShuttingDown,
    #[default]
    /// Server stopped
    Stopped,
}

/// Builder for creating `ServerConfig` instances.
///
/// Provides a fluent API for configuring the overall server,
/// including multiple hosts for different ports and protocols.
///
/// # Examples
///
/// ```rust,ignore
/// use vetis::{server::ServerConfig};
/// use http::Version;
///
/// let config = ServerConfig::builder()
///     .host(some_host)?
///     .build();
/// ```
pub struct ServerConfigBuilder {
    hosts: Vec<HostConfig>,
    log: Option<Box<dyn LogConfig>>,
    cache: Option<Box<dyn CacheConfig>>,
}

impl ServerConfigBuilder {
    /// Log instance
    ///
    /// # Arguments
    ///
    /// - `log` - Enable log if set to true
    pub fn log<L>(mut self, log: L) -> Self
    where
        L: LogConfig + 'static,
    {
        self.log = Some(Box::new(log));
        self
    }

    /// Cache instance
    ///
    /// # Arguments
    ///
    /// - `cache` - Cache configuration
    pub fn cache<C>(mut self, cache_config: C) -> Self
    where
        C: CacheConfig + 'static,
    {
        self.cache = Some(Box::new(cache_config));
        self
    }

    /// Adds a host configuration to the server.
    ///
    /// Multiple host can be added to serve different domains.
    /// It is not mandatory add a host here, you can still add
    /// hosts while building Vetis using its builder.
    pub fn add_host(mut self, host: HostConfig) -> Self {
        self.hosts
            .push(host);
        self
    }

    /// Creates the `ServerConfig` with the configured listeners.
    ///
    /// # Errors
    ///
    /// * Return an error if worker count is below 1 or logger queue size is too small.
    pub fn build(self) -> Result<ServerConfig, ConfigError> {
        Ok(ServerConfig { hosts: self.hosts, log: self.log, cache: self.cache })
    }
}

/// Global server configuration.
///
/// Contains all the hosts that the server should use to accept
/// incoming connections. Each host can have different settings
/// for port, protocol, and interface.
///
/// # Examples
///
/// ```rust,no_run
/// use vetis::{host::HostConfig, server::ServerConfig};
///
/// fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let config = ServerConfig::builder()
///         .add_host(HostConfig::builder().hostname("example.com").build()?)
///         .add_host(HostConfig::builder().hostname("sample.com").build()?)
///         .build()?;
///
///     println!("Server has {} hosts", config.hosts().len());
///     Ok(())
/// }
/// ```
#[derive(Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct ServerConfig {
    hosts: Vec<HostConfig>,
    log: Option<Box<dyn LogConfig>>,
    cache: Option<Box<dyn CacheConfig>>,
}

impl ServerConfig {
    /// Creates a new `ServerConfigBuilder` with no hosts.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// use vetis::{host::HostConfig, server::ServerConfig};
    ///
    /// fn main() -> Result<(), Box<dyn std::error::Error>> {
    ///     let host_config = HostConfig::builder().hostname("example.com").build()?;
    ///     let server_config = ServerConfig::builder()
    ///         .add_host(host_config)
    ///         .build()?;
    ///     Ok(())
    /// }
    /// ```
    pub fn builder() -> ServerConfigBuilder {
        ServerConfigBuilder { hosts: vec![], log: None, cache: None }
    }

    /// Returns a reference to all configured hosts.
    pub fn hosts(&self) -> &Vec<HostConfig> {
        &self.hosts
    }

    /// Returns a mutable reference to all configured hosts.
    pub fn hosts_mut(&mut self) -> &mut Vec<HostConfig> {
        &mut self.hosts
    }

    /// Returns log configuration if set.
    pub fn log(&self) -> Option<&dyn LogConfig> {
        self.log
            .as_ref()
            .map(|l| l.as_ref())
    }

    /// Returns mutable log configuration if set.
    pub fn log_mut(&mut self) -> Option<&mut dyn LogConfig> {
        self.log
            .as_mut()
            .map(|l| l.as_mut() as _)
    }

    /// Returns mutable cache configuration if set.
    pub fn cache(&self) -> Option<&dyn CacheConfig> {
        self.cache
            .as_ref()
            .map(|c| c.as_ref())
    }

    /// Returns mutable cache configuration if set.
    pub fn cache_mut(&mut self) -> Option<&mut dyn CacheConfig> {
        self.cache
            .as_mut()
            .map(|c| c.as_mut() as _)
    }
}
