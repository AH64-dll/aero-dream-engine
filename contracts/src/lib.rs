//! Stable shared vocabulary for the local, versioned engine boundaries. No engine implementation.
use serde::{Deserialize, Serialize};
pub const CONTRACT_VERSION: u32 = 1;
pub type Tick = u64;
pub const REFERENCE_V1: &str = include_str!("../fixtures/reference.json");
pub const REFERENCE_BAD_VERSION: &str = include_str!("../fixtures/reference-bad-version.json");
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct AssetId(String);
impl AssetId {
    pub fn parse(s: &str) -> Result<Self, ErrorCode> {
        if !(1..=160).contains(&s.len())
            || s.split('.').any(|p| {
                p.is_empty()
                    || !p.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
            })
        {
            return Err(ErrorCode::InvalidId);
        }
        Ok(Self(s.to_string()))
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
impl std::fmt::Display for AssetId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl Serialize for AssetId {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AssetId {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        Self::parse(&String::deserialize(d)?)
            .map_err(|e| serde::de::Error::custom(format!("{e:?}")))
    }
}
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub struct Handle {
    pub slot: u32,
    pub generation: u32,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Player,
    Assisted,
    Author,
    Verifier,
    Privileged,
    Replay,
}
#[derive(Copy, Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidSchema,
    InvalidId,
    InvalidValue,
    StaleHandle,
    UnknownCapability,
    DuplicateProvider,
    DependencyCycle,
    MissingCapability,
    IncompatibleVersion,
    Conflict,
    Unauthorized,
    DuplicateRequest,
    OutOfOrder,
    RestartRequired,
    NotAssessed,
}
impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ErrorCode {}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reference {
    pub id: AssetId,
    pub tick: Tick,
    pub handle: Handle,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRef {
    schema: u32,
    id: String,
    tick: String,
    slot: u32,
    generation: u32,
    units: String,
    up: String,
    forward: String,
}
pub fn decode_reference(s: &str) -> Result<Reference, ErrorCode> {
    let w: WireRef = serde_json::from_str(s).map_err(|_| ErrorCode::InvalidSchema)?;
    if w.schema != CONTRACT_VERSION {
        return Err(ErrorCode::InvalidSchema);
    }
    if w.units != "m" || w.up != "Y" || w.forward != "-Z" || w.generation == 0 {
        return Err(ErrorCode::InvalidValue);
    }
    let tick = w.tick.parse::<u64>().map_err(|_| ErrorCode::InvalidValue)?;
    if tick.to_string() != w.tick {
        return Err(ErrorCode::InvalidValue);
    }
    Ok(Reference {
        id: AssetId::parse(&w.id)?,
        tick,
        handle: Handle {
            slot: w.slot,
            generation: w.generation,
        },
    })
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    pub request: String,
    pub session: String,
    pub base: u64,
    pub revision: u64,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ErrorReceipt {
    pub code: ErrorCode,
    pub source: String,
    pub field: String,
    pub expected: String,
    pub received: String,
    pub retained: u64,
    pub next_action: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Capability {
    pub id: AssetId,
    pub version: u32,
}
pub fn g0_probe() -> Result<(), String> {
    let r = decode_reference(REFERENCE_V1).map_err(|e| e.to_string())?;
    if r.tick != 9007199254740993
        || r.id.as_str() != "lobby.valve"
        || decode_reference(REFERENCE_BAD_VERSION) != Err(ErrorCode::InvalidSchema)
    {
        return Err("canonical reference incompatible".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reference_guard() {
        g0_probe().unwrap();
        for id in ["", "a/b", "..", "1..2", "a A"] {
            assert!(AssetId::parse(id).is_err())
        }
        assert!(decode_reference(&REFERENCE_V1.replace("9007199254740993", "01")).is_err());
        assert!(decode_reference(&REFERENCE_V1.replace("-Z", "+Z")).is_err())
    }
}
