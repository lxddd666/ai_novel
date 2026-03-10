use sea_orm::entity::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "outline")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i64,
    pub novel_id: i64,
    pub chapter_id: Option<i64>,
    pub title: Option<String>,
    pub map_name: Option<String>,
    pub summary: Option<String>,
    pub plot_points: Option<String>,
    pub turning_point: Option<String>,
    pub characters_involved: Option<String>,
    pub items_involved: Option<String>,
    pub character_growth: Option<String>,
    pub status: i8,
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
