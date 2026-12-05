use std::collections::HashMap;

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use sqlx::{FromRow, SqlitePool};

use crate::models::sessions::{
    CreateSessionModel, Extra, FullSessionModel, GroupedSessions, SessionGroupType, Sessions,
    UpdateSessionModel,
};
use crate::time::now;

pub struct SessionRepository<'a> {
    db: &'a SqlitePool,
}

#[derive(FromRow)]
struct SessionWithProjectRow {
    id: i32,
    title: Option<String>,
    description: Option<String>,
    project_id: i32,
    task_id: Option<i32>,
    date: NaiveDate,
    start_time: i64,
    end_time: Option<i64>,
    session_duration_sec: i32,
    break_duration_sec: i32,
    p_id: i32,
    p_title: String,
    p_icon: Option<String>,
    p_color: Option<String>,
}

impl From<SessionWithProjectRow> for FullSessionModel {
    fn from(row: SessionWithProjectRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            description: row.description,
            project_id: row.project_id,
            task_id: row.task_id,
            project: Extra {
                id: row.p_id,
                title: row.p_title,
                icon: row.p_icon,
                color: row.p_color,
            },
            date: row.date,
            start_time: row.start_time,
            end_time: row.end_time,
            session_duration_sec: row.session_duration_sec,
            break_duration_sec: row.break_duration_sec,
        }
    }
}

impl<'a> SessionRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn create(&self, session: &CreateSessionModel) -> anyhow::Result<Sessions> {
        let current_time = now();
        let created = sqlx::query_as::<_, Sessions>(
            "INSERT INTO sessions \
             (title, description, project_id, task_id, date, start_time, end_time, \
              session_duration_sec, break_duration_sec, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             RETURNING id, title, description, project_id, task_id, date, start_time, end_time, \
             session_duration_sec, break_duration_sec, created_at, updated_at",
        )
        .bind(&session.title)
        .bind(&session.description)
        .bind(session.project_id)
        .bind(session.task_id)
        .bind(session.date)
        .bind(session.start_time)
        .bind(session.end_time)
        .bind(session.session_duration_sec)
        .bind(session.break_duration_sec)
        .bind(current_time)
        .bind(current_time)
        .fetch_one(self.db)
        .await?;

        Ok(created)
    }

    pub async fn find_by_id(&self, id: i32) -> anyhow::Result<Option<FullSessionModel>> {
        let row = sqlx::query_as::<_, SessionWithProjectRow>(
            "SELECT s.id, s.title, s.description, s.project_id, s.task_id, s.date, \
             s.start_time, s.end_time, s.session_duration_sec, s.break_duration_sec, \
             p.id AS p_id, p.title AS p_title, p.icon AS p_icon, p.color AS p_color \
             FROM sessions s \
             INNER JOIN projects p ON p.id = s.project_id \
             WHERE s.id = ?",
        )
        .bind(id)
        .fetch_optional(self.db)
        .await?;

        Ok(row.map(FullSessionModel::from))
    }

    pub async fn find_all(
        &self,
        group_by: SessionGroupType,
    ) -> anyhow::Result<Vec<GroupedSessions>> {
        let rows = sqlx::query_as::<_, SessionWithProjectRow>(
            "SELECT s.id, s.title, s.description, s.project_id, s.task_id, s.date, \
             s.start_time, s.end_time, s.session_duration_sec, s.break_duration_sec, \
             p.id AS p_id, p.title AS p_title, p.icon AS p_icon, p.color AS p_color \
             FROM sessions s \
             INNER JOIN projects p ON p.id = s.project_id \
             ORDER BY s.date DESC, s.start_time DESC",
        )
        .fetch_all(self.db)
        .await?;

        let mut grouped: HashMap<String, (Vec<FullSessionModel>, i64, String)> = HashMap::new();

        for row in rows {
            let date = row.date;
            let duration = row.session_duration_sec as i64;
            let full_session = FullSessionModel::from(row);

            let key = match group_by {
                SessionGroupType::Date => date.to_string(),
                SessionGroupType::Week => {
                    let iso_week = date.iso_week();
                    format!("{}-W{:02}", iso_week.year(), iso_week.week())
                }
                SessionGroupType::Month => format!("{}-{:02}", date.year(), date.month()),
                SessionGroupType::Year => date.year().to_string(),
            };

            let title = match group_by {
                SessionGroupType::Date => date.format("%A, %d %B %Y").to_string(),
                SessionGroupType::Week => {
                    let iso_week = date.iso_week();
                    format!("Week {} of {}", iso_week.week(), iso_week.year())
                }
                SessionGroupType::Month => date.format("%B %Y").to_string(),
                SessionGroupType::Year => date.format("%Y").to_string(),
            };

            let entry = grouped.entry(key).or_insert_with(|| (Vec::new(), 0, title));
            entry.0.push(full_session);
            entry.1 += duration;
        }

        let mut results: Vec<GroupedSessions> = grouped
            .into_iter()
            .map(
                |(group_by, (sessions, total_duration_sec, title))| GroupedSessions {
                    group_by,
                    total_duration_sec,
                    sessions,
                    title,
                },
            )
            .collect();

        results.sort_by(|a, b| b.group_by.cmp(&a.group_by));

        Ok(results)
    }

    pub async fn update(
        &self,
        session_to_update: &UpdateSessionModel,
        session_id: i32,
    ) -> anyhow::Result<()> {
        let mut session = sqlx::query_as::<_, Sessions>(
            "SELECT id, title, description, project_id, task_id, date, start_time, end_time, \
             session_duration_sec, break_duration_sec, created_at, updated_at \
             FROM sessions WHERE id = ?",
        )
        .bind(session_id)
        .fetch_optional(self.db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Session not found: {}", session_id))?;

        if let Some(ref title) = session_to_update.title {
            session.title = Some(title.clone());
        }
        if let Some(ref description) = session_to_update.description {
            session.description = Some(description.clone());
        }
        if let Some(project_id) = session_to_update.project_id {
            session.project_id = project_id;
        }
        if let Some(date) = session_to_update.date {
            session.date = date;
        }
        if let Some(start_time) = session_to_update.start_time {
            session.start_time = start_time;
        }
        if let Some(end_time) = session_to_update.end_time {
            session.end_time = end_time;
        }
        if let Some(session_duration_sec) = session_to_update.session_duration_sec {
            session.session_duration_sec = session_duration_sec;
        }
        if let Some(break_duration_sec) = session_to_update.break_duration_sec {
            session.break_duration_sec = break_duration_sec;
        }

        let current_time = now();
        sqlx::query(
            "UPDATE sessions SET \
             title = ?, description = ?, project_id = ?, date = ?, start_time = ?, \
             end_time = ?, session_duration_sec = ?, break_duration_sec = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(&session.title)
        .bind(&session.description)
        .bind(session.project_id)
        .bind(session.date)
        .bind(session.start_time)
        .bind(session.end_time)
        .bind(session.session_duration_sec)
        .bind(session.break_duration_sec)
        .bind(current_time)
        .bind(session_id)
        .execute(self.db)
        .await?;

        Ok(())
    }

    pub async fn delete(&self, id: i32) -> anyhow::Result<u64> {
        let result = sqlx::query("DELETE FROM sessions WHERE id = ?")
            .bind(id)
            .execute(self.db)
            .await?;

        Ok(result.rows_affected())
    }

    pub async fn collides_on_day(
        &self,
        new_start: i64,
        new_end: Option<i64>,
        session_id: i32,
    ) -> anyhow::Result<bool> {
        let end_bound = new_end.unwrap_or(new_start);
        let collides: bool = sqlx::query_scalar(
            "SELECT EXISTS( \
                 SELECT 1 FROM sessions \
                 WHERE id != ? \
                   AND start_time <= ? \
                   AND (end_time IS NULL OR end_time >= ?) \
             )",
        )
        .bind(session_id)
        .bind(end_bound)
        .bind(new_start)
        .fetch_one(self.db)
        .await?;

        Ok(collides)
    }

    pub async fn break_session(
        &self,
        session_id: i32,
        session_time_spanned: i32,
        break_time_spanned: i32,
    ) -> anyhow::Result<i32> {
        let session_model = sqlx::query_as::<_, Sessions>(
            "SELECT id, title, description, project_id, task_id, date, start_time, end_time, \
             session_duration_sec, break_duration_sec, created_at, updated_at \
             FROM sessions WHERE id = ?",
        )
        .bind(session_id)
        .fetch_optional(self.db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("There is no session with session Id: {}", session_id))?;

        let local_now = Local::now();
        let current_time = now();

        let mut tx = self.db.begin().await?;

        let new_session = sqlx::query_as::<_, Sessions>(
            "INSERT INTO sessions \
             (title, description, project_id, task_id, date, start_time, end_time, \
              session_duration_sec, break_duration_sec, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, NULL, 0, 0, ?, ?) \
             RETURNING id, title, description, project_id, task_id, date, start_time, end_time, \
             session_duration_sec, break_duration_sec, created_at, updated_at",
        )
        .bind(&session_model.title)
        .bind(&session_model.description)
        .bind(session_model.project_id)
        .bind(session_model.task_id)
        .bind(local_now.date_naive())
        .bind(local_now.timestamp_millis() + 1000)
        .bind(current_time)
        .bind(current_time)
        .fetch_one(&mut *tx)
        .await?;

        sqlx::query(
            "UPDATE sessions \
             SET end_time = ?, session_duration_sec = ?, break_duration_sec = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(local_now.timestamp_millis())
        .bind(session_time_spanned)
        .bind(break_time_spanned)
        .bind(current_time)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok(new_session.id)
    }

    pub async fn update_incomplete_session(&self) -> anyhow::Result<()> {
        let session_model = sqlx::query_as::<_, Sessions>(
            "SELECT id, title, description, project_id, task_id, date, start_time, end_time, \
             session_duration_sec, break_duration_sec, created_at, updated_at \
             FROM sessions ORDER BY created_at DESC, id DESC LIMIT 1",
        )
        .fetch_optional(self.db)
        .await?;

        let local_now = Local::now();
        let today = local_now.date_naive();

        if let Some(session) = session_model {
            if session.end_time.is_none() {
                let mut new_end_time = local_now.timestamp_millis();
                if session.date != today {
                    let end_of_the_day = NaiveTime::from_hms_opt(23, 59, 59).unwrap();
                    let new_datetime = NaiveDateTime::new(session.date, end_of_the_day);
                    if let Some(local_dt) = Local.from_local_datetime(&new_datetime).single() {
                        new_end_time = local_dt.timestamp_millis();
                    } else {
                        let utc_dt: DateTime<Utc> =
                            DateTime::from_naive_utc_and_offset(new_datetime, Utc);
                        new_end_time = utc_dt.with_timezone(&Local).timestamp_millis();
                    }
                }

                let session_duration_sec =
                    (new_end_time - session.start_time) as i32 / 1000 - session.break_duration_sec;

                sqlx::query(
                    "UPDATE sessions \
                     SET end_time = ?, session_duration_sec = ?, updated_at = ? \
                     WHERE id = ?",
                )
                .bind(new_end_time)
                .bind(session_duration_sec)
                .bind(now())
                .bind(session.id)
                .execute(self.db)
                .await?;
            }
        }

        Ok(())
    }
}
