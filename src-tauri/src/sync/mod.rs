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
        validate(events)?;
        let bytes = serde_json::to_vec(events)?;
        check(bytes.len() <= 16777216, "LIMIT")?;
        Ok(bytes)
    }
    fn read(&self, bytes: &[u8]) -> R<Vec<SyncEnvelope>> {
        check(bytes.len() <= 16777216, "LIMIT")?;
        let events: Vec<SyncEnvelope> = serde_json::from_slice(bytes)?;
        validate(&events)?;
        Ok(events)
    }
}
fn validate(events: &[SyncEnvelope]) -> R<()> {
    let mut highest = HashMap::new();
    let mut seen = HashSet::new();

    for e in events {
        check(
            e.schema_version == 1
                && e.device_seq > 0
                && matches!(e.operation.as_str(), "create" | "update" | "delete")
                && seen.insert(e.event_id)
                && !e.event_id.is_nil()
                && !e.device_id.is_nil()
                && !e.entity_id.is_nil()
                && !e.entity_type.trim().is_empty()
                && highest
                    .insert(e.device_id, e.device_seq)
                    .is_none_or(|s| s < e.device_seq),
            "ENVELOPE",
        )?;
        let payload = serde_json::from_str::<V>(&e.payload_json)?;
        check(
            payload.is_object()
                && (e.operation != "delete"
                    || payload["deleted_at_ms"].is_i64()
                    || payload["tombstone"] == true),
            "ENVELOPE",
        )?;
    }
    Ok(())
}
impl FileCodec {
    pub fn save(&self, path: &Path, events: &[SyncEnvelope]) -> R<()> {
        use std::io::Write;
        let bytes = self.write(events)?;
        let mut file = tempfile::NamedTempFile::new_in(path.parent().ok_or(err("PATH"))?)?;
        file.write_all(&bytes)?;
        file.as_file().sync_all()?;
        file.persist_noclobber(path).map_err(|_| err("EXISTS"))?;
        Ok(())
    }
    pub fn load(&self, path: &Path) -> R<Vec<SyncEnvelope>> {
        use std::io::Read;
        application::files::checked_path(path)?;
        let mut bytes = Vec::new();
        fs::File::open(path)?
            .take(16777217)
            .read_to_end(&mut bytes)?;
        self.read(&bytes)
    }
}
