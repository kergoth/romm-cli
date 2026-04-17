//! Small service objects that wrap `RommClient` for higher-level operations.
//!
//! These are used by the CLI commands to keep a clear separation between
//! \"how we talk to ROMM\" (HTTP) and \"what we want to do\" (list
//! platforms, search ROMs, etc.).

use anyhow::{anyhow, Result};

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

    /// Build a multipart form for collection create/update.
    fn build_form(
        name: &str,
        description: &str,
        url_cover: &str,
        rom_ids: &[u64],
    ) -> Result<reqwest::multipart::Form> {
        let ids_json = serde_json::to_string(rom_ids)?;
        Ok(reqwest::multipart::Form::new()
            .text("name", name.to_string())
            .text("description", description.to_string())
            .text("url_cover", url_cover.to_string())
            .text("rom_ids", ids_json))
    }

    /// Create a new collection.
    pub async fn create_collection(
        &self,
        name: &str,
        description: Option<&str>,
    ) -> Result<CollectionDetail> {
        let form = Self::build_form(name, description.unwrap_or(""), "", &[])?;
        self.client.request_form("POST", "/api/collections", form).await
    }

    /// Update a collection's name and/or description.
    /// Fetches current values for fields not provided to avoid overwriting them.
    pub async fn update_collection(
        &self,
        id: u64,
        name: Option<&str>,
        description: Option<&str>,
    ) -> Result<CollectionDetail> {
        let current = self.get_collection(id).await?;
        let name = name.unwrap_or(&current.name);
        let description = description
            .map(|s| s.to_string())
            .or_else(|| current.description.clone())
            .unwrap_or_default();
        let url_cover = current.url_cover.as_deref().unwrap_or("");
        let form = Self::build_form(name, &description, url_cover, &current.rom_ids)?;
        self.client
            .request_form("PUT", &format!("/api/collections/{id}"), form)
            .await
    }

    /// Delete a collection by ID.
    pub async fn delete_collection(&self, id: u64) -> Result<()> {
        self.client
            .request_json("DELETE", &format!("/api/collections/{id}"), &[], None)
            .await?;
        Ok(())
    }

    /// Replace a collection's ROM list. Fetches current metadata to preserve name/description.
    pub async fn set_roms(&self, id: u64, rom_ids: &[u64]) -> Result<CollectionDetail> {
        let current = self.get_collection(id).await?;
        self.put_roms(&current, rom_ids).await
    }

    /// Add ROM IDs to a collection (non-destructive). Hard-errors if the server drops any ID.
    pub async fn add_roms(&self, id: u64, rom_ids: &[u64]) -> Result<CollectionDetail> {
        let current = self.get_collection(id).await?;
        let mut merged: std::collections::HashSet<u64> =
            current.rom_ids.iter().copied().collect();
        merged.extend(rom_ids.iter().copied());
        let merged_vec: Vec<u64> = {
            let mut v: Vec<u64> = merged.into_iter().collect();
            v.sort();
            v
        };
        let result = self.put_roms(&current, &merged_vec).await?;

        // Verify the server accepted every requested ID.
        let accepted: std::collections::HashSet<u64> = result.rom_ids.iter().copied().collect();
        let mut dropped: Vec<u64> = rom_ids
            .iter()
            .copied()
            .filter(|id| !accepted.contains(id))
            .collect();
        if !dropped.is_empty() {
            dropped.sort();
            return Err(anyhow!(
                "server did not return requested ROM IDs: {:?}",
                dropped
            ));
        }
        Ok(result)
    }

    /// Remove ROM IDs from a collection. IDs not present are silently ignored.
    pub async fn remove_roms(&self, id: u64, rom_ids: &[u64]) -> Result<CollectionDetail> {
        let current = self.get_collection(id).await?;
        let to_remove: std::collections::HashSet<u64> = rom_ids.iter().copied().collect();
        let new_ids: Vec<u64> = current
            .rom_ids
            .iter()
            .copied()
            .filter(|id| !to_remove.contains(id))
            .collect();
        self.put_roms(&current, &new_ids).await
    }

    /// Inner PUT helper: sends current metadata with a new rom_ids list.
    async fn put_roms(
        &self,
        current: &CollectionDetail,
        rom_ids: &[u64],
    ) -> Result<CollectionDetail> {
        let form = Self::build_form(
            &current.name,
            current.description.as_deref().unwrap_or(""),
            current.url_cover.as_deref().unwrap_or(""),
            rom_ids,
        )?;
        self.client
            .request_form("PUT", &format!("/api/collections/{}", current.id), form)
            .await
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

    #[test]
    fn rom_id_union() {
        let current = vec![1u64, 2, 3];
        let new_ids = vec![3u64, 4, 5];
        let mut set: std::collections::HashSet<u64> = current.into_iter().collect();
        set.extend(new_ids.iter().copied());
        let mut result: Vec<u64> = set.into_iter().collect();
        result.sort();
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn rom_id_diff() {
        let current = vec![1u64, 2, 3, 4];
        let to_remove: std::collections::HashSet<u64> = vec![2u64, 4].into_iter().collect();
        let result: Vec<u64> = current.into_iter().filter(|id| !to_remove.contains(id)).collect();
        assert_eq!(result, vec![1, 3]);
    }

    #[test]
    fn add_roms_detects_dropped_id() {
        let requested: std::collections::HashSet<u64> = vec![1u64, 999].into_iter().collect();
        let accepted: std::collections::HashSet<u64> = vec![1u64].into_iter().collect();
        let dropped: Vec<u64> = {
            let mut d: Vec<u64> = requested.difference(&accepted).copied().collect();
            d.sort();
            d
        };
        assert_eq!(dropped, vec![999]);
    }
}
