/// Per-plugin SQLite key-value data store.
use std::path::PathBuf;
use anyhow::Result;
use rusqlite::{Connection, params};
use tracing::debug;

pub struct DataStore {
    conn: Connection,
}

impl DataStore {
    /// Open (or create) the datastore for a plugin.
    pub fn open(data_dir: &PathBuf, plugin_id: &str) -> Result<Self> {
        let db_path = data_dir.join(plugin_id).join("data").join("store.db");

        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let conn = Connection::open(&db_path)?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS kv (
                key   TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );"
        )?;

        debug!("DataStore opened for plugin: {}", plugin_id);
        Ok(Self { conn })
    }

    pub fn get(&self, key: &str) -> Result<Option<serde_json::Value>> {
        let mut stmt = self.conn.prepare("SELECT value FROM kv WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;

        if let Some(row) = rows.next()? {
            let json: String = row.get(0)?;
            Ok(Some(serde_json::from_str(&json)?))
        } else {
            Ok(None)
        }
    }

    pub fn set(&self, key: &str, value: &serde_json::Value) -> Result<()> {
        let json = serde_json::to_string(value)?;
        self.conn.execute(
            "INSERT OR REPLACE INTO kv (key, value) VALUES (?1, ?2)",
            params![key, json],
        )?;
        Ok(())
    }

    pub fn delete(&self, key: &str) -> Result<()> {
        self.conn.execute("DELETE FROM kv WHERE key = ?1", params![key])?;
        Ok(())
    }
}
