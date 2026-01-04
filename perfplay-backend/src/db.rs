use anyhow::Result;
use sqlx::{sqlite::SqliteConnectOptions, SqlitePool};
use crate::models::{User, UserAuth};

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(db_url: &str) -> Result<Self> {
        let options = SqliteConnectOptions::new()
            .filename(db_url)
            .create_if_missing(true);
        let pool = SqlitePool::connect_with(options).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                username TEXT NOT NULL UNIQUE,
                password TEXT NOT NULL,
                wins INTEGER DEFAULT 0,
                losses INTEGER DEFAULT 0,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );
            "#
        )
        .execute(&pool)
        .await?;

        Ok(Database { pool })
    }

    pub async fn create_user(&self, auth: &UserAuth) -> Result<User> {
        let user_id = uuid::Uuid::new_v4().to_string();
        sqlx::query("INSERT INTO users (id, username, password) VALUES (?, ?, ?)")
            .bind(&user_id)
            .bind(&auth.username)
            .bind(&auth.password)
            .execute(&self.pool)
            .await?;

        sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = ?")
            .bind(&user_id)
            .fetch_one(&self.pool)
            .await
            .map_err(Into::into)
    }

    pub async fn verify_user(&self, auth: &UserAuth) -> Result<Option<User>> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ? AND password = ?")
            .bind(&auth.username)
            .bind(&auth.password)
            .fetch_optional(&self.pool)
            .await
            .map_err(Into::into)
    }

    pub async fn record_win(&self, user_id: &str) -> Result<()> {
        sqlx::query("UPDATE users SET wins = wins + 1 WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn record_loss(&self, user_id: &str) -> Result<()> {
        sqlx::query("UPDATE users SET losses = losses + 1 WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn get_user_stats(&self, username: &str) -> Result<Option<User>> {
        sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(&self.pool)
            .await
            .map_err(Into::into)
    }
}