use chrono::{Duration, Local, NaiveDate, NaiveDateTime};
use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

use storage::{
    models::{
        pomodoro_settings::UpdatePomodoroSettings,
        projects::CreateProjectModel,
        sessions::{CreateSessionModel, SessionGroupType, UpdateSessionModel},
        statistics::StatisticsFilter,
        tasks::CreateTaskModel,
    },
    repositories::{
        pomodoro_settings::PomodoroSettingsRepository, project::ProjectRepository,
        session::SessionRepository, settings::SettingsRepository, statistics::StatisticsRepository,
        summary::SummaryRepository, task::TaskRepository,
    },
    run_migrations,
};

async fn setup_db() -> SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("Failed to open in-memory sqlite");
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await
        .unwrap();
    run_migrations(&pool)
        .await
        .expect("Failed to run migrations");
    pool
}

#[tokio::test]
async fn test_project_repository_crud_and_cascade() {
    let pool = setup_db().await;
    let project_repo = ProjectRepository::new(&pool);
    let pomodoro_repo = PomodoroSettingsRepository::new(&pool);

    // Seed project exists
    let initial = project_repo.find_all().await.unwrap();
    assert_eq!(initial.len(), 1);
    assert_eq!(initial[0].title, "Neram");

    // Create project
    let created = project_repo
        .create(&CreateProjectModel {
            title: "Alpha".to_string(),
            description: Some("Desc".to_string()),
            icon: Some("rocket".to_string()),
            color: Some("#123456".to_string()),
            started_at: NaiveDate::from_ymd_opt(2026, 12, 1),
        })
        .await
        .unwrap();

    // Find by id
    let fetched = project_repo.find_by_id(created.id).await.unwrap().unwrap();
    assert_eq!(fetched.title, "Alpha");
    assert_eq!(fetched.icon.as_deref(), Some("rocket"));

    // Update
    project_repo
        .update(
            &CreateProjectModel {
                title: "Alpha Updated".to_string(),
                description: None,
                icon: None,
                color: Some("#654321".to_string()),
                started_at: NaiveDate::from_ymd_opt(2026, 12, 2),
            },
            created.id,
        )
        .await
        .unwrap();
    let updated = project_repo.find_by_id(created.id).await.unwrap().unwrap();
    assert_eq!(updated.title, "Alpha Updated");
    assert_eq!(updated.icon, None);

    // Set as default project in pomodoro, then delete project
    pomodoro_repo
        .update(UpdatePomodoroSettings {
            session_duration: None,
            session_count: None,
            break_duration: None,
            auto_start: None,
            notification_sound: None,
            sync_with_time_tracking: None,
            session_completed: None,
            default_project: Some(Some(created.id)),
            break_completed: None,
        })
        .await
        .unwrap();
    assert_eq!(pomodoro_repo.get().await.unwrap().default_project, Some(created.id));

    let deleted_rows = project_repo.delete(created.id).await.unwrap();
    assert_eq!(deleted_rows, 1);
    assert!(project_repo.find_by_id(created.id).await.unwrap().is_none());
    // Pomodoro row must still exist with default_project cleared to None
    assert_eq!(pomodoro_repo.get().await.unwrap().default_project, None);
}

#[tokio::test]
async fn test_task_repository_crud_filtering_and_ordering() {
    let pool = setup_db().await;
    let task_repo = TaskRepository::new(&pool);
    let session_repo = SessionRepository::new(&pool);

    let d1 = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
    let t_low = task_repo
        .create(&CreateTaskModel {
            title: "Low Task".to_string(),
            description: None,
            project_id: 1,
            status: "Planning".to_string(),
            priority: None, // defaults to LOW
            deadline: None,
            started_at: d1,
            completed_at: None,
            estimated_time: Some(60),
        })
        .await
        .unwrap();
    assert_eq!(t_low.priority, "LOW");

    let t_crit = task_repo
        .create(&CreateTaskModel {
            title: "Critical Task".to_string(),
            description: Some("Urgent".to_string()),
            project_id: 1,
            status: "In Progress".to_string(),
            priority: Some("CRITICAL".to_string()),
            deadline: NaiveDateTime::parse_from_str("2026-12-10 12:00:00", "%Y-%m-%d %H:%M:%S").ok(),
            started_at: d1,
            completed_at: None,
            estimated_time: None,
        })
        .await
        .unwrap();

    // Add completed and incomplete sessions to critical task
    session_repo
        .create(&CreateSessionModel {
            title: Some("Work 1".to_string()),
            description: None,
            project_id: 1,
            task_id: Some(t_crit.id),
            date: d1,
            start_time: 1_000,
            end_time: Some(2_000),
            session_duration_sec: 1200,
            break_duration_sec: 60,
        })
        .await
        .unwrap();

    session_repo
        .create(&CreateSessionModel {
            title: Some("Work 2 ongoing".to_string()),
            description: None,
            project_id: 1,
            task_id: Some(t_crit.id),
            date: d1,
            start_time: 3_000,
            end_time: None,
            session_duration_sec: 300,
            break_duration_sec: 0,
        })
        .await
        .unwrap();

    let all = task_repo.find_all(Some(1), None).await.unwrap();
    assert_eq!(all.len(), 2);
    // Task with non-null deadline comes first
    assert_eq!(all[0].id, t_crit.id);
    assert_eq!(all[0].total_duration_sec, Some(1200));
    assert_eq!(all[1].id, t_low.id);
    assert_eq!(all[1].total_duration_sec, None);

    let in_progress = task_repo
        .find_all(Some(1), Some("In Progress".to_string()))
        .await
        .unwrap();
    assert_eq!(in_progress.len(), 1);
    assert_eq!(in_progress[0].id, t_crit.id);

    // Update
    task_repo
        .update(
            t_low.id,
            &CreateTaskModel {
                title: "Low Updated".to_string(),
                description: None,
                project_id: 1,
                status: "Completed".to_string(),
                priority: Some("MEDIUM".to_string()),
                deadline: None,
                started_at: d1,
                completed_at: Some(d1),
                estimated_time: None,
            },
        )
        .await
        .unwrap();
    let fetched = task_repo.find_by_id(t_low.id).await.unwrap().unwrap();
    assert_eq!(fetched.status, "Completed");
    assert_eq!(fetched.priority, "MEDIUM");

    // Delete without deleting sessions
    task_repo.delete(t_crit.id, false).await.unwrap();
    let grouped = session_repo.find_all(SessionGroupType::Date).await.unwrap();
    assert_eq!(grouped[0].sessions.len(), 2);
    assert!(grouped[0].sessions.iter().all(|s| s.task_id.is_none()));
}

#[tokio::test]
async fn test_session_repository_operations() {
    let pool = setup_db().await;
    let session_repo = SessionRepository::new(&pool);
    let d1 = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();

    let s1 = session_repo
        .create(&CreateSessionModel {
            title: Some("S1".to_string()),
            description: None,
            project_id: 1,
            task_id: None,
            date: d1,
            start_time: 10_000,
            end_time: Some(20_000),
            session_duration_sec: 10,
            break_duration_sec: 0,
        })
        .await
        .unwrap();

    let full = session_repo.find_by_id(s1.id).await.unwrap().unwrap();
    assert_eq!(full.project.title, "Neram");

    // Collision checks
    assert!(session_repo.collides_on_day(15_000, Some(25_000), 999).await.unwrap());
    assert!(!session_repo.collides_on_day(15_000, Some(25_000), s1.id).await.unwrap());
    assert!(!session_repo.collides_on_day(25_000, Some(30_000), 999).await.unwrap());

    // Update end_time to None
    session_repo
        .update(
            &UpdateSessionModel {
                title: Some("S1 Updated".to_string()),
                description: None,
                project_id: None,
                date: None,
                start_time: None,
                end_time: Some(None),
                session_duration_sec: None,
                break_duration_sec: None,
            },
            s1.id,
        )
        .await
        .unwrap();
    let updated = session_repo.find_by_id(s1.id).await.unwrap().unwrap();
    assert_eq!(updated.title.as_deref(), Some("S1 Updated"));
    assert_eq!(updated.end_time, None);

    // break_session
    let s2_id = session_repo.break_session(s1.id, 500, 30).await.unwrap();
    let old_s1 = session_repo.find_by_id(s1.id).await.unwrap().unwrap();
    assert!(old_s1.end_time.is_some());
    assert_eq!(old_s1.session_duration_sec, 500);
    let new_s2 = session_repo.find_by_id(s2_id).await.unwrap().unwrap();
    assert_eq!(new_s2.end_time, None);

    // update_incomplete_session
    session_repo.update_incomplete_session().await.unwrap();
    let completed_s2 = session_repo.find_by_id(s2_id).await.unwrap().unwrap();
    assert!(completed_s2.end_time.is_some());

    // Grouping variants
    assert!(!session_repo.find_all(SessionGroupType::Week).await.unwrap().is_empty());
    assert!(!session_repo.find_all(SessionGroupType::Month).await.unwrap().is_empty());
    assert!(!session_repo.find_all(SessionGroupType::Year).await.unwrap().is_empty());
}

#[tokio::test]
async fn test_settings_and_pomodoro_repositories() {
    let pool = setup_db().await;
    let settings_repo = SettingsRepository::new(&pool);
    let pomodoro_repo = PomodoroSettingsRepository::new(&pool);

    // Settings key-value upsert
    assert!(settings_repo.get_by_key("theme").await.unwrap().is_none());
    settings_repo.set("theme", Some("dark")).await.unwrap();
    settings_repo.set("theme", Some("light")).await.unwrap();
    settings_repo.set("dateFormat", Some("DD/MM/YYYY")).await.unwrap();

    let theme = settings_repo.get_by_key("theme").await.unwrap().unwrap();
    assert_eq!(theme.value.as_deref(), Some("light"));

    let all = settings_repo.get_all().await.unwrap();
    assert_eq!(all.len(), 2);

    assert_eq!(settings_repo.delete("theme").await.unwrap(), 1);
    assert!(settings_repo.get_by_key("theme").await.unwrap().is_none());

    // Pomodoro defaults & update
    let p = pomodoro_repo.get().await.unwrap();
    assert_eq!(p.session_duration, 1500);

    pomodoro_repo
        .update(UpdatePomodoroSettings {
            session_duration: Some(1800),
            session_count: None,
            break_duration: None,
            auto_start: Some(false),
            notification_sound: None,
            sync_with_time_tracking: None,
            session_completed: Some(2),
            default_project: Some(Some(1)),
            break_completed: None,
        })
        .await
        .unwrap();
    let p_updated = pomodoro_repo.get().await.unwrap();
    assert_eq!(p_updated.session_duration, 1800);
    assert!(!p_updated.auto_start);
    assert_eq!(p_updated.default_project, Some(1));

    pomodoro_repo.check_and_remove_project(1).await.unwrap();
    assert_eq!(pomodoro_repo.get().await.unwrap().default_project, None);
}

#[tokio::test]
async fn test_statistics_and_summary_repositories() {
    let pool = setup_db().await;
    let session_repo = SessionRepository::new(&pool);
    let task_repo = TaskRepository::new(&pool);
    let stats_repo = StatisticsRepository::new(&pool);
    let summary_repo = SummaryRepository::new(&pool);

    let today = Local::now().naive_local().date();
    let yesterday = today - Duration::days(1);

    for d in [yesterday, today] {
        session_repo
            .create(&CreateSessionModel {
                title: Some("Focus".to_string()),
                description: None,
                project_id: 1,
                task_id: None,
                date: d,
                start_time: 1_000,
                end_time: Some(2_000),
                session_duration_sec: 1500,
                break_duration_sec: 0,
            })
            .await
            .unwrap();
    }

    task_repo
        .create(&CreateTaskModel {
            title: "Done task".to_string(),
            description: None,
            project_id: 1,
            status: "Completed".to_string(),
            priority: Some("HIGH".to_string()),
            deadline: None,
            started_at: yesterday,
            completed_at: Some(today),
            estimated_time: None,
        })
        .await
        .unwrap();

    // Statistics
    let stats = stats_repo
        .get_statistics(StatisticsFilter {
            start_date: yesterday,
            end_date: today,
            project_ids: Some(vec![1]),
        })
        .await
        .unwrap();
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].total_seconds, 1500);
    assert_eq!(stats[1].total_seconds, 1500);

    // Summary
    let day = summary_repo.get_day_summary(today).await.unwrap();
    assert_eq!(day.session_count, 1);
    assert_eq!(day.completed_task_count, 1);
    assert_eq!(day.total_duration_sec, 1500);

    let streak = summary_repo.get_streaks().await.unwrap();
    assert_eq!(streak.current_streak, 2);
    assert_eq!(streak.total_streak, 2);

    let lifetime = summary_repo.get_life_time_summary().await.unwrap();
    assert_eq!(lifetime.session_count, 2);
    assert_eq!(lifetime.duration_sec, 3000);
    assert_eq!(lifetime.focused_day_count, 2);
    assert_eq!(lifetime.completed_task_count, 1);
    assert_eq!(lifetime.project_count, 1);

    let report = summary_repo
        .get_monthly_report(2026, 12)
        .await
        .unwrap();
    assert!(!report.calendar_view.is_empty());
}
