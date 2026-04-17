use crate::types::{Collection, CollectionDetail};

use super::Endpoint;

/// List all collections. ROMM API: GET /api/collections.
#[derive(Debug, Default, Clone)]
pub struct ListCollections;

impl Endpoint for ListCollections {
    type Output = Vec<Collection>;

    fn method(&self) -> &'static str { "GET" }
    fn path(&self) -> String { "/api/collections".into() }
}

/// Get a single collection by ID. ROMM API: GET /api/collections/{id}.
#[derive(Debug, Clone)]
pub struct GetCollection {
    pub id: u64,
}

impl Endpoint for GetCollection {
    type Output = CollectionDetail;

    fn method(&self) -> &'static str { "GET" }
    fn path(&self) -> String { format!("/api/collections/{}", self.id) }
}
