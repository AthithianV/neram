use sqlx::SqlitePool;

use crate::models::projects::{
    CreateProjectModel, MinimalProjectModel, Projects, ReadProjectModel,
};
use crate::time::now;

pub struct ProjectRepository<'a> {
    db: &'a SqlitePool,
}

impl<'a> ProjectRepository<'a> {
    pub fn new(db: &'a SqlitePool) -> Self {
        Self { db }
    }

    pub async fn create(&self, project: &CreateProjectModel) -> anyhow::Result<Projects> {
        let current_time = now();
        let created = sqlx::query_as::<_, Projects>(
            "INSERT INTO projects (title, description, icon, color, started_at, created_at, updated_at) \
             VALUES (?, ?, ?, ?, ?, ?, ?) \
             RETURNING id, title, description, icon, color, started_at, created_at, updated_at",
        )
        .bind(&project.title)
        .bind(&project.description)
        .bind(&project.icon)
        .bind(&project.color)
        .bind(project.started_at)
        .bind(current_time)
        .bind(current_time)
        .fetch_one(self.db)
        .await?;

        Ok(created)
    }

    pub async fn find_by_id(&self, id: i32) -> anyhow::Result<Option<ReadProjectModel>> {
        let project = sqlx::query_as::<_, ReadProjectModel>(
            "SELECT id, title, description, icon, color, started_at \
             FROM projects WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.db)
        .await?;

        Ok(project)
    }

    pub async fn find_all(&self) -> anyhow::Result<Vec<MinimalProjectModel>> {
        let projects = sqlx::query_as::<_, MinimalProjectModel>(
            "SELECT id, title, icon, color \
             FROM projects \
             ORDER BY started_at DESC",
        )
        .fetch_all(self.db)
        .await?;

        Ok(projects)
    }

    pub async fn update(
        &self,
        project: &CreateProjectModel,
        project_id: i32,
    ) -> anyhow::Result<()> {
        let current_time = now();
        let result = sqlx::query(
            "UPDATE projects \
             SET title = ?, description = ?, icon = ?, color = ?, started_at = ?, updated_at = ? \
             WHERE id = ?",
        )
        .bind(&project.title)
        .bind(&project.description)
        .bind(&project.icon)
        .bind(&project.color)
        .bind(project.started_at)
        .bind(current_time)
        .bind(project_id)
        .execute(self.db)
        .await?;

        if result.rows_affected() == 0 {
            anyhow::bail!("Project not found: {}", project_id);
        }

        Ok(())
    }

    pub async fn delete(&self, id: i32) -> anyhow::Result<u64> {
        let mut tx = self.db.begin().await?;

        sqlx::query("DELETE FROM sessions WHERE project_id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("DELETE FROM tasks WHERE project_id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;

        // Clear default_project before deleting so ON DELETE CASCADE doesn't remove the pomodoro row.
        sqlx::query("UPDATE pomodoro SET default_project = NULL WHERE default_project = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;

        let result = sqlx::query("DELETE FROM projects WHERE id = ?")
            .bind(id)
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        Ok(result.rows_affected())
    }
}
