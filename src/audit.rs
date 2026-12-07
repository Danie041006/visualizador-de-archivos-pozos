//! Registro de auditoría de la sesión: archivo, hash, acción y hora Unix.
//! Es un registro de acciones, no una firma ni un replay determinista.

use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::model::ReadResult;

const MAX_ENTRIES: usize = 500;

#[derive(Clone)]
pub struct AuditEntry {
    pub at_unix: u64,
    pub action: &'static str,
    pub detail: String,
}

#[derive(Default)]
pub struct AuditLog {
    entries: Mutex<Vec<AuditEntry>>,
}

impl AuditLog {
    pub fn record(&self, action: &'static str, detail: impl Into<String>) {
        let entry = AuditEntry {
            at_unix: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_secs()),
            action,
            detail: detail.into(),
        };
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        entries.push(entry);
        if entries.len() > MAX_ENTRIES {
            entries.remove(0);
        }
    }

    pub fn entries(&self) -> Vec<AuditEntry> {
        self.entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Guarda el registro en un CSV nuevo; no reemplaza un archivo existente.
    pub fn save_csv(&self, path: &Path, file: &str, sha256: &str) -> ReadResult<usize> {
        let entries = self.entries();
        crate::export::save_new_csv(path, |destination| {
            let mut writer = csv::Writer::from_writer(destination);
            writer
                .write_record(["hora_unix", "archivo", "sha256", "accion", "detalle"])
                .map_err(|error| format!("Auditoría: {error}"))?;
            for entry in &entries {
                writer
                    .write_record([
                        entry.at_unix.to_string(),
                        file.to_owned(),
                        sha256.to_owned(),
                        entry.action.to_owned(),
                        entry.detail.clone(),
                    ])
                    .map_err(|error| format!("Auditoría: {error}"))?;
            }
            writer
                .flush()
                .map_err(|error| format!("Auditoría: {error}"))?;
            Ok(entries.len())
        })
    }

    pub fn csv(&self, file: &str, sha256: &str) -> String {
        let mut writer = csv::Writer::from_writer(Vec::new());
        let _ = writer.write_record(["hora_unix", "archivo", "sha256", "accion", "detalle"]);
        for entry in self.entries() {
            let _ = writer.write_record([
                &entry.at_unix.to_string(),
                file,
                sha256,
                entry.action,
                &entry.detail,
            ]);
        }
        let _ = writer.flush();
        String::from_utf8(writer.into_inner().unwrap_or_default()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registra_acciones_y_genera_csv_con_identidad() {
        let log = AuditLog::default();
        log.record("abrir", "pozo.dlis · 10 bytes");
        log.record("vista", "grupo A · GR · fila 1");
        let entries = log.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].action, "abrir");
        let csv = log.csv("pozo.dlis", "abc123");
        assert!(csv.starts_with("hora_unix,archivo,sha256,accion,detalle"));
        assert!(csv.contains("pozo.dlis,abc123,abrir"));
        assert!(csv.contains("vista"));
    }

    #[test]
    fn guarda_un_csv_nuevo_sin_sobrescribir() {
        let log = AuditLog::default();
        log.record("abrir", "pozo.dlis");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("auditoria.csv");
        assert_eq!(log.save_csv(&path, "pozo.dlis", "abc123").unwrap(), 1);
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("hora_unix,archivo,sha256,accion,detalle"));
        assert!(text.contains("pozo.dlis,abc123,abrir"));
        assert!(log.save_csv(&path, "pozo.dlis", "abc123").is_err());
    }

    #[test]
    fn conserva_solo_las_ultimas_entradas() {
        let log = AuditLog::default();
        for index in 0..(MAX_ENTRIES + 5) {
            log.record("prueba", index.to_string());
        }
        let entries = log.entries();
        assert_eq!(entries.len(), MAX_ENTRIES);
        assert_eq!(entries[0].detail, "5");
        assert_eq!(
            entries[MAX_ENTRIES - 1].detail,
            (MAX_ENTRIES + 4).to_string()
        );
    }
}
