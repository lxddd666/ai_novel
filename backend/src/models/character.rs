use sea_orm::entity::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "character")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i64,
    pub novel_id: i64,
    pub name: String,
    pub avatar_url: Option<String>,
    pub personality: Option<String>,
    pub background: Option<String>,
    pub relation_to_main: Option<String>,
    pub current_location: Option<String>,
    pub is_dead: bool,
    pub has_future_plot: bool,
    pub character_arc: Option<String>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::novel::Entity",
        from = "Column::NovelId",
        to = "super::novel::Column::Id"
    )]
    Novel,
}

impl ActiveModelBehavior for ActiveModel {}
