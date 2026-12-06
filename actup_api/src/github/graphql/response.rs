use std::fmt::Debug;

use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct GraphQLResponse<GRAPH> {
    pub data: Option<GRAPH>,
    pub errors: Option<Vec<GraphQLError>>,
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
pub struct GraphQLError {
    pub r#type: Option<String>,
    pub path: Option<Vec<String>>,
    pub locations: Vec<GraphQLErrorLocation>,
    pub message: String,
    pub extensions: Option<GraphQLErrorExtensions>,
}

impl GraphQLError {
    fn is_not_found(&self) -> bool {
        self.r#type
            .as_ref()
            .map(|r#type| r#type == "NOT_FOUND")
            .unwrap_or(false)
    }
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GraphQLErrorExtensions {
    pub code: String,
    pub type_name: String,
    pub field_name: Option<String>,
}

#[allow(unused)]
#[derive(Debug, Clone, Deserialize)]
pub struct GraphQLErrorLocation {
    pub line: u16,
    pub column: u16,
}

pub fn check_graphql_response<GRAPH: Debug>(graphql_response: GraphQLResponse<GRAPH>) -> GRAPH {
    if let Some(graphql_errors) = abort_upgrade_errors(&graphql_response) {
        dbg!(graphql_errors);
        panic!("unexpected graphql errors");
    }
    match graphql_response.data {
        Some(data) => data,
        None => {
            dbg!(&graphql_response);
            panic!("epected graphql queried data");
        }
    }
}

fn abort_upgrade_errors<GRAPH>(
    graphql_response: &GraphQLResponse<GRAPH>,
) -> Option<Vec<&GraphQLError>> {
    if let Some(graphql_errors) = &graphql_response.errors {
        let not_not_found: Vec<&GraphQLError> = graphql_errors
            .iter()
            .filter(|graphql_error| !graphql_error.is_not_found())
            .collect();
        if !not_not_found.is_empty() {
            return Some(not_not_found);
        }
    }
    None
}
