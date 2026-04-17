//! Small service objects that wrap `RommClient` for higher-level operations.
//!
//! These are used by the CLI commands to keep a clear separation between
//! \"how we talk to ROMM\" (HTTP) and \"what we want to do\" (list
//! platforms, search ROMs, etc.).

use anyhow::Result;

use crate::client::RommClient;
use crate::endpoints::{
    collections::{GetCollection, ListCollections},
    platforms::{GetPlatform, ListPlatforms},
    roms::{GetRom, GetRoms},
};
use crate::types::{Collection, CollectionDetail, Platform, Rom, RomList};

/// Service encapsulating platform-related operations.
pub struct PlatformService<'a> {
    client: &'a RommClient,
}

impl<'a> PlatformService<'a> {
    pub fn new(client: &'a RommClient) -> Self {
        Self { client }
    }

    /// List all platforms from the ROMM API.
    pub async fn list_platforms(&self) -> Result<Vec<Platform>> {
        let platforms = self.client.call(&ListPlatforms).await?;
        Ok(platforms)
    }

    /// Get a single platform by ID.
    pub async fn get_platform(&self, id: u64) -> Result<Platform> {
        let platform = self.client.call(&GetPlatform { id }).await?;
        Ok(platform)
    }
}

/// Service encapsulating ROM-related operations.
pub struct RomService<'a> {
    client: &'a RommClient,
}

impl<'a> RomService<'a> {
    pub fn new(client: &'a RommClient) -> Self {
        Self { client }
    }

    /// Search/list ROMs using a fully-configured `GetRoms` descriptor.
    pub async fn search_roms(&self, ep: &GetRoms) -> Result<RomList> {
        let results = self.client.call(ep).await?;
        Ok(results)
    }

    /// Get a single ROM by ID.
    pub async fn get_rom(&self, id: u64) -> Result<Rom> {
        let rom = self.client.call(&GetRom { id }).await?;
        Ok(rom)
    }
}

/// Service encapsulating collection-related operations.
pub struct CollectionService<'a> {
    client: &'a RommClient,
}

impl<'a> CollectionService<'a> {
    pub fn new(client: &'a RommClient) -> Self {
        Self { client }
    }

    /// List all collections.
    pub async fn list_collections(&self) -> Result<Vec<Collection>> {
        let collections = self.client.call(&ListCollections).await?;
        Ok(collections)
    }

    /// Get a single collection by ID.
    pub async fn get_collection(&self, id: u64) -> Result<CollectionDetail> {
        let collection = self.client.call(&GetCollection { id }).await?;
        Ok(collection)
    }

    /// List ROMs in a collection, with optional pagination.
    pub async fn list_roms(
        &self,
        id: u64,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<RomList> {
        let roms = self
            .client
            .call(&GetRoms {
                search_term: None,
                platform_id: None,
                collection_id: Some(id),
                limit,
                offset,
            })
            .await?;
        Ok(roms)
    }
}

#[cfg(test)]
mod tests {
    // CollectionService read methods require a live client; tested via smoke test in Task 10.
    // Unit-testable logic (set operations) is tested in Task 6.
    #[test]
    fn placeholder_read_ops() {
        // Ensures the module compiles with CollectionService present.
    }
}
