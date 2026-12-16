use super::*;
#[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct SyncEnvelope {
    pub event_id: Uuid,
    pub device_id: Uuid,
    pub device_seq: u64,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub operation: String,
    pub base_revision: u64,
    pub payload_json: String,
    pub created_at_ms: i64,
    pub schema_version: u32,
}
pub trait SyncTransport {
    fn write(&self, events: &[SyncEnvelope]) -> R<Vec<u8>>;
    fn read(&self, bytes: &[u8]) -> R<Vec<SyncEnvelope>>;
}
pub struct FileCodec;
impl SyncTransport for FileCodec {
    fn write(&self, events: &[SyncEnvelope]) -> R<Vec<u8>> {
        Ok(serde_json::to_vec(events)?)
    }
    fn read(&self, bytes: &[u8]) -> R<Vec<SyncEnvelope>> {
        check(bytes.len() <= 16777216, "LIMIT")?;
        let events: Vec<SyncEnvelope> = serde_json::from_slice(bytes)?;
        let mut seen = HashSet::new();
        let mut seq = HashSet::new();
        for e in &events {
            check(
                e.schema_version == 1
                    && e.device_seq > 0
                    && matches!(e.operation.as_str(), "create" | "update" | "delete")
                    && seen.insert(e.event_id)
                    && seq.insert((e.device_id, e.device_seq)),
                "ENVELOPE",
            )?;
            serde_json::from_str::<V>(&e.payload_json)?;
        }
        Ok(events)
    }
}
