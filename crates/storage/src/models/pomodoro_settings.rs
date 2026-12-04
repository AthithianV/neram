use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Pomodoro {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub session_duration: i32,
    pub session_count: i32,
    pub break_duration: i32,
    pub auto_start: bool,
    pub notification_sound: bool,
    pub sync_with_time_tracking: bool,
    pub session_completed: i32,
    pub break_completed: i32,
    pub default_project: Option<i32>,
}
