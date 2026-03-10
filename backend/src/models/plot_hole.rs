use sea_orm::entity::prelude::*;
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "plot_hole")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = true)]
    pub id: i64,
    pub outline_id: i64,
    pub title: String,
    pub description: Option<String>,
    pub status: i8,
    pub filled_at: Option<DateTime>,
    pub related_outline_id: Option<i64>,
    pub created_at: DateTime,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::outline::Entity",
        from = "Column::OutlineId",
        to = "super::outline::Column::Id"
    )]
    Outline,
}

impl ActiveModelBehavior for ActiveModel {}
