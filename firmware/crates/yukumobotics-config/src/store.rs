//! Versioned JSON records in NVS. The caller owns the schema and the storage location.
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

const MAX_BLOB: usize = 16384;

#[derive(Deserialize, Serialize)]
struct Record<T> {
    schema: u32,
    cfg: T,
}

pub enum Load<T> {
    Missing,
    OtherVersion(u32),
    Current(T),
}

pub struct Store {
    partition: EspDefaultNvsPartition,
    namespace: &'static str,
    key: &'static str,
    schema: u32,
}

impl Store {
    pub fn new(
        partition: EspDefaultNvsPartition,
        namespace: &'static str,
        key: &'static str,
        schema: u32,
    ) -> Self {
        Self {
            partition,
            namespace,
            key,
            schema,
        }
    }

    fn open(&self) -> Result<EspNvs<esp_idf_svc::nvs::NvsDefault>, String> {
        EspNvs::new(self.partition.clone(), self.namespace, true)
            .map_err(|err| format!("open NVS: {err}"))
    }

    pub fn load<T: DeserializeOwned>(&self) -> Result<Load<T>, String> {
        let nvs = self.open()?;
        let mut buf = vec![0; MAX_BLOB];
        let Some(bytes) = nvs
            .get_blob(self.key, &mut buf)
            .map_err(|err| format!("read config: {err}"))?
        else {
            return Ok(Load::Missing);
        };
        #[derive(Deserialize)]
        struct Header {
            schema: u32,
        }
        let header: Header =
            serde_json::from_slice(bytes).map_err(|err| format!("config header: {err}"))?;
        if header.schema != self.schema {
            return Ok(Load::OtherVersion(header.schema));
        }
        let record: Record<T> =
            serde_json::from_slice(bytes).map_err(|err| format!("decode config: {err}"))?;
        Ok(Load::Current(record.cfg))
    }

    pub fn save<T: Serialize>(&self, cfg: &T) -> Result<(), String> {
        let bytes = serde_json::to_vec(&Record {
            schema: self.schema,
            cfg,
        })
        .map_err(|err| format!("encode config: {err}"))?;
        if bytes.len() > MAX_BLOB {
            return Err("config too large".into());
        }
        self.open()?
            .set_blob(self.key, &bytes)
            .map_err(|err| format!("save config: {err}"))?;
        Ok(())
    }

    pub fn clear(&self) -> Result<(), String> {
        self.open()?
            .remove(self.key)
            .map_err(|err| format!("clear config: {err}"))?;
        Ok(())
    }
}
