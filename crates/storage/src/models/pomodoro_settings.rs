use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Pomodoro {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReadPomodoroSettings {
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

impl From<Pomodoro> for ReadPomodoroSettings {
    fn from(settings: Pomodoro) -> Self {
        Self {
            session_duration: settings.session_duration,
            session_count: settings.session_count,
            break_duration: settings.break_duration,
            auto_start: settings.auto_start,
            notification_sound: settings.notification_sound,
            sync_with_time_tracking: settings.sync_with_time_tracking,
            session_completed: settings.session_completed,
            break_completed: settings.break_completed,
            default_project: settings.default_project,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePomodoroSettings {
    pub session_duration: Option<i32>,
    pub session_count: Option<i32>,
    pub break_duration: Option<i32>,
    pub auto_start: Option<bool>,
    pub notification_sound: Option<bool>,
    pub sync_with_time_tracking: Option<bool>,
    pub session_completed: Option<i32>,
    pub default_project: Option<Option<i32>>,
    pub break_completed: Option<i32>,
}
