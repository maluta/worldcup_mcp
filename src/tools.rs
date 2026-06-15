//! The MCP server surface: one struct, nine tools.
//!
//! `#[tool_router]` turns the annotated methods into a routing table; each tool
//! validates its typed input, performs a single upstream call through the
//! shared [`FootballClient`], and returns a trimmed JSON projection of the
//! result. World Cup data all lives under the `WC` competition code.

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, Content, Implementation, ProtocolVersion, ServerCapabilities, ServerInfo,
};
use rmcp::{schemars, tool, tool_handler, tool_router, ErrorData as McpError, ServerHandler};
use serde::{Deserialize, Serialize};

use crate::client::FootballClient;
use crate::error::AppError;
use crate::models::{
    Competition, Match, MatchesResponse, Person, ScorersResponse, StandingsResponse, Team,
    TeamsResponse,
};
use crate::validate;

/// World Cup competition code in the football-data.org API.
const WC: &str = "WC";

// ---------------------------------------------------------------------------
// Tool parameter schemas. Field doc comments become the JSON-schema property
// descriptions the calling model sees.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListMatchesParams {
    /// World Cup edition by starting year (e.g. 2022 for Qatar). Defaults to the current/most recent season.
    pub season: Option<i64>,
    /// Competition stage filter, e.g. GROUP_STAGE, LAST_16, QUARTER_FINALS, SEMI_FINALS, THIRD_PLACE, FINAL.
    pub stage: Option<String>,
    /// Match status filter: SCHEDULED, TIMED, IN_PLAY, PAUSED, FINISHED, SUSPENDED, POSTPONED, CANCELLED, AWARDED.
    pub status: Option<String>,
    /// Inclusive start of a date range, formatted YYYY-MM-DD.
    pub date_from: Option<String>,
    /// Inclusive end of a date range, formatted YYYY-MM-DD.
    pub date_to: Option<String>,
    /// Matchday number filter (positive integer).
    pub matchday: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetMatchParams {
    /// football-data.org match id (positive integer).
    pub match_id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetStandingsParams {
    /// World Cup edition by starting year (e.g. 2022). Defaults to the most recent season.
    pub season: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetTopScorersParams {
    /// World Cup edition by starting year (e.g. 2022). Defaults to the most recent season.
    pub season: Option<i64>,
    /// Maximum number of scorers to return, 1..=100. Defaults to 10.
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ListTeamsParams {
    /// World Cup edition by starting year (e.g. 2022). Defaults to the most recent season.
    pub season: Option<i64>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetTeamParams {
    /// football-data.org team id (positive integer).
    pub team_id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetPersonParams {
    /// football-data.org person id — a player or coach (positive integer).
    pub person_id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct GetMatchGoalsParams {
    /// football-data.org match id (positive integer).
    pub match_id: i64,
}

// ---------------------------------------------------------------------------
// The server.
// ---------------------------------------------------------------------------

/// MCP server exposing FIFA World Cup statistics.
#[derive(Clone)]
pub struct WorldCupServer {
    client: FootballClient,
    tool_router: ToolRouter<Self>,
}

impl WorldCupServer {
    /// Build the server around an already-configured API client.
    pub fn new(client: FootballClient) -> Self {
        Self {
            client,
            tool_router: Self::tool_router(),
        }
    }

    /// Fetch a path and deserialize it, surfacing any error as [`AppError`].
    async fn fetch<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, AppError> {
        let body = self.client.get(path, query).await?;
        Ok(serde_json::from_str(&body)?)
    }
}

/// Serialize any value into a pretty-printed JSON tool result.
fn json_result<T: Serialize>(value: &T) -> Result<CallToolResult, McpError> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| McpError::internal_error(format!("failed to serialize result: {e}"), None))?;
    Ok(CallToolResult::success(vec![Content::text(text)]))
}

#[tool_router]
impl WorldCupServer {
    #[tool(
        description = "Get FIFA World Cup competition metadata, the current season, and the list of \
                       available seasons (each with its id and start year). Call this first to \
                       discover which season ids/years exist before querying matches, standings, \
                       scorers, or teams."
    )]
    async fn get_world_cup_info(&self) -> Result<CallToolResult, McpError> {
        let competition: Competition = self.fetch(&format!("/competitions/{WC}"), &[]).await?;
        json_result(&competition)
    }

    #[tool(
        description = "List World Cup matches, optionally filtered by season (start year), stage, \
                       status, a YYYY-MM-DD date range, and/or matchday. Returns each match with \
                       teams, score, stage and status."
    )]
    async fn list_matches(
        &self,
        Parameters(params): Parameters<ListMatchesParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut query: Vec<(&str, String)> = Vec::new();

        if let Some(season) = params.season {
            query.push(("season", validate::validate_season(season)?.to_string()));
        }
        if let Some(stage) = params.stage.as_deref() {
            query.push(("stage", validate::validate_stage(stage)?));
        }
        if let Some(status) = params.status.as_deref() {
            query.push(("status", validate::validate_status(status)?));
        }
        if let Some(date_from) = params.date_from.as_deref() {
            query.push(("dateFrom", validate::validate_date(date_from)?));
        }
        if let Some(date_to) = params.date_to.as_deref() {
            query.push(("dateTo", validate::validate_date(date_to)?));
        }
        if let Some(matchday) = params.matchday {
            query.push((
                "matchday",
                validate::validate_matchday(matchday)?.to_string(),
            ));
        }

        let resp: MatchesResponse = self
            .fetch(&format!("/competitions/{WC}/matches"), &query)
            .await?;
        json_result(&serde_json::json!({
            // `count` reflects the matches actually returned; `resultSet` carries
            // the upstream totals (count/played/date span) when present.
            "count": resp.matches.len(),
            "resultSet": resp.result_set,
            "matches": resp.matches,
        }))
    }

    #[tool(
        description = "Get full detail for a single match by its id: teams, status, stage, the \
                       full/half/extra-time and penalty scores, and the list of goals with scorers."
    )]
    async fn get_match(
        &self,
        Parameters(params): Parameters<GetMatchParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = validate::validate_id(params.match_id, "match")?;
        let m: Match = self.fetch(&format!("/matches/{id}"), &[]).await?;
        json_result(&m)
    }

    #[tool(
        description = "Get the group-stage standings (tables) for a World Cup season. Each group \
                       lists teams with played/won/draw/lost, points, goals for/against and goal \
                       difference. Season is the start year (e.g. 2022); defaults to the most recent."
    )]
    async fn get_standings(
        &self,
        Parameters(params): Parameters<GetStandingsParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(season) = params.season {
            query.push(("season", validate::validate_season(season)?.to_string()));
        }
        let resp: StandingsResponse = self
            .fetch(&format!("/competitions/{WC}/standings"), &query)
            .await?;
        json_result(&serde_json::json!({
            "season": resp.season,
            "standings": resp.standings,
        }))
    }

    #[tool(
        description = "Get the top scorers for a World Cup season, sorted by goals. Each entry has \
                       the player, their team, goals, assists, penalties and matches played. \
                       Optional `limit` (1..=100, default 10); season is the start year (default most recent)."
    )]
    async fn get_top_scorers(
        &self,
        Parameters(params): Parameters<GetTopScorersParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(season) = params.season {
            query.push(("season", validate::validate_season(season)?.to_string()));
        }
        let limit = validate::validate_limit(params.limit.unwrap_or(10))?;
        query.push(("limit", limit.to_string()));

        let resp: ScorersResponse = self
            .fetch(&format!("/competitions/{WC}/scorers"), &query)
            .await?;
        json_result(&serde_json::json!({
            "count": resp.count,
            "scorers": resp.scorers,
        }))
    }

    #[tool(
        description = "List the teams participating in a World Cup season (start year, e.g. 2022; \
                       defaults to the most recent). Returns each team's id, name, short name and TLA."
    )]
    async fn list_teams(
        &self,
        Parameters(params): Parameters<ListTeamsParams>,
    ) -> Result<CallToolResult, McpError> {
        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(season) = params.season {
            query.push(("season", validate::validate_season(season)?.to_string()));
        }
        let resp: TeamsResponse = self
            .fetch(&format!("/competitions/{WC}/teams"), &query)
            .await?;
        json_result(&serde_json::json!({
            "count": resp.count,
            "teams": resp.teams,
        }))
    }

    #[tool(
        description = "Get detail for a single team by id, including its coach and full squad \
                       (each player's id, name, position, date of birth and nationality)."
    )]
    async fn get_team(
        &self,
        Parameters(params): Parameters<GetTeamParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = validate::validate_id(params.team_id, "team")?;
        let team: Team = self.fetch(&format!("/teams/{id}"), &[]).await?;
        json_result(&team)
    }

    #[tool(
        description = "Get detail for a single person (player or coach) by id: name, date of birth, \
                       nationality, position, shirt number and current team."
    )]
    async fn get_person(
        &self,
        Parameters(params): Parameters<GetPersonParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = validate::validate_id(params.person_id, "person")?;
        let person: Person = self.fetch(&format!("/persons/{id}"), &[]).await?;
        json_result(&person)
    }

    #[tool(
        description = "Get just the goals for a single match by id: a focused timeline of who scored \
                       (and assisted), when, and the goal type, plus the final score. Use this when \
                       you only care about goals rather than full match detail."
    )]
    async fn get_match_goals(
        &self,
        Parameters(params): Parameters<GetMatchGoalsParams>,
    ) -> Result<CallToolResult, McpError> {
        let id = validate::validate_id(params.match_id, "match")?;
        let m: Match = self.fetch(&format!("/matches/{id}"), &[]).await?;

        let full_time = m.score.as_ref().and_then(|s| s.full_time.clone());
        json_result(&serde_json::json!({
            "matchId": m.id,
            "status": m.status,
            "stage": m.stage,
            "homeTeam": m.home_team,
            "awayTeam": m.away_team,
            "finalScore": full_time,
            "goalCount": m.goals.len(),
            "goals": m.goals,
        }))
    }
}

// Point the handler at our cached `tool_router` field instead of rebuilding it
// via the default `Self::tool_router()` on every request.
#[tool_handler(router = self.tool_router)]
impl ServerHandler for WorldCupServer {
    fn get_info(&self) -> ServerInfo {
        // ServerInfo is #[non_exhaustive], so we start from Default and set the
        // public fields rather than using a struct literal.
        let mut info = ServerInfo::default();
        info.protocol_version = ProtocolVersion::V_2024_11_05;
        info.capabilities = ServerCapabilities::builder().enable_tools().build();
        info.server_info = Implementation::from_build_env();
        info.instructions = Some(
            "FIFA World Cup statistics from football-data.org (competition code WC). \
             Start with `get_world_cup_info` to discover available seasons (by start year, \
             e.g. 2022). Seasons are identified by their starting year. Ids for matches, \
             teams and persons come from the list/detail tools. The upstream free tier is \
             rate limited, so prefer specific queries over broad scans."
                .to_string(),
        );
        info
    }
}
