use std::collections::HashMap;

use chrono::{Datelike, Duration, Local, NaiveDate};
use sqlx::{FromRow, SqlitePool};

use crate::models::summary::{
    CalendarView, DaySummary, LifeTimeSummary, MonthlyReport, MonthlySummary, Streak,
};

pub struct SummaryRepository<'a> {
    db: &'a SqlitePool,
}

#[derive(Debug, FromRow)]
struct DaySessionAggregate {
    session_count: i64,
    total_duration_sec: i64,
}

#[derive(Debug, FromRow)]
struct DailySessionSummary {
    date: NaiveDate,
    session_count: i64,
    total_duration_sec: i64,
}

#[derive(Debug, FromRow)]
struct DailyTaskSummary {
    date: NaiveDate,
    completed_task_count: i64,
}

#[derive(Debug, FromRow)]
struct SessionSummary {
    duration_sec: i64,
    session_count: i64,
    focused_day_count: i64,
}

#[derive(Debug, FromRow)]
struct MonthlySessionAggregate {
    total_days_worked: i64,
    total_duration_sec: i64,
    session_count: i64,
}

impl<'a> SummaryRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn get_day_summary(&self, date: NaiveDate) -> anyhow::Result<DaySummary> {
        let session_agg = sqlx::query_as::<_, DaySessionAggregate>(
            "SELECT COUNT(id) AS session_count, \
             COALESCE(SUM(session_duration_sec), 0) AS total_duration_sec \
             FROM sessions \
             WHERE DATE(date) = ?",
        )
        .bind(date)
        .fetch_one(self.db)
        .await?;

        let completed_task_count: i64 =
            sqlx::query_scalar("SELECT COUNT(id) FROM tasks WHERE DATE(completed_at) = ?")
                .bind(date)
                .fetch_one(self.db)
                .await?;

        Ok(DaySummary {
            date,
            session_count: session_agg.session_count,
            completed_task_count,
            total_duration_sec: session_agg.total_duration_sec,
        })
    }

    pub async fn get_streaks(&self) -> anyhow::Result<Streak> {
        let dates: Vec<NaiveDate> =
            sqlx::query_scalar("SELECT DISTINCT DATE(date) AS d FROM sessions ORDER BY d ASC")
                .fetch_all(self.db)
                .await?;

        let mut max_streak = if dates.is_empty() { 0 } else { 1 };
        let mut streak = 1;

        for i in 1..dates.len() {
            if dates[i] == dates[i - 1] + Duration::days(1) {
                streak += 1;
            } else {
                streak = 1;
            }
            max_streak = max_streak.max(streak);
        }

        let today = Local::now().naive_local().date();
        let mut current_streak = 0;

        for i in (0..dates.len()).rev() {
            let expected = today - Duration::days(current_streak as i64);
            if dates[i] == expected {
                current_streak += 1;
            } else if dates[i] < expected {
                break;
            }
        }

        Ok(Streak {
            current_streak,
            total_streak: max_streak,
        })
    }

    pub async fn get_life_time_summary(&self) -> anyhow::Result<LifeTimeSummary> {
        let session = sqlx::query_as::<_, SessionSummary>(
            "SELECT COALESCE(SUM(session_duration_sec), 0) AS duration_sec, \
             COUNT(id) AS session_count, \
             COUNT(DISTINCT DATE(date)) AS focused_day_count \
             FROM sessions \
             WHERE end_time IS NOT NULL",
        )
        .fetch_one(self.db)
        .await?;

        let project_count: i64 = sqlx::query_scalar("SELECT COUNT(id) FROM projects")
            .fetch_one(self.db)
            .await?;

        let completed_task_count: i64 =
            sqlx::query_scalar("SELECT COUNT(id) FROM tasks WHERE completed_at IS NOT NULL")
                .fetch_one(self.db)
                .await?;

        Ok(LifeTimeSummary {
            duration_sec: session.duration_sec,
            session_count: session.session_count,
            focused_day_count: session.focused_day_count,
            completed_task_count,
            project_count,
        })
    }

    pub async fn get_daily_summary(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> anyhow::Result<Vec<DaySummary>> {
        let sessions = sqlx::query_as::<_, DailySessionSummary>(
            "SELECT DATE(date) AS date, \
             COUNT(id) AS session_count, \
             COALESCE(SUM(session_duration_sec), 0) AS total_duration_sec \
             FROM sessions \
             WHERE DATE(date) >= ? AND DATE(date) < ? AND end_time IS NOT NULL \
             GROUP BY DATE(date)",
        )
        .bind(start)
        .bind(end)
        .fetch_all(self.db)
        .await?;

        let tasks = sqlx::query_as::<_, DailyTaskSummary>(
            "SELECT DATE(completed_at) AS date, \
             COUNT(id) AS completed_task_count \
             FROM tasks \
             WHERE completed_at IS NOT NULL \
               AND DATE(completed_at) >= ? AND DATE(completed_at) < ? \
             GROUP BY DATE(completed_at)",
        )
        .bind(start)
        .bind(end)
        .fetch_all(self.db)
        .await?;

        let session_map: HashMap<NaiveDate, (i64, i64)> = sessions
            .into_iter()
            .map(|s| (s.date, (s.session_count, s.total_duration_sec)))
            .collect();

        let task_map: HashMap<NaiveDate, i64> = tasks
            .into_iter()
            .map(|t| (t.date, t.completed_task_count))
            .collect();

        let mut summaries = Vec::new();
        let mut current = start;
        while current < end {
            let (session_count, total_duration_sec) =
                session_map.get(&current).copied().unwrap_or((0, 0));
            let completed_task_count = task_map.get(&current).copied().unwrap_or(0);

            summaries.push(DaySummary {
                date: current,
                session_count,
                total_duration_sec,
                completed_task_count,
            });

            current = current
                .succ_opt()
                .ok_or_else(|| anyhow::anyhow!("Date overflow while iterating daily summary"))?;
        }

        Ok(summaries)
    }

    pub async fn get_monthly_summary(
        &self,
        start: NaiveDate,
        end: NaiveDate,
    ) -> anyhow::Result<MonthlySummary> {
        let summary = sqlx::query_as::<_, MonthlySessionAggregate>(
            "SELECT COUNT(DISTINCT DATE(date)) AS total_days_worked, \
             COALESCE(SUM(session_duration_sec), 0) AS total_duration_sec, \
             COUNT(id) AS session_count \
             FROM sessions \
             WHERE DATE(date) >= ? AND DATE(date) < ? AND end_time IS NOT NULL",
        )
        .bind(start)
        .bind(end)
        .fetch_one(self.db)
        .await?;

        let avg_duration_per_day = if summary.total_days_worked > 0 {
            summary.total_duration_sec as f64 / summary.total_days_worked as f64
        } else {
            0.0
        };

        Ok(MonthlySummary {
            total_days_worked: summary.total_days_worked,
            total_duration_sec: summary.total_duration_sec,
            avg_duration_per_day,
            session_count: summary.session_count,
        })
    }

    pub async fn get_monthly_report(&self, year: i32, month: u32) -> anyhow::Result<MonthlyReport> {
        let start = NaiveDate::from_ymd_opt(year, month, 1)
            .ok_or_else(|| anyhow::anyhow!("Invalid year/month: {}-{}", year, month))?;
        let end = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)
        }
        .ok_or_else(|| anyhow::anyhow!("Invalid next month for: {}-{}", year, month))?;

        let monthly_summary = self.get_monthly_summary(start, end).await?;
        let daily_summaries = self.get_daily_summary(start, end).await?;

        if daily_summaries.is_empty() {
            return Ok(MonthlyReport {
                calendar_view: vec![],
                monthly_summary,
            });
        }

        let first_date = daily_summaries[0].date;
        let first_weekday = first_date.weekday().num_days_from_sunday() as usize;
        let mut calendar: Vec<Option<DaySummary>> = Vec::new();

        for _ in 0..first_weekday {
            calendar.push(None);
        }
        for s in daily_summaries {
            calendar.push(Some(s));
        }
        while calendar.len() % 7 != 0 {
            calendar.push(None);
        }

        let weeks: Vec<CalendarView> = calendar
            .chunks(7)
            .map(|chunk| CalendarView {
                days: chunk.to_vec(),
            })
            .collect();

        Ok(MonthlyReport {
            calendar_view: weeks,
            monthly_summary,
        })
    }
}
