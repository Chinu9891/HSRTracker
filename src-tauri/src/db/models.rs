use chrono::{NaiveDateTime};
use diesel::prelude::*;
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

#[derive(HasQuery)]
#[diesel(table_name = schema::items)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub rarity: i32,
    pub item_type: String,
    pub icon_path: String,
}

#[derive(Insertable)]
#[diesel(table_name = schema::items)]
pub struct NewItem {
    pub name: String,
    pub rarity: i32,
    pub item_type: String,
    pub icon_path: String,
}