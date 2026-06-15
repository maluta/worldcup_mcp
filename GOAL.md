# Task: Build a production-ready MCP server in Rust for FIFA World Cup statistics

## Objective
Implement a fully functional Model Context Protocol (MCP) server, written in Rust,
that exposes FIFA World Cup statistics as MCP tools. It must run locally as a stdio
MCP server usable by both Claude Code and OpenAI Codex CLI.

## Data source
- API: football-data.org REST API, version 4.
- Base URL: https://api.football-data.org/v4
- Docs: https://docs.football-data.org/general/v4/index.html
- Authentication: send the API token in the request header `X-Auth-Token`.
  Read it from the environment variable `FOOTBALL_DATA_API_TOKEN`.
  NEVER hardcode the token. Fail fast with a clear error if it is unset.
- World Cup competition code: `WC`.

Relevant endpoints (all under the `WC` competition):
- GET /competitions/WC                 → competition metadata + current season
- GET /competitions/WC/matches         → matches (supports filters: season, stage,
                                          status, dateFrom, dateTo, matchday)
- GET /competitions/WC/standings       → group-stage standings
- GET /competitions/WC/scorers         → top scorers (supports `limit`)
- GET /competitions/WC/teams           → participating teams
- GET /matches/{id}                    → single match detail
- GET /teams/{id}                      → team detail + squad
- GET /persons/{id}                    → player/coach detail

## MCP tools to expose
Each tool takes typed inputs, validates them, and returns clean, structured JSON
(not raw passthrough — flatten/trim to the fields an LLM actually needs):

1. `get_world_cup_info`        — competition + available seasons.
2. `list_matches`              — matches, with optional filters (season, stage,
                                 status, date range, matchday).
3. `get_match`                 — full detail for one match by id (score, goals,
                                 lineups, regular/extra time, penalties).
4. `get_standings`             — group-stage table for a given season.
5. `get_top_scorers`           — top scorers for a season, with a `limit` arg.
6. `list_teams`                — teams in a given World Cup season.
7. `get_team`                  — team detail + squad by id.
8. `get_person`                — player/coach detail by id.

For each tool, write a clear description and JSON schema so the calling model
knows when and how to use it.

## Technical requirements
- Language: Rust (stable). Async runtime: tokio.
- MCP: use the official Rust MCP SDK (`rmcp`); pin current stable crate versions
  (verify latest before pinning).
- HTTP client: `reqwest` (with rustls). JSON: `serde` / `serde_json`.
- Transport: stdio.
- Logging: use `tracing`; log to stderr only (stdout is reserved for the MCP
  protocol stream). Never print secrets.

## Robustness (this is what "production-ready" means here)
- Rate limiting: the free tier throttles requests (~10/min). Read the throttling
  response headers, handle HTTP 429 gracefully, and implement client-side
  rate limiting + bounded exponential backoff retry on 429/5xx.
- Map API error responses (4xx/5xx) to clear, structured MCP tool errors.
- Set sensible request timeouts.
- Optional but preferred: short-lived in-memory response cache to reduce calls.
- Validate all tool inputs; return helpful messages on bad input.

## Deliverables
- Complete, compiling Cargo project with idiomatic module structure
  (e.g. `main.rs`, `client.rs`, `tools/`, `models.rs`, `error.rs`).
- Unit tests for input validation and response parsing; mock the HTTP layer.
- `README.md` covering: setup, setting `FOOTBALL_DATA_API_TOKEN`, building a
  release binary, and the full list of tools with example calls.
- Ready-to-paste MCP client config snippets for BOTH:
    - Claude Code (`.mcp.json` / `claude mcp add` form)
    - OpenAI Codex CLI (`~/.codex/config.toml` `[mcp_servers]` form)
  Each should launch the built binary and pass the token via env.

## Constraints
- No secrets in source or committed config. Token comes only from the environment.
- Code must build with `cargo build --release` with no warnings.
