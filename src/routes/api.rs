use laravel::prelude::*;

use crate::graphql;

pub fn routes(route: &mut Router) {
    route.post("/graphql", graphql::execute);
}
