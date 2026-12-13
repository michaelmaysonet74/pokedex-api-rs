# pokedex-api-rs

GraphQL microservice for fetching Pokémon data, built with [Laravel for Rust](https://laravel.com/rust/docs) and backed by PostgreSQL. It's a Rust port of [pokedex-api-ts](https://github.com/michaelmaysonet74/pokedex-api-ts), serving the same GraphQL API.

> **Status:** work in progress. The GraphQL API below is being ported one query at a time; for now the app serves only its health check at `/up`.

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs) 1.99 or later
- A PostgreSQL database with the Pokédex tables
- Optional: the [`laravel` CLI](https://laravel.com/rust/docs/installation)

### Configuration

Copy `.env.example` to `.env`, then set:

| Variable       | Required | Default                                 | Description                                         |
| -------------- | -------- | --------------------------------------- | --------------------------------------------------- |
| `DATABASE_URL` | Yes      | `postgres://postgres@127.0.0.1/laravel` | PostgreSQL connection string                        |
| `APP_KEY`      | Yes      | —                                       | Application encryption key                          |
| `APP_URL`      | No       | `http://localhost:8000`                 | Public URL of the application                       |
| `APP_DEBUG`    | No       | `true`                                  | Detailed error output; set to `false` in production |

### Usage

Start the server:

```sh
cargo run
```

The application will start on http://127.0.0.1:8000. Check that it's up:

```sh
curl http://127.0.0.1:8000/up
```

## GraphQL API

- URL: `/graphql`
- Method: `POST`

### Queries

```graphql
type Query {
  pokemonById(id: Int!): Pokemon
  pokemonByName(name: String!): Pokemon
  pokemonByGeneration(generation: Int!): [Pokemon!]!
  listPokemon(limit: Int, offset: Int): [Pokemon!]!
}
```

A `Pokemon` has these fields: `id`, `name`, `abilities`, `baseStats`, `category`, `entry`, `evolution`, `generation`, `measurement`, `sprite`, `types`, `immunities`, `resistances` and `weaknesses`. The schema matches pokedex-api-ts exactly.

### Example GraphQL Query

```graphql
query {
  pokemonById(id: 25) {
    id
    name
    types
    baseStats {
      hp
      speed
    }
  }
}
```

Example request with `curl`:

```sh
curl -X POST "http://127.0.0.1:8000/graphql" \
  -H "Content-Type: application/json" \
  -d '{"query": "{ pokemonById(id: 25) { id name types } }"}'
```

## Testing

```sh
cargo test
```

Tests run against a throwaway database that is rebuilt for each test, so they don't need access to the production database.

## Development

```sh
cargo fmt                                  # format
cargo clippy --all-targets -- -D warnings  # lint
cargo run -- route:list                    # list routes
```

CI runs formatting, Clippy and the tests on every push and pull request.
