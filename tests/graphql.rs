mod common;

use common::graphql;
use laravel::testing::prelude::*;

#[laravel::test]
async fn answers_the_introspection_query_graphql_clients_send(app: Application) {
    let res = graphql(&app, include_str!("fixtures/introspection.graphql"), json!({})).await;

    assert!(res.get("errors").is_none(), "unexpected errors: {res}");
    assert_eq!(res["data"]["__schema"]["queryType"]["name"], "Query");
}
