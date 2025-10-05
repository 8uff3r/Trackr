use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use sea_orm::{ActiveModelTrait, EntityTrait};
use serde::{Deserialize, Serialize};

use crate::{SharedState, entity::user, error::AppError};

#[derive(Deserialize)]
pub struct CreateUser {
    name: String,
    email: String,
}

#[derive(Serialize)]
pub struct User {
    id: i32,
    name: String,
    email: String,
}

pub fn users_router() -> Router<SharedState> {
    Router::new()
        .route("/users", post(create_user))
        .route("/users", get(list_users))
        .route("/users/{id}", get(get_user))
}

pub async fn create_user(
    State(state): State<SharedState>,
    Json(payload): Json<CreateUser>,
) -> Result<(StatusCode, Json<User>), AppError> {
    let user_model = user::ActiveModel {
        name: sea_orm::Set(payload.name),
        email: sea_orm::Set(payload.email),
        created_at: sea_orm::Set(chrono::Utc::now().naive_utc()),
        ..Default::default()
    };

    let user = user_model.insert(&state.db).await?;

    Ok((
        StatusCode::CREATED,
        Json(User {
            id: user.id,
            name: user.name,
            email: user.email,
        }),
    ))
}

pub async fn list_users(State(state): State<SharedState>) -> Result<Json<Vec<User>>, AppError> {
    let users = user::Entity::find()
        .all(&state.db)
        .await?
        .into_iter()
        .map(|u| User {
            id: u.id,
            name: u.name,
            email: u.email,
        })
        .collect();

    Ok(Json(users))
}

pub async fn get_user(
    State(state): State<SharedState>,
    axum::extract::Path(id): axum::extract::Path<i32>,
) -> Result<Json<User>, AppError> {
    let user = user::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or_else(|| anyhow::anyhow!("User not found"))?;

    Ok(Json(User {
        id: user.id,
        name: user.name,
        email: user.email,
    }))
}

