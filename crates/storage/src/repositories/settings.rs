use sqlx::SqlitePool;

use crate::models::settings::Settings;

pub struct SettingsRepository<'a> {
    db: &'a SqlitePool,
}

impl<'a> SettingsRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn get_by_key(&self, key: &str) -> anyhow::Result<Option<Settings>> {
        let setting =
            sqlx::query_as::<_, Settings>("SELECT key, value FROM settings WHERE key = ?")
                .bind(key)
                .fetch_optional(self.db)
                .await?;

        Ok(setting)
    }

    pub async fn get_all(&self) -> anyhow::Result<Vec<Settings>> {
        let settings =
            sqlx::query_as::<_, Settings>("SELECT key, value FROM settings ORDER BY key")
                .fetch_all(self.db)
                .await?;

        Ok(settings)
    }

    pub async fn set(&self, key: &str, value: Option<&str>) -> anyhow::Result<()> {
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES (?, ?) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        )
        .bind(key)
        .bind(value)
        .execute(self.db)
        .await?;

        Ok(())
    }

    pub async fn delete(&self, key: &str) -> anyhow::Result<u64> {
        let result = sqlx::query("DELETE FROM settings WHERE key = ?")
            .bind(key)
            .execute(self.db)
            .await?;

        Ok(result.rows_affected())
    }
}
