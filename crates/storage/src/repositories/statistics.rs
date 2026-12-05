use std::collections::BTreeMap;

use chrono::{Duration, NaiveDate};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqlitePool};

use crate::models::projects::MinimalProjectModel;
use crate::models::statistics::{DayStat, ProjectDayStat, StatisticsFilter};

pub struct StatisticsRepository<'a> {
    db: &'a SqlitePool,
}

#[derive(FromRow)]
struct StatRow {
    date: NaiveDate,
    project_id: i32,
    project_title: String,
    project_icon: Option<String>,
    project_color: Option<String>,
    total_seconds: i64,
}

impl<'a> StatisticsRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn get_statistics(
        &self,
        statistics_filter: StatisticsFilter,
    ) -> anyhow::Result<Vec<DayStat>> {
        let StatisticsFilter {
            start_date,
            end_date,
            project_ids,
        } = statistics_filter;

        let mut qb: QueryBuilder<Sqlite> = QueryBuilder::new(
            "SELECT DATE(s.date) AS date, \
             p.id AS project_id, \
             p.title AS project_title, \
             p.icon AS project_icon, \
             p.color AS project_color, \
             COALESCE(SUM(s.session_duration_sec), 0) AS total_seconds \
             FROM sessions s \
             INNER JOIN projects p ON p.id = s.project_id \
             WHERE DATE(s.date) >= ",
        );
        qb.push_bind(start_date);
        qb.push(" AND DATE(s.date) <= ");
        qb.push_bind(end_date);

        if let Some(pids) = project_ids {
            if pids.is_empty() {
                qb.push(" AND 1 = 0");
            } else {
                qb.push(" AND s.project_id IN (");
                let mut separated = qb.separated(", ");
                for pid in pids {
                    separated.push_bind(pid);
                }
                separated.push_unseparated(")");
            }
        }

        qb.push(" GROUP BY DATE(s.date), p.id ORDER BY DATE(s.date) ASC");

        let rows: Vec<StatRow> = qb.build_query_as().fetch_all(self.db).await?;

        let mut day_map: BTreeMap<NaiveDate, Vec<ProjectDayStat>> = BTreeMap::new();
        for row in rows {
            day_map.entry(row.date).or_default().push(ProjectDayStat {
                project: MinimalProjectModel {
                    id: row.project_id,
                    title: row.project_title,
                    icon: row.project_icon,
                    color: row.project_color,
                },
                total_seconds: row.total_seconds,
            });
        }

        let mut result = Vec::new();
        let mut current_date = start_date;

        while current_date <= end_date {
            let projects = day_map.remove(&current_date).unwrap_or_default();
            let day_total: i64 = projects.iter().map(|p| p.total_seconds).sum();

            result.push(DayStat {
                date: current_date,
                projects,
                total_seconds: day_total,
            });

            current_date += Duration::days(1);
        }

        Ok(result)
    }
}
