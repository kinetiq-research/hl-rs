// `exchange::responses` is plain serde types and builds without the `client`
// feature, so a caller that sends requests some other way (a signer that owns its
// own TLS) can parse `/exchange` answers with the same types. Everything that does
// HTTP stays behind `client`.
#[cfg(feature = "client")]
pub mod info;

#[cfg(feature = "ws")]
pub mod ws;

pub mod exchange;
#[cfg(feature = "client")]
pub use exchange::ExchangeClient;
