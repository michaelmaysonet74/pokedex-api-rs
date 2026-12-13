use async_graphql::{EmptyMutation, EmptySubscription, MergedObject, Response, Schema};
use async_graphql_axum::GraphQLRequest;
use laravel::container::singleton;
use laravel::prelude::*;

pub mod pokemon;

pub type PokedexSchema = Schema<Query, EmptyMutation, EmptySubscription>;

#[derive(MergedObject, Default)]
pub struct Query(pokemon::PokemonQuery);

#[singleton]
async fn schema() -> laravel::Result<PokedexSchema> {
    Ok(Schema::build(Query::default(), EmptyMutation, EmptySubscription).finish())
}

pub async fn execute(
    schema: Inject<PokedexSchema>,
    request: GraphQLRequest,
) -> Json<Response> {
    Json(mask_unexpected_errors(schema.execute(request.into_inner()).await))
}

// Like Yoga in the TypeScript app, clients get a generic message for resolver failures while the
// real one is logged. Errors without a path come from parsing or validation, so clients keep those.
fn mask_unexpected_errors(mut response: Response) -> Response {
    for error in response.errors.iter_mut().filter(|error| !error.path.is_empty()) {
        tracing::error!(path = ?error.path, "{}", error.message);
        error.message = "Unexpected error.".to_string();
    }

    response
}
