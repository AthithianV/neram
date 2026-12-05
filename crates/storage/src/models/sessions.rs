use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::models::projects::Projects;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Sessions {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSessionModel {
    pub title: Option<String>,
    pub description: Option<String>,
    pub project_id: i32,
    pub task_id: Option<i32>,
    pub date: NaiveDate,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub session_duration_sec: i32,
    pub break_duration_sec: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionModel {
    pub title: Option<String>,
    pub description: Option<String>,
    pub project_id: Option<i32>,
    pub date: Option<NaiveDate>,
    pub start_time: Option<i64>,
    pub end_time: Option<Option<i64>>,
    pub session_duration_sec: Option<i32>,
    pub break_duration_sec: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Extra {
    pub id: i32,
    pub title: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FullSessionModel {
    pub id: i32,
    pub title: Option<String>,
    pub description: Option<String>,
    pub project_id: i32,
    pub task_id: Option<i32>,
    pub project: Extra,
    pub date: NaiveDate,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub session_duration_sec: i32,
    pub break_duration_sec: i32,
}

impl From<(Sessions, Projects)> for FullSessionModel {
    fn from((session, project): (Sessions, Projects)) -> Self {
        Self {
            id: session.id,
            title: session.title,
            description: session.description,
            project_id: session.project_id,
            task_id: session.task_id,
            project: Extra {
                id: project.id,
                title: project.title,
                icon: project.icon,
                color: project.color,
            },
            date: session.date,
            start_time: session.start_time,
            end_time: session.end_time,
            session_duration_sec: session.session_duration_sec,
            break_duration_sec: session.break_duration_sec,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionGroupType {
    Date,
    Week,
    Month,
    Year,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupedSessions {
    pub title: String,
    pub group_by: String,
    pub total_duration_sec: i64,
    pub sessions: Vec<FullSessionModel>,
}
