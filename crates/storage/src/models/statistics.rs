use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::models::projects::MinimalProjectModel;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDayStat {
    pub project: MinimalProjectModel,
    pub total_seconds: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DayStat {
    pub date: NaiveDate,
    pub projects: Vec<ProjectDayStat>,
    pub total_seconds: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatisticsFilter {
    pub start_date: NaiveDate,
    pub end_date: NaiveDate,
    pub project_ids: Option<Vec<i32>>,
}
