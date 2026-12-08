use diesel::prelude::*;
use dotenvy::dotenv;
use std::env;

use crate::catalogue_updater::error::HarvestorError;

pub fn establish_connection() -> Result<SqliteConnection, HarvestorError> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    SqliteConnection::establish(&database_url).map_err(|_| HarvestorError::DbConnectionError)
}