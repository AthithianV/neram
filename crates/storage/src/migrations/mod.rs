pub struct Migration {
    pub version: &'static str,
    pub sql: &'static str,
}

pub const MIGRATION_TABLE: Migration = Migration {
    version: "schema_migrations",
    sql: r#"
        CREATE TABLE IF NOT EXISTS "schema_migrations" (
            "version" TEXT NOT NULL PRIMARY KEY,
            "applied_at" TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
    "#,
};

pub const MIGRATIONS: &[Migration] = &[Migration {
    version: "m2026_10_04_01_init",
    sql: include_str!("2026_12_04_001_init.sql"),
}];
