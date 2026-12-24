// Copyright © 2026 Frederick Bloom | SPDX-License-Identifier: AGPL-3.0-only
use anyhow::{Result, ensure};
pub use storage_api::*;
pub struct Db(rusqlite::Connection);
impl Db {
    pub fn open(path: &str) -> Result<Self> {
        let c = rusqlite::Connection::open(path)?;
        c.execute_batch(schema::DDL)?;
        Ok(Self(c))
    }
    pub fn list(&self) -> Result<Vec<String>> {
        Ok(self
            .0
            .prepare("SELECT id FROM runs ORDER BY id")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }
    pub fn promote(&self, name: &str, id: &str) -> Result<()> {
        self.load(id)?;
        self.0
            .execute("INSERT INTO baselines VALUES(?,?)", [name, id])?;
        Ok(())
    }
    pub fn baseline(&self, name: &str) -> Result<String> {
        self.load(
            &self
                .0
                .query_row("SELECT id FROM baselines WHERE name=?", [name], |r| {
                    r.get::<_, String>(0)
                })?,
        )
    }
}
impl Archive for Db {
    fn save(&self, id: &str, raw: &str) -> Result<()> {
        evidence::replay(raw)?;
        ensure!(evidence::parse(raw)?[0].run_id == id, "id");
        self.0.execute(
            "INSERT OR IGNORE INTO runs VALUES(?,?,?)",
            [id, &evidence::digest(raw.as_bytes()), raw],
        )?;
        ensure!(self.load(id)? == raw, "conflict");
        Ok(())
    }
    fn load(&self, id: &str) -> Result<String> {
        let (d, s): (String, String) =
            self.0
                .query_row("SELECT digest,raw FROM runs WHERE id=?", [id], |r| {
                    Ok((r.get(0)?, r.get(1)?))
                })?;
        ensure!(evidence::digest(s.as_bytes()) == d, "digest");
        Ok(s)
    }
}
