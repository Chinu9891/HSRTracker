use std::{error::Error, fmt::Display};

#[derive(Debug)]
pub enum HarvestorError {
    HttpError(reqwest::Error),
    UpstreamCorrupted,
    SemVerParseError,
    DbConnectionError,
    DbError(diesel::result::Error)
}

impl Display for HarvestorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HarvestorError::DbConnectionError => write!(f, "Error while querying DB"),
            HarvestorError::HttpError(e) => write!(f, "Error while requesting upstream resources: {}", e),
            HarvestorError::SemVerParseError => write!(f, "Error while parsing the version"),
            HarvestorError::UpstreamCorrupted => write!(f, "Failed to decode upstream resources"),
            HarvestorError::DbError(e) => write!(f, "Db error: {}", e),
        }
    }
}

impl Error for HarvestorError {}

impl From<diesel::result::Error> for HarvestorError {
    fn from(value: diesel::result::Error) -> Self {
        Self::DbError(value)
    }
}

impl From<reqwest::Error> for HarvestorError {
    fn from(value: reqwest::Error) -> Self {
        if value.is_decode() {
            Self::UpstreamCorrupted
        } else {
            Self::HttpError(value)
        }
    }
}