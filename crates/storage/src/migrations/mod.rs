pub struct Migration {
    pub version: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[Migration {
    version: "m2026_10_04_01_init",
    sql: include_str!("2026_12_04_01_init.sql"),
}];
