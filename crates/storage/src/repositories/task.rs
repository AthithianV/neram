use sqlx::SqlitePool;

use crate::models::tasks::{CreateTaskModel, ReadTaskModel, Tasks};
use crate::time::now;

pub struct TaskRepository<'a> {
    db: &'a SqlitePool,
}

impl<'a> TaskRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn create(&self, task: &CreateTaskModel) -> anyhow::Result<Tasks> {
        let current_time = now();
        let priority = task.priority.as_deref().unwrap_or("LOW");

        let created = sqlx::query_as::<_, Tasks>(
            "INSERT INTO tasks \
             (title, description, project_id, status, priority, deadline, started_at, \
              completed_at, estimated_time, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             RETURNING id, title, description, project_id, status, priority, deadline, \
             started_at, completed_at, estimated_time, created_at, updated_at",
        )
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.project_id)
        .bind(&task.status)
        .bind(priority)
        .bind(task.deadline)
        .bind(task.started_at)
        .bind(task.completed_at)
        .bind(task.estimated_time)
        .bind(current_time)
        .bind(current_time)
        .fetch_one(self.db)
        .await?;

        Ok(created)
    }

    pub async fn find_by_id(&self, task_id: i32) -> anyhow::Result<Option<ReadTaskModel>> {
        let task = sqlx::query_as::<_, ReadTaskModel>(
            "SELECT t.id, t.title, t.description, t.project_id, t.status, t.priority, \
             t.deadline, t.started_at, t.completed_at, t.estimated_time, \
             t.created_at, t.updated_at, \
             SUM(s.session_duration_sec) AS total_duration_sec \
             FROM tasks t \
             LEFT JOIN sessions s ON s.task_id = t.id \
             WHERE t.id = ? \
             GROUP BY t.id",
        )
        .bind(task_id)
        .fetch_optional(self.db)
        .await?;

        Ok(task)
    }

    pub async fn find_all(
        &self,
        project_id: Option<i32>,
        status: Option<String>,
    ) -> anyhow::Result<Vec<ReadTaskModel>> {
        let tasks = sqlx::query_as::<_, ReadTaskModel>(
            "SELECT t.id, t.title, t.description, t.project_id, t.status, t.priority, \
             t.deadline, t.started_at, t.completed_at, t.estimated_time, \
             t.created_at, t.updated_at, \
             SUM(CASE WHEN s.end_time IS NOT NULL THEN s.session_duration_sec ELSE NULL END) AS total_duration_sec \
             FROM tasks t \
             LEFT JOIN sessions s ON s.task_id = t.id \
             WHERE (?1 IS NULL OR t.project_id = ?1) \
               AND (?2 IS NULL OR t.status = ?2) \
             GROUP BY t.id \
             ORDER BY \
               t.deadline IS NULL ASC, \
               t.deadline ASC, \
               CASE t.priority \
                 WHEN 'CRITICAL' THEN 1 \
                 WHEN 'HIGH' THEN 2 \
                 WHEN 'MEDIUM' THEN 3 \
                 WHEN 'LOW' THEN 4 \
                 ELSE 5 \
               END ASC, \
               t.updated_at DESC",
        )
        .bind(project_id)
        .bind(status)
        .fetch_all(self.db)
        .await?;

        Ok(tasks)
    }

    pub async fn update(&self, task_id: i32, task: &CreateTaskModel) -> anyhow::Result<()> {
        let current_time = now();
        let priority = task.priority.as_deref().unwrap_or("LOW");

        let result = sqlx::query(
            "UPDATE tasks SET \
             title = ?, description = ?, project_id = ?, status = ?, priority = ?, \
             deadline = ?, started_at = ?, completed_at = ?, estimated_time = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(&task.title)
        .bind(&task.description)
        .bind(task.project_id)
        .bind(&task.status)
        .bind(priority)
        .bind(task.deadline)
        .bind(task.started_at)
        .bind(task.completed_at)
        .bind(task.estimated_time)
        .bind(current_time)
        .bind(task_id)
        .execute(self.db)
        .await?;

        if result.rows_affected() == 0 {
            anyhow::bail!("Task not found: {}", task_id);
        }

        Ok(())
    }

    pub async fn delete(&self, id: i32, should_delete_sessions: bool) -> anyhow::Result<u64> {
        let mut tx = self.db.begin().await?;

        if should_delete_sessions {
            sqlx::query("DELETE FROM sessions WHERE task_id = ?")
                .bind(id)
                .execute(&mut *tx)
                .await?;
        } else {
            sqlx::query("UPDATE sessions SET task_id = NULL WHERE task_id = ?")
                .bind(id)
                .execute(&mut *tx)
                .await?;
        }

        let result = sqlx::query("DELETE FROM tasks WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        Ok(result.rows_affected())
    }
}
