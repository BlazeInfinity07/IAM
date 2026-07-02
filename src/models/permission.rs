use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::NaiveDateTime;

#[derive(sqlx::FromRow, Serialize, Deserialize)]
pub struct Permission {
    pub id: Uuid,                  
    pub name: String,              
    pub description: Option<String>, 
    pub created_at: NaiveDateTime, 
}