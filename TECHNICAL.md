# worldcup-mcp

A production-ready **Model Context Protocol (MCP)** server, written in Rust, that
exposes **FIFA World Cup** statistics from the [football-data.org](https://www.football-data.org/)
**v4** API. It runs locally as a **stdio** MCP server and works with both
**Claude Code** and the **OpenAI Codex CLI**.

All World Cup data lives under the competition code `WC`.

---

## Features

- **9 tools** with typed inputs, validation, and trimmed JSON output (only the
  fields a model actually needs — no raw passthrough).
- **Built on the official `rmcp` Rust SDK** (stdio transport).
- **Production-grade HTTP client**:
  - Client-side **rate limiting** (the free tier allows ~10 req/min) via a strict
    minimum-interval gate.
  - **Bounded exponential backoff** with retries on HTTP `429` and `5xx`, honoring
    the `Retry-After` header.
  - Per-request **timeouts**.
  - Short-lived in-memory **response cache** (default 60s TTL) to collapse
    duplicate calls and conserve the rate-limit budget.
- **Structured logging** with `tracing`, written to **stderr only** (stdout is
  reserved for the MCP protocol stream). The API token is flagged sensitive and
  never logged.
- **Clear error mapping**: bad input and `4xx` become `invalid_params`; upstream
  `5xx`/transport faults become `internal_error`.

---

## Tools

| Tool | Description | Key arguments |
|------|-------------|---------------|
| `get_world_cup_info` | Competition metadata, current season, and all available seasons. Call first to discover season years. | _(none)_ |
| `list_matches` | World Cup matches with optional filters. | `season`, `stage`, `status`, `date_from`, `date_to`, `matchday` |
| `get_match` | Full detail for one match: teams, score (full/half/extra/penalty), goals. | `match_id` (required) |
| `get_standings` | Group-stage tables for a season. | `season` |
| `get_top_scorers` | Top scorers for a season, sorted by goals. | `season`, `limit` (1–100, default 10) |
| `list_teams` | Teams participating in a season. | `season` |
| `get_team` | Team detail + full squad. | `team_id` (required) |
| `get_person` | Player/coach detail. | `person_id` (required) |
| `get_match_goals` | A focused goal timeline + final score for one match. | `match_id` (required) |

**Seasons** are identified by their **starting year** (e.g. `2022` for the Qatar
World Cup). When `season` is omitted, the API uses the current/most recent season.

> **Free-tier note:** football-data.org gates some data (e.g. historical scorers,
> detailed lineups) behind paid plans. Those calls return a clear `403`-derived
> error message from the upstream API. Competition metadata, current-season
> matches, teams, and standings are available on the free tier.

### Example tool calls

```jsonc
// Discover seasons
{ "name": "get_world_cup_info", "arguments": {} }

// Knockout matches for the 2022 edition
{ "name": "list_matches", "arguments": { "season": 2022, "stage": "FINAL" } }

// Just the goals of a specific match
{ "name": "get_match_goals", "arguments": { "match_id": 416920 } }

// Top 5 scorers of the current season
{ "name": "get_top_scorers", "arguments": { "limit": 5 } }
```

---

## Setup

### 1. Prerequisites

- Rust (stable, 1.85+) — install via [rustup](https://rustup.rs/).
- A free football-data.org API token: register at
  <https://www.football-data.org/client/register>.

### 2. Get an API token

The server reads the token from the **`FOOTBALL_DATA_API_TOKEN`** environment
variable and sends it as the `X-Auth-Token` header. **The token is never
hardcoded and never logged.** If it is unset, the server exits immediately with a
clear error.

```bash
export FOOTBALL_DATA_API_TOKEN="your-token-here"
```

### 3. Build a release binary

```bash
cargo build --release
```

The binary is produced at `target/release/worldcup-mcp`.

### 4. Run it (optional manual check)

The server speaks JSON-RPC over stdio, so you normally launch it via an MCP
client. To sanity-check it manually:

```bash
FOOTBALL_DATA_API_TOKEN="your-token-here" ./target/release/worldcup-mcp
```

It will wait for MCP messages on stdin and log to stderr.

---

## Configuration (environment variables)

| Variable | Required | Default | Purpose |
|----------|----------|---------|---------|
| `FOOTBALL_DATA_API_TOKEN` | **yes** | — | Your football-data.org API token. |
| `FOOTBALL_DATA_RATE_LIMIT` | no | `10` | Outbound requests per minute (the client gate). Lower it if you share a token. |
| `RUST_LOG` | no | `info` | Log level/filter, e.g. `debug`, `worldcup_mcp=debug`. Logs go to stderr. |

---

## MCP client configuration

Both snippets launch the **release binary** and pass the token via the
environment. Replace `/ABSOLUTE/PATH/TO` with the real path to your checkout and
put your real token in place (or inject it from your shell environment).

### Claude Code

Add an MCP server with the CLI:

```bash
claude mcp add worldcup \
  --env FOOTBALL_DATA_API_TOKEN=your-token-here \
  -- /ABSOLUTE/PATH/TO/worldcup_mcp/target/release/worldcup-mcp
```

…or add it to a project-local **`.mcp.json`** (Claude Code expands `${VAR}` from
your environment, so you can keep the secret out of the file):

```json
{
  "mcpServers": {
    "worldcup": {
      "command": "/ABSOLUTE/PATH/TO/worldcup_mcp/target/release/worldcup-mcp",
      "args": [],
      "env": {
        "FOOTBALL_DATA_API_TOKEN": "${FOOTBALL_DATA_API_TOKEN}"
      }
    }
  }
}
```

### OpenAI Codex CLI

Add this to **`~/.codex/config.toml`**:

```toml
[mcp_servers.worldcup]
command = "/ABSOLUTE/PATH/TO/worldcup_mcp/target/release/worldcup-mcp"
args = []

[mcp_servers.worldcup.env]
FOOTBALL_DATA_API_TOKEN = "your-token-here"
```

---

## Project layout

```
src/
├── main.rs       Entry point: tracing→stderr, build client, serve over stdio.
├── client.rs     HTTP layer: auth, rate limiting, backoff/retries, timeout, cache.
├── models.rs     serde types that both parse upstream JSON and trim the output.
├── validate.rs   Pure input-validation helpers.
├── tools.rs      The 9 MCP tools (rmcp #[tool_router] / #[tool]).
└── error.rs      AppError + mapping onto MCP protocol errors.
```

### Design notes

- **One type, two jobs.** Each model struct declares only the fields we surface.
  serde ignores unknown fields on deserialize and `skip_serializing_if` drops
  empties on serialize, so a single type both *parses* the large upstream payload
  and *trims* the output — nothing to keep in sync.
- **Validate before the network.** Every tool validates and normalizes its
  arguments before issuing a request, so bad input never costs a rate-limit slot.
- **Runtime clock for testability.** The cache TTL and rate-limit gate use
  `tokio::time::Instant`, which lets tests advance virtual time deterministically.

---

## Testing

```bash
cargo test          # unit tests: input validation + response parsing
cargo clippy        # lints (clean)
cargo build --release
```

Tests cover the validation helpers, the model parsing/trimming, and the client's
backoff/cache/retry logic. The HTTP boundary is exercised by feeding
realistically-shaped JSON payloads through the model layer.

---

## License

MIT.
