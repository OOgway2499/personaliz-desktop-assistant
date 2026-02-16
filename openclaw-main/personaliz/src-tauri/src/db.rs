//! SQLite database for Personaliz Desktop Assistant.
//! Stores: agents, logs, schedules, approvals, user settings.

use rusqlite::Connection;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

fn db_path() -> PathBuf {
    directories::ProjectDirs::from("ai", "personaliz", "personaliz")
        .expect("project dirs")
        .data_dir()
        .join("personaliz.db")
}

fn open_conn() -> rusqlite::Result<Connection> {
    let path = db_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    Connection::open(&path)
}

pub fn init_db() -> rusqlite::Result<()> {
    let conn = open_conn()?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS agents (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            workspace TEXT NOT NULL,
            config_json TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            action TEXT NOT NULL,
            details TEXT,
            agent_id TEXT,
            created_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS schedules (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            agent_id TEXT NOT NULL,
            cron_expr TEXT NOT NULL,
            description TEXT,
            enabled INTEGER NOT NULL DEFAULT 1,
            created_at INTEGER NOT NULL,
            FOREIGN KEY (agent_id) REFERENCES agents(id)
        );

        CREATE TABLE IF NOT EXISTS approvals (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            action_type TEXT NOT NULL,
            payload_json TEXT NOT NULL,
            status TEXT NOT NULL DEFAULT 'pending',
            created_at INTEGER NOT NULL,
            resolved_at INTEGER
        );

        CREATE TABLE IF NOT EXISTS user_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at INTEGER NOT NULL
        );
        ",
    )
}

pub fn log_action(action: &str, details: Option<&str>, agent_id: Option<&str>) -> rusqlite::Result<()> {
    let conn = open_conn()?;
    conn.execute(
        "INSERT INTO logs (action, details, agent_id, created_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![action, details, agent_id, current_timestamp()],
    )?;
    Ok(())
}

pub fn get_user_setting(key: &str) -> rusqlite::Result<Option<String>> {
    let conn = open_conn()?;
    let mut stmt = conn.prepare("SELECT value FROM user_settings WHERE key = ?1")?;
    let mut rows = stmt.query(rusqlite::params![key])?;
    if let Some(row) = rows.next()? {
        let value: String = row.get(0)?;
        Ok(Some(value))
    } else {
        Ok(None)
    }
}

pub fn set_user_setting(key: &str, value: &str) -> rusqlite::Result<()> {
    let conn = open_conn()?;
    let ts = current_timestamp();
    conn.execute(
        "INSERT INTO user_settings (key, value, updated_at) VALUES (?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
        rusqlite::params![key, value, ts],
    )?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: i64,
    pub action: String,
    pub details: Option<String>,
    pub agent_id: Option<String>,
    pub created_at: i64,
}

pub fn get_recent_logs(limit: i64) -> rusqlite::Result<Vec<LogEntry>> {
    let conn = open_conn()?;
    let mut stmt = conn.prepare("SELECT id, action, details, agent_id, created_at FROM logs ORDER BY created_at DESC LIMIT ?1")?;
    let rows = stmt.query_map([limit], |row| {
        Ok(LogEntry {
            id: row.get(0)?,
            action: row.get(1)?,
            details: row.get(2)?,
            agent_id: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;

    let mut logs = Vec::new();
    for log in rows {
        logs.push(log?);
    }
    Ok(logs)
}

fn current_timestamp() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}
