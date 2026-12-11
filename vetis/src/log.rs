//! Worth to mention this module is to allow only organize log configuration, log initialization
//! should not be done by neither vetis or one of its runtime crates, but by any of is consumers
//! like front or vetis-server.
use std::{any::Any, fmt::Debug};

#[typetag::serde(tag = "dest")]
/// A trait which describes log configuration
pub trait LogConfig: Debug + Any {
    /// Sets the log level
    ///
    /// # Arguments
    ///
    /// * `value` - The log level to set
    fn log_level(&mut self, level: &str);
    /// Allow clone any type which implements
    /// LogConfig
    ///
    /// # Returns
    ///
    /// - `Box<dyn HookConfig>` - Clone of boxed log config
    fn boxed_clone(&self) -> Box<dyn LogConfig>;
}

impl Clone for Box<dyn LogConfig> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}
