use std::{collections::HashMap, fmt::Display};

use serde::Deserialize;
use tokio::fs::write;

use crate::{catalogue_updater::error::HarvestorError, db::models::Item};

static UPSTREAM_CHARACTERS: &'static str =
    "https://raw.githubusercontent.com/Mar-7th/StarRailRes/refs/heads/master/index_min/en/characters.json";

static UPSTREAM_LIGHTCONES: &'static str =
    "https://raw.githubusercontent.com/Mar-7th/StarRailRes/refs/heads/master/index_min/en/light_cones.json";

#[derive(Clone)]
pub enum HarvestType {
    Character,
    Lightcone,
}

impl Display for HarvestType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HarvestType::Character => write!(f, "character"),
            HarvestType::Lightcone => write!(f, "lightcone"),
        }
    }
}

impl HarvestType {
    pub const ALL: [Self; 2] = [Self::Character, Self::Lightcone];

    pub fn url(&self) -> &'static str {
        match self {
            HarvestType::Character => UPSTREAM_CHARACTERS,
            HarvestType::Lightcone => UPSTREAM_LIGHTCONES,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct UpstreamItem {
    pub id: String,
    pub name: String,
    pub rarity: i32,
    pub icon: String,
}

impl UpstreamItem {
    pub fn into_new_item(self, harvest_type: &HarvestType) -> Item {
        Item {
            id: self.id,
            name: self.name,
            rarity: self.rarity,
            icon_path: self.icon,
            item_type: harvest_type.to_string(),
        }
    }
}

pub async fn fetch_items(harvest_type: HarvestType) -> Result<Vec<Item>, HarvestorError> {
    let items = reqwest::get(harvest_type.url())
        .await?
        .error_for_status()?
        .json::<HashMap<String, UpstreamItem>>()
        .await?;

    Ok(items
        .into_values()
        .map(|val| val.into_new_item(&harvest_type))
        .collect())
}
