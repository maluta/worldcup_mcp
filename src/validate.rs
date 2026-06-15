//! Pure input-validation helpers shared by the tools.
//!
//! These functions never touch the network, which makes them trivial to unit
//! test and keeps the tool methods focused on orchestration. Every function
//! returns [`AppError::Validation`] with a message aimed at the calling model.

use crate::error::{AppError, Result};

/// football-data.org resource ids are positive integers. Reject anything else.
pub fn validate_id(id: i64, what: &str) -> Result<u64> {
    if id <= 0 {
        return Err(AppError::validation(format!(
            "{what} id must be a positive integer, got {id}"
        )));
    }
    Ok(id as u64)
}

/// A World Cup season is identified by its starting year (e.g. 2022 for the
/// Qatar World Cup). The first World Cup was 1930; we cap the upper bound
/// generously to allow future editions.
pub fn validate_season(year: i64) -> Result<u32> {
    if !(1930..=2100).contains(&year) {
        return Err(AppError::validation(format!(
            "season must be a World Cup starting year between 1930 and 2100, got {year}"
        )));
    }
    Ok(year as u32)
}

/// The `limit` argument for top scorers. The API accepts up to 100; we keep the
/// same ceiling and require at least 1.
pub fn validate_limit(limit: i64) -> Result<u32> {
    if !(1..=100).contains(&limit) {
        return Err(AppError::validation(format!(
            "limit must be between 1 and 100, got {limit}"
        )));
    }
    Ok(limit as u32)
}

/// Valid match status values in the football-data.org v4 API.
pub const MATCH_STATUSES: &[&str] = &[
    "SCHEDULED",
    "TIMED",
    "IN_PLAY",
    "PAUSED",
    "FINISHED",
    "SUSPENDED",
    "POSTPONED",
    "CANCELLED",
    "AWARDED",
];

/// Validate and normalise a match status filter to upper case.
pub fn validate_status(status: &str) -> Result<String> {
    let upper = status.trim().to_uppercase();
    if MATCH_STATUSES.contains(&upper.as_str()) {
        Ok(upper)
    } else {
        Err(AppError::validation(format!(
            "status must be one of {:?}, got {status:?}",
            MATCH_STATUSES
        )))
    }
}

/// Valid competition stages for the World Cup in the v4 API.
pub const MATCH_STAGES: &[&str] = &[
    "GROUP_STAGE",
    "LAST_16",
    "QUARTER_FINALS",
    "SEMI_FINALS",
    "THIRD_PLACE",
    "FINAL",
    "PRELIMINARY_ROUND",
    "PLAYOFFS",
];

/// Validate and normalise a stage filter to upper case.
pub fn validate_stage(stage: &str) -> Result<String> {
    let upper = stage.trim().to_uppercase();
    if MATCH_STAGES.contains(&upper.as_str()) {
        Ok(upper)
    } else {
        Err(AppError::validation(format!(
            "stage must be one of {:?}, got {stage:?}",
            MATCH_STAGES
        )))
    }
}

/// Validate a `YYYY-MM-DD` date string without pulling in a date library.
///
/// We check the structural shape and plausible calendar ranges; the API does
/// the authoritative validation, so this only needs to catch obvious mistakes.
pub fn validate_date(date: &str) -> Result<String> {
    let d = date.trim();
    let parts: Vec<&str> = d.split('-').collect();
    let invalid =
        || AppError::validation(format!("date must be in YYYY-MM-DD format, got {date:?}"));

    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err(invalid());
    }
    let year: u32 = parts[0].parse().map_err(|_| invalid())?;
    let month: u32 = parts[1].parse().map_err(|_| invalid())?;
    let day: u32 = parts[2].parse().map_err(|_| invalid())?;

    if !(1900..=2100).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(AppError::validation(format!(
            "date {date:?} is out of range (expected YYYY-MM-DD with sensible values)"
        )));
    }
    Ok(d.to_string())
}

/// A positive matchday number.
pub fn validate_matchday(matchday: i64) -> Result<u32> {
    if matchday <= 0 {
        return Err(AppError::validation(format!(
            "matchday must be a positive integer, got {matchday}"
        )));
    }
    Ok(matchday as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_must_be_positive() {
        assert_eq!(validate_id(57, "team").unwrap(), 57);
        assert!(validate_id(0, "team").is_err());
        assert!(validate_id(-3, "team").is_err());
    }

    #[test]
    fn seasons_are_bounded_years() {
        assert_eq!(validate_season(2022).unwrap(), 2022);
        assert_eq!(validate_season(1930).unwrap(), 1930);
        assert!(validate_season(1929).is_err());
        assert!(validate_season(3000).is_err());
    }

    #[test]
    fn limit_is_one_to_hundred() {
        assert_eq!(validate_limit(10).unwrap(), 10);
        assert_eq!(validate_limit(1).unwrap(), 1);
        assert_eq!(validate_limit(100).unwrap(), 100);
        assert!(validate_limit(0).is_err());
        assert!(validate_limit(101).is_err());
    }

    #[test]
    fn status_is_normalised_and_checked() {
        assert_eq!(validate_status("finished").unwrap(), "FINISHED");
        assert_eq!(validate_status("  In_Play ").unwrap(), "IN_PLAY");
        assert!(validate_status("done").is_err());
    }

    #[test]
    fn stage_is_normalised_and_checked() {
        assert_eq!(validate_stage("final").unwrap(), "FINAL");
        assert_eq!(validate_stage("Quarter_Finals").unwrap(), "QUARTER_FINALS");
        assert!(validate_stage("round_of_32").is_err());
    }

    #[test]
    fn dates_must_be_iso_like() {
        assert_eq!(validate_date("2022-11-20").unwrap(), "2022-11-20");
        assert!(validate_date("2022-11-20T00:00").is_err());
        assert!(validate_date("2022/11/20").is_err());
        assert!(validate_date("22-11-20").is_err());
        assert!(validate_date("2022-13-20").is_err());
        assert!(validate_date("2022-11-32").is_err());
    }

    #[test]
    fn matchday_must_be_positive() {
        assert_eq!(validate_matchday(3).unwrap(), 3);
        assert!(validate_matchday(0).is_err());
        assert!(validate_matchday(-1).is_err());
    }
}
