//! Data models for football-data.org v4 responses.
//!
//! Each struct declares **only** the fields the tools surface to the model.
//! Because serde ignores unknown fields when deserializing and we set
//! `skip_serializing_if = "Option::is_none"` on optionals, a single type both
//! parses the (large) upstream payload and emits a trimmed JSON projection —
//! no separate "raw" vs "output" structs to keep in sync.

use serde::{Deserialize, Serialize};

/// A compact reference to a team as it appears embedded in other objects.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamRef {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tla: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crest: Option<String>,
}

/// A compact reference to a person (player or coach).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonRef {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
}

// ---------------------------------------------------------------------------
// Competition + seasons
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Season {
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_matchday: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<TeamRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Competition {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emblem: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_season: Option<Season>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub seasons: Vec<Season>,
}

// ---------------------------------------------------------------------------
// Matches
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoreLine {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub away: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Score {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub winner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_time: Option<ScoreLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub half_time: Option<ScoreLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub regular_time: Option<ScoreLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_time: Option<ScoreLine>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalties: Option<ScoreLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Goal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minute: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub injury_time: Option<u32>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<TeamRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scorer: Option<PersonRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assist: Option<PersonRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<ScoreLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Match {
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub utc_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matchday: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_team: Option<TeamRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub away_team: Option<TeamRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<Score>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub goals: Vec<Goal>,
}

/// v4 wraps match counts in a `resultSet` object (there is no top-level
/// `count` on the matches endpoint, unlike scorers/teams).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultSet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchesResponse {
    #[serde(default)]
    pub result_set: Option<ResultSet>,
    #[serde(default)]
    pub matches: Vec<Match>,
}

// ---------------------------------------------------------------------------
// Standings
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TableRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<TeamRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played_games: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub won: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub draw: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lost: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goals_for: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goals_against: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goal_difference: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StandingGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default)]
    pub table: Vec<TableRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StandingsResponse {
    #[serde(default)]
    pub standings: Vec<StandingGroup>,
    #[serde(default)]
    pub season: Option<Season>,
}

// ---------------------------------------------------------------------------
// Scorers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scorer {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player: Option<PersonRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team: Option<TeamRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub goals: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assists: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalties: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub played_matches: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScorersResponse {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub scorers: Vec<Scorer>,
}

// ---------------------------------------------------------------------------
// Teams + squads
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquadMember {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coach {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tla: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub founded: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub club_colors: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coach: Option<Coach>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub squad: Vec<SquadMember>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamsResponse {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub teams: Vec<Team>,
}

// ---------------------------------------------------------------------------
// Persons
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Person {
    pub id: Option<u64>,
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_of_birth: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nationality: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub section: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shirt_number: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_team: Option<TeamRef>,
}

// ---------------------------------------------------------------------------
// Tests: parsing real-shaped payloads into the trimmed models.
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_competition_with_seasons() {
        let json = r#"{
            "id": 2000, "name": "FIFA World Cup", "code": "WC", "type": "CUP",
            "emblem": "https://crests.football-data.org/qatar.png",
            "currentSeason": {
                "id": 1557, "startDate": "2022-11-20", "endDate": "2022-12-18",
                "currentMatchday": 7,
                "winner": {"id": 762, "name": "Argentina", "tla": "ARG"}
            },
            "seasons": [
                {"id": 1557, "startDate": "2022-11-20", "endDate": "2022-12-18"},
                {"id": 32, "startDate": "2018-06-14", "endDate": "2018-07-15"}
            ],
            "lastUpdated": "2022-12-18T18:00:00Z"
        }"#;
        let c: Competition = serde_json::from_str(json).unwrap();
        assert_eq!(c.id, Some(2000));
        assert_eq!(c.code.as_deref(), Some("WC"));
        assert_eq!(c.seasons.len(), 2);
        let cs = c.current_season.unwrap();
        assert_eq!(cs.current_matchday, Some(7));
        assert_eq!(cs.winner.unwrap().name.as_deref(), Some("Argentina"));
    }

    #[test]
    fn parses_match_with_goals_and_score() {
        let json = r#"{
            "id": 416920, "utcDate": "2022-12-18T15:00:00Z", "status": "FINISHED",
            "matchday": 7, "stage": "FINAL", "group": null,
            "homeTeam": {"id": 762, "name": "Argentina", "tla": "ARG"},
            "awayTeam": {"id": 773, "name": "France", "tla": "FRA"},
            "score": {
                "winner": "HOME_TEAM", "duration": "PENALTY_SHOOTOUT",
                "fullTime": {"home": 3, "away": 3},
                "halfTime": {"home": 2, "away": 0},
                "penalties": {"home": 4, "away": 2}
            },
            "goals": [
                {"minute": 23, "type": "PENALTY",
                 "team": {"id": 762, "name": "Argentina"},
                 "scorer": {"id": 44, "name": "Lionel Messi"}}
            ],
            "referees": [{"id": 1, "name": "Szymon Marciniak"}]
        }"#;
        let m: Match = serde_json::from_str(json).unwrap();
        assert_eq!(m.id, Some(416920));
        assert_eq!(m.stage.as_deref(), Some("FINAL"));
        let score = m.score.unwrap();
        assert_eq!(score.penalties.unwrap().home, Some(4));
        assert_eq!(m.goals.len(), 1);
        assert_eq!(
            m.goals[0].scorer.as_ref().unwrap().name.as_deref(),
            Some("Lionel Messi")
        );
    }

    #[test]
    fn trims_unwanted_fields_on_serialize() {
        // `referees` and `lastUpdated` exist upstream but are not declared, so
        // they must be absent from our serialized projection.
        let json = r#"{
            "id": 1, "utcDate": "2022-12-18T15:00:00Z", "status": "FINISHED",
            "referees": [{"id": 1, "name": "X"}], "lastUpdated": "2022-12-18T18:00:00Z"
        }"#;
        let m: Match = serde_json::from_str(json).unwrap();
        let out = serde_json::to_value(&m).unwrap();
        assert!(out.get("referees").is_none());
        assert!(out.get("lastUpdated").is_none());
        // Optional empty fields are skipped too.
        assert!(out.get("group").is_none());
        assert_eq!(out.get("status").unwrap(), "FINISHED");
    }

    #[test]
    fn parses_matches_envelope_with_result_set() {
        // v4 puts the count under `resultSet`, not at the top level.
        let json = r#"{
            "filters": {"season": "2022"},
            "resultSet": {"count": 64, "played": 64, "first": "2022-11-20", "last": "2022-12-18"},
            "competition": {"id": 2000, "code": "WC"},
            "matches": [
                {"id": 1, "status": "FINISHED", "stage": "FINAL"},
                {"id": 2, "status": "FINISHED", "stage": "THIRD_PLACE"}
            ]
        }"#;
        let r: MatchesResponse = serde_json::from_str(json).unwrap();
        assert_eq!(r.matches.len(), 2);
        let rs = r.result_set.unwrap();
        assert_eq!(rs.count, Some(64));
        assert_eq!(rs.played, Some(64));
    }

    #[test]
    fn parses_standings_table() {
        let json = r#"{
            "season": {"id": 1557, "startDate": "2022-11-20"},
            "standings": [{
                "stage": "GROUP_STAGE", "type": "TOTAL", "group": "GROUP_A",
                "table": [{
                    "position": 1, "team": {"id": 764, "name": "Netherlands"},
                    "playedGames": 3, "won": 2, "draw": 1, "lost": 0,
                    "points": 7, "goalsFor": 5, "goalsAgainst": 1, "goalDifference": 4
                }]
            }]
        }"#;
        let s: StandingsResponse = serde_json::from_str(json).unwrap();
        assert_eq!(s.standings.len(), 1);
        let row = &s.standings[0].table[0];
        assert_eq!(row.points, Some(7));
        assert_eq!(
            row.team.as_ref().unwrap().name.as_deref(),
            Some("Netherlands")
        );
    }

    #[test]
    fn parses_scorers() {
        let json = r#"{
            "count": 1,
            "scorers": [{
                "player": {"id": 7889, "name": "Kylian Mbappé", "nationality": "France"},
                "team": {"id": 773, "name": "France"},
                "goals": 8, "assists": 2, "penalties": 2, "playedMatches": 7
            }]
        }"#;
        let s: ScorersResponse = serde_json::from_str(json).unwrap();
        assert_eq!(s.scorers.len(), 1);
        assert_eq!(s.scorers[0].goals, Some(8));
        assert_eq!(
            s.scorers[0].player.as_ref().unwrap().name.as_deref(),
            Some("Kylian Mbappé")
        );
    }

    #[test]
    fn parses_team_with_squad() {
        let json = r#"{
            "id": 762, "name": "Argentina", "tla": "ARG", "shortName": "Argentina",
            "coach": {"id": 11, "name": "Lionel Scaloni", "nationality": "Argentina"},
            "squad": [
                {"id": 44, "name": "Lionel Messi", "position": "Offence",
                 "dateOfBirth": "1987-06-24", "nationality": "Argentina"}
            ],
            "runningCompetitions": [{"id": 2000, "name": "FIFA World Cup"}]
        }"#;
        let t: Team = serde_json::from_str(json).unwrap();
        assert_eq!(t.squad.len(), 1);
        assert_eq!(
            t.coach.as_ref().unwrap().name.as_deref(),
            Some("Lionel Scaloni")
        );
        // Undeclared `runningCompetitions` must be dropped on re-serialize.
        let out = serde_json::to_value(&t).unwrap();
        assert!(out.get("runningCompetitions").is_none());
    }

    #[test]
    fn parses_person() {
        let json = r#"{
            "id": 44, "name": "Lionel Messi", "firstName": "Lionel", "lastName": "Messi",
            "dateOfBirth": "1987-06-24", "nationality": "Argentina",
            "section": "Offence", "position": "Centre-Forward", "shirtNumber": 10,
            "currentTeam": {"id": 762, "name": "Argentina"}
        }"#;
        let p: Person = serde_json::from_str(json).unwrap();
        assert_eq!(p.shirt_number, Some(10));
        assert_eq!(p.current_team.unwrap().name.as_deref(), Some("Argentina"));
    }
}
