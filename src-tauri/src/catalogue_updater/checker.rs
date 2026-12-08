use crate::catalogue_updater::error::HarvestorError;
use crate::db::connection::establish_connection;
use crate::db::models::{CurrentResourceVersion, NewResourceVersion};
use diesel::{HasQuery, OptionalExtension, RunQueryDsl};
use semver::Version;
use serde::{Deserialize, Serialize};

static UPSTREAM_VERSION: &'static str =
    "https://raw.githubusercontent.com/Mar-7th/StarRailRes/refs/heads/master/info.json";

#[derive(Serialize, Deserialize)]
pub struct UpstreamResourceInfo {
    pub version: String,
    pub timestamp: i64,
}

pub async fn check_new_version() -> Result<Option<NewResourceVersion>, HarvestorError> {
    let upstream_info = reqwest::get(UPSTREAM_VERSION)
        .await?
        .json::<UpstreamResourceInfo>()
        .await?;

    let upstream_version = upstream_info.version;

    let connection = &mut establish_connection()?;

    let current_version_opt = CurrentResourceVersion::query()
        .first(connection)
        .optional()
        .or(Err(HarvestorError::DbConnectionError))?;
    let Some(current_version) = current_version_opt else {
        return Ok(Some(NewResourceVersion {
            timestamp: upstream_info.timestamp,
            version: upstream_version,
        }));
    };
    
    let upstream_parsed =
        Version::parse(&upstream_version).or(Err(HarvestorError::UpstreamCorrupted))?;

    let current_parsed =
        Version::parse(&current_version.version).or(Err(HarvestorError::SemVerParseError))?;

    if upstream_parsed > current_parsed {
        return Ok(Some(NewResourceVersion {
            timestamp: upstream_info.timestamp,
            version: upstream_version,
        }));
    } else {
        return Ok(None);
    }
}
