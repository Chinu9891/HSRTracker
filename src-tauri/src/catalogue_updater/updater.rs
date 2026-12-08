use diesel::upsert::excluded;
use diesel::{insert_into, prelude::*};
use tauri::AppHandle;

use crate::catalogue_updater::checker::check_new_version;
use crate::catalogue_updater::error::HarvestorError;
use crate::catalogue_updater::harvestor::{fetch_items, HarvestType};
use crate::db::connection::establish_connection;
use crate::db::models::Item;
use crate::db::schema::{current_resource_version, items};

pub async fn check_and_update(app: &AppHandle) -> Result<(), HarvestorError> {
    let Some(new_version) = check_new_version().await? else {
        return Ok(());
    };

    let characters = fetch_items(HarvestType::Character).await?;
    let lightcones = fetch_items(HarvestType::Lightcone).await?;

    let conn = &mut establish_connection()?;

    conn.transaction(|conn| {
        batch_insert_items(conn, characters)?;
        batch_insert_items(conn, lightcones)?;

        insert_into(current_resource_version::table)
            .values(&new_version)
            .on_conflict(current_resource_version::id)
            .do_update()
            .set(&new_version)
            .execute(conn)?;
        Ok::<(), HarvestorError>(())
    })?;

    Ok(())
}

fn batch_insert_items(conn: &mut SqliteConnection, items: Vec<Item>) -> Result<(), HarvestorError> {
    insert_into(items::table)
        .values(&items)
        .on_conflict(items::id)
        .do_update()
        .set((
            items::name.eq(excluded(items::name)),
            items::rarity.eq(excluded(items::rarity)),
            items::item_type.eq(excluded(items::item_type)),
            items::icon_path.eq(excluded(items::icon_path)),
        ))
        .execute(conn)?;

    Ok(())
}
