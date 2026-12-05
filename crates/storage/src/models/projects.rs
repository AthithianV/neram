use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Projects {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub started_at: Option<NaiveDate>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReadProjectModel {
    pub id: i32,
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub started_at: Option<NaiveDate>,
}

impl From<Projects> for ReadProjectModel {
    fn from(project: Projects) -> Self {
        Self {
            id: project.id,
            title: project.title,
            description: project.description,
            icon: project.icon,
            color: project.color,
            started_at: project.started_at,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectModel {
    pub title: String,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub started_at: Option<NaiveDate>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct MinimalProjectModel {
    pub id: i32,
    pub title: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

impl From<Projects> for MinimalProjectModel {
    fn from(project: Projects) -> Self {
        Self {
            id: project.id,
            title: project.title,
            icon: project.icon,
            color: project.color,
        }
    }
}
