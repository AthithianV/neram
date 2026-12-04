use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sessions {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub title: Option<String>,
    pub description: Option<String>,
    pub project_id: i32,
    pub task_id: Option<i32>,
    pub date: NaiveDate,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub session_duration_sec: i32,
    pub break_duration_sec: i32,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}
