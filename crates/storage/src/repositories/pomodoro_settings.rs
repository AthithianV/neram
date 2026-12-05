use sqlx::SqlitePool;

use crate::models::pomodoro_settings::{Pomodoro, ReadPomodoroSettings, UpdatePomodoroSettings};

pub struct PomodoroSettingsRepository<'a> {
    db: &'a SqlitePool,
}

impl<'a> PomodoroSettingsRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn get(&self) -> anyhow::Result<ReadPomodoroSettings> {
        let settings: Option<Pomodoro> = sqlx::query_as(
            "SELECT id, session_duration, session_count, break_duration, auto_start, \
             notification_sound, sync_with_time_tracking, session_completed, break_completed, \
             default_project \
             FROM pomodoro LIMIT 1",
        )
        .fetch_optional(self.db)
        .await?;

        Ok(match settings {
            Some(s) => ReadPomodoroSettings::from(s),
            None => ReadPomodoroSettings {
                session_duration: 1500,
                session_count: 4,
                break_duration: 300,
                auto_start: true,
                sync_with_time_tracking: true,
                session_completed: 0,
                break_completed: 0,
                notification_sound: false,
                default_project: None,
            },
        })
    }

    pub async fn update(&self, settings_to_update: UpdatePomodoroSettings) -> anyhow::Result<()> {
        let mut current: Pomodoro = sqlx::query_as(
            "SELECT id, session_duration, session_count, break_duration, auto_start, \
             notification_sound, sync_with_time_tracking, session_completed, break_completed, \
             default_project \
             FROM pomodoro LIMIT 1",
        )
        .fetch_optional(self.db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Pomodoro settings not found"))?;

        if let Some(session_duration) = settings_to_update.session_duration {
            current.session_duration = session_duration;
        }
        if let Some(session_count) = settings_to_update.session_count {
            current.session_count = session_count;
        }
        if let Some(break_duration) = settings_to_update.break_duration {
            current.break_duration = break_duration;
        }
        if let Some(auto_start) = settings_to_update.auto_start {
            current.auto_start = auto_start;
        }
        if let Some(sync_with_time_tracking) = settings_to_update.sync_with_time_tracking {
            current.sync_with_time_tracking = sync_with_time_tracking;
        }
        if let Some(session_completed) = settings_to_update.session_completed {
            current.session_completed = session_completed;
        }
        if let Some(break_completed) = settings_to_update.break_completed {
            current.break_completed = break_completed;
        }
        if let Some(notification_sound) = settings_to_update.notification_sound {
            current.notification_sound = notification_sound;
        }
        if let Some(default_project) = settings_to_update.default_project {
            current.default_project = default_project;
        }

        sqlx::query(
            "UPDATE pomodoro SET \
             session_duration = ?, \
             session_count = ?, \
             break_duration = ?, \
             auto_start = ?, \
             notification_sound = ?, \
             sync_with_time_tracking = ?, \
             session_completed = ?, \
             break_completed = ?, \
             default_project = ? \
             WHERE id = ?",
        )
        .bind(current.session_duration)
        .bind(current.session_count)
        .bind(current.break_duration)
        .bind(current.auto_start)
        .bind(current.notification_sound)
        .bind(current.sync_with_time_tracking)
        .bind(current.session_completed)
        .bind(current.break_completed)
        .bind(current.default_project)
        .bind(current.id)
        .execute(self.db)
        .await?;

        Ok(())
    }

    pub async fn check_and_remove_project(&self, project_id: i32) -> anyhow::Result<()> {
        sqlx::query("UPDATE pomodoro SET default_project = NULL WHERE default_project = ?")
            .bind(project_id)
            .execute(self.db)
            .await?;

        Ok(())
    }
}
