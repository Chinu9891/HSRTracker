use chrono::{NaiveDateTime};
use diesel::prelude::*;
use serde::Deserialize;
use crate::db::schema;

#[derive(HasQuery)]
#[diesel(table_name = schema::pulls)]
pub struct Pull {
    pub id: i32,
    pub item_id: String,
    pub obtained_at: NaiveDateTime
}

#[derive(Insertable)]
#[diesel(table_name = schema::pulls)]
pub struct NewPull {
    pub item_id: String,
    pub obtained_at: NaiveDateTime
}

#[derive(HasQuery, Insertable, Debug, Deserialize)]
#[diesel(table_name = schema::items)]
#[diesel(treat_none_as_default_value = false)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub rarity: i32,
    pub item_type: String,
    pub icon_path: String,
}

#[derive(HasQuery)]
#[diesel(table_name = schema::current_resource_version)]
pub struct CurrentResourceVersion {
    pub id: i32,
    pub timestamp: i64,
    pub version: String
}

#[derive(Insertable, AsChangeset)]
#[diesel(table_name = schema::current_resource_version)]
pub struct NewResourceVersion {
    pub timestamp: i64,
    pub version: String
}