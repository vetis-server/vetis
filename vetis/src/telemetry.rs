use std::fmt::Debug;

#[typetag::serde(tag = "dest")]
/// A trait which describe log configuration
pub trait TelemetryConfig: Debug {
    /// Allow clone any type which implements
    /// LogConfig
    fn boxed_clone(&self) -> Box<dyn TelemetryConfig>;
}

impl Clone for Box<dyn TelemetryConfig> {
    fn clone(&self) -> Self {
        self.boxed_clone()
    }
}
