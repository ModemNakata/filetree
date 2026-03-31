use crate::entities::users;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileDetail {
    pub name: String,
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "files")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub url_base62: Option<String>,
    pub dir_uuid4: Uuid,
    pub files: Option<Json>,
    pub user_id: i32,
    pub created_at: DateTimeUtc,
    #[sea_orm(default_value = "false")]
    pub is_private: bool,
    #[sea_orm(default_value = "false")]
    pub short_url_enabled: bool,
    #[sea_orm(default_value = "0")]
    pub files_count: i32,
    #[sea_orm(default_value = "0")]
    pub total_size: i64,
    #[sea_orm(default_value = "0")]
    pub views: i32,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "users::Entity",
        from = "Column::UserId",
        to = "users::Column::Id"
    )]
    User,
}

impl Related<users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::User.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
