use chrono::{NaiveDate, NaiveDateTime};
use sea_orm::EnumIter;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "tasks")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub project_id: i32,
    pub status: String,
    pub priority: Option<String>, // CRITICAL, HIGH, MEDIUM, LOW
    pub deadline: Option<NaiveDateTime>,
    pub started_at: NaiveDate,
    pub completed_at: Option<NaiveDate>,
    pub estimated_time: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
