use std::env;
use sea_orm::{DatabaseConnection, ConnectionTrait};

#[tokio::main]
async fn main() {
    // Get the database connection from environment
    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db = sea_orm::Database::connect(&db_url).await.unwrap();
    
    // Run all migrations
    migrate_database(&db).await;
    
    println!("Migrations completed successfully!");
}

async fn migrate_database(db: &DatabaseConnection) {
    // Create users table
    let _ = db.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            email TEXT NOT NULL,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        )"
    ).await;
    
    // Create media table
    let _ = db.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS media (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            description TEXT,
            release_year INTEGER,
            media_type TEXT NOT NULL,
            poster_url TEXT,
            backdrop_url TEXT,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
        )"
    ).await;
    
    // Create tracking table
    let _ = db.execute_unprepared(
        "CREATE TABLE IF NOT EXISTS tracking (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            user_id INTEGER NOT NULL,
            media_id INTEGER NOT NULL,
            status TEXT NOT NULL,
            rating INTEGER,
            notes TEXT,
            progress INTEGER,
            started_at DATETIME,
            completed_at DATETIME,
            created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE,
            FOREIGN KEY (media_id) REFERENCES media (id) ON DELETE CASCADE
        )"
    ).await;
}