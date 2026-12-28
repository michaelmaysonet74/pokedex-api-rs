# Laravel for Rust Application

This is an API-only Laravel for Rust application that serves a GraphQL API. It has no frontend: no Inertia, views, or Vite assets.

It is a **Rust port of [pokedex-api-ts](https://github.com/michaelmaysonet74/pokedex-api-ts)**. It is **GraphQL-only**: the TypeScript version's REST endpoints are not ported.

> **Status:** `pokemonById` and `pokemonByName` are ported (`POST /api/graphql`; the TypeScript app serves `/graphql`). `pokemonByGeneration`, `listPokemon`, and caching are not. Sections marked _Planned_ describe the intended design; update them as each piece lands.

## Agent Rules

Follow these rules in every session, before anything else in this file.

### 1. Always run `cargo fmt` after writing or editing Rust files

Run `cargo fmt` whenever you create or modify a `.rs` file, and run Prettier (`npx prettier --write <file>`) on Markdown files you edit. `rustfmt.toml` sets `max_width = 120` and `fn_params_layout = "Vertical"`. CI fails on unformatted code (`cargo fmt --check`) and on any Clippy warning (`cargo clippy --all-targets -- -D warnings`), so run both before handing work back.

### 2. Function signatures

When a function takes two or more parameters, put each parameter on its own line, then close the parentheses and put the return type on the next line.

```rust
// Good
pub async fn execute(
    schema: Inject<PokedexSchema>,
    request: GraphQLRequest,
) -> Json<async_graphql::Response> {
    Json(schema.execute(request.into_inner()).await)
}

// Bad: all parameters on one line
pub async fn execute(schema: Inject<PokedexSchema>, request: GraphQLRequest) -> Json<async_graphql::Response> {
    Json(schema.execute(request.into_inner()).await)
}
```

Use this layout even when the signature would fit within `max_width`. `self` counts as a parameter. Functions with a single parameter keep the whole signature on one line:

```rust
pub async fn execute(schema: Inject<PokedexSchema>) -> Json<async_graphql::Response> {
    Json(schema.execute("{ __typename }").await)
}
```

### 3. Always create a branch before writing code changes

Before creating or modifying any file, check the current branch with `git branch --show-current`. If it is `main`, create and switch to a new branch first (`git switch -c <branch-name>`). Never write changes directly on `main`.

Branch names follow the format `DEX-<n>`, where `<n>` is one more than the number of the most recently merged branch. Find it from the latest merge commit on `main` (`git log main --merges -1 --oneline`). This repo shares its ticket numbering with `pokedex-api-ts`, so if this repo has no merge commits yet, check that repo's latest merge too and use the higher number.

### 4. Never commit or push without approval

NEVER run `git commit` or `git push` until the user has reviewed the changes and explicitly approved. Approval applies only to the changes it was given for; ask again for each new commit or push.

## Project Layout

| Path                   | Role                                                                                    |
| ---------------------- | --------------------------------------------------------------------------------------- |
| `src/app.rs`           | Application configuration (`Application::configure()`): migrations, schema, and routing |
| `src/config/`          | Application configuration structs (database, CORS, services)                            |
| `src/routes/api.rs`    | API routes (`POST /api/graphql`)                                                        |
| `src/graphql/`         | GraphQL schema, query resolvers, and the `/api/graphql` handler                         |
| `src/models/`          | Pokémon models and their relationships                                                  |
| `src/testing.rs`       | Test application setup (`refresh_database`, test env overrides)                         |
| `database/migrations/` | Migrations for the cache table and the five Pokémon tables                              |
| `database/seeders/`    | Database seeders; `pokemon` seeds the test Pokémon                                      |
| `tests/`               | Feature and direct component tests (`#[laravel::test]`)                                 |

## Porting Strategy

The port is test-driven, one GraphQL operation at a time:

1. The TypeScript repo's GraphQL tests (`pokedex-api-ts/src/test/gql/`) define the expected behavior.
2. Port one operation's tests to `tests/`, watch them fail, then implement until they pass.
3. Order: `pokemonById` → `pokemonByName` → `pokemonByGeneration` → `listPokemon` → caching.

The GraphQL API must match the TypeScript schema exactly (types, nullability, argument names). Behaviors the tests pin down that are easy to get wrong in Rust:

- Name lookups are exact and case-sensitive.
- `pokemonByGeneration` and `listPokemon` are sorted by ID (explicit `ORDER BY`).
- A negative `limit` is ignored; a negative `offset` is an error (SQLite accepts negative offsets, so this needs explicit handling).
- A Pokémon missing required data returns `null` with a masked `"Unexpected error."`; in the list queries, it nulls the whole response. async-graphql doesn't propagate a failed non-null field's null to its parent (it drops just that field), so `complete` in `src/graphql/pokemon.rs` nulls the Pokémon by hand.
- ID, name, and generation lookups are cached separately; not-found results and `listPokemon` are not cached.

## Request Flow (planned)

```
Client → Laravel router → /api/graphql handler → async-graphql schema → resolvers → models → PostgreSQL
                                                                           ↓
                                                                     Cache hit / miss
```

## Data

Production data lives in a Supabase-hosted PostgreSQL database shared with the TypeScript app. Its real column types differ from the TypeScript app's Drizzle schema, and the migrations follow production: every `id` and `pokemon_id` is `int8` (`i64`, converted to GraphQL's 32-bit `Int`). Five tables:

- `pokemon`: `types`, `immunities`, `resistances`, and `weaknesses` are `jsonb` string arrays, read as the `Types` newtype.
- `abilities`: many per Pokémon. `effect` is nullable.
- `base_stats`: one per Pokémon. There's no `total` column; GraphQL's `total` is computed.
- `evolution_chains`: one per Pokémon. `from` and `to` are nullable `jsonb` (`to` must not be `jsonb[]`: laravel-rust can't decode Postgres arrays); an empty `from` object means no previous stage.
- `measurements`: one per Pokémon.

`DATABASE_URL` points at Supabase's transaction pooler (port 6543), which doesn't support named prepared statements, so it must end with `?statement_cache_capacity=0`. Without it, queries fail with `prepared statement "s1" already exists`.

Tests use a throwaway SQLite database through `refresh_database`, so the models must avoid Postgres-only column types.

## Tech Stack

| Category       | Tool / Library                               |
| -------------- | -------------------------------------------- |
| Language       | Rust (edition 2024, `rust-version = "1.99"`) |
| Framework      | Laravel for Rust (`laravel-rust` v0.3)       |
| Database       | PostgreSQL (Supabase); SQLite for tests      |
| GraphQL server | async-graphql v7.2                           |
| Allocator      | mimalloc                                     |

`laravel-rust` is used with `default-features = false`, so Inertia and MiniJinja views are not compiled in.

## Commands

- Run the server: `cargo run` (default http://127.0.0.1:8000; health check at `/up`)
- Run tests: `cargo test` (filter by name, e.g. `cargo test pokemon`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets -- -D warnings` (CI fails on any warning)
- Format Rust: `cargo fmt` (CI runs `cargo fmt --check`)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, and keep a model's factory in the same file as the model.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious _why_, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) against the API. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, handlers, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), and custom rules.
- `testing-laravel-rust-apps` — Writing feature tests and database/factory/seeder setup.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
