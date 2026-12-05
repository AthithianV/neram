use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Tasks {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub project_id: i32,
    pub status: String,
    pub priority: String, // CRITICAL, HIGH, MEDIUM, LOW
    pub deadline: Option<NaiveDateTime>,
    pub started_at: NaiveDate,
    pub completed_at: Option<NaiveDate>,
    pub estimated_time: Option<i32>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReadTaskModel {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub project_id: i32,
    pub status: String,
    pub priority: String,
    pub deadline: Option<NaiveDateTime>,
    pub started_at: NaiveDate,
    pub completed_at: Option<NaiveDate>,
    pub estimated_time: Option<i32>,
    pub total_duration_sec: Option<i64>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskModel {
    pub title: String,
    pub description: Option<String>,
    pub project_id: i32,
    pub status: String,
    pub priority: Option<String>,
    pub deadline: Option<NaiveDateTime>,
    pub started_at: NaiveDate,
    pub completed_at: Option<NaiveDate>,
    pub estimated_time: Option<i32>,
}
