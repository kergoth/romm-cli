use anyhow::{anyhow, Result};
use clap::{Args, Subcommand};

use crate::client::RommClient;
use crate::commands::print::{print_collections_table, print_roms_table};
use crate::commands::OutputFormat;
use crate::services::CollectionService;

/// CLI entrypoint for collection-related operations.
#[derive(Args, Debug)]
pub struct CollectionsCommand {
    #[command(subcommand)]
    pub action: Option<CollectionsAction>,

    /// Output as JSON (overrides global --json when set).
    #[arg(long, global = true)]
    pub json: bool,
}

/// Specific action to perform for `romm-cli collections`.
#[derive(Subcommand, Debug)]
pub enum CollectionsAction {
    /// List all collections (default)
    #[command(visible_alias = "ls")]
    List,
    /// Get details for a specific collection
    #[command(visible_alias = "info")]
    Get {
        /// Collection ID
        id: u64,
    },
    /// Create a new collection
    Create {
        #[arg(long, required = true)]
        name: String,
        #[arg(long)]
        description: Option<String>,
    },
    /// Update a collection's name and/or description
    Update {
        /// Collection ID
        id: u64,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
    /// Delete a collection
    Delete {
        /// Collection ID
        id: u64,
    },
    /// List ROMs in a collection
    #[command(name = "list-roms", visible_alias = "lsr")]
    ListRoms {
        /// Collection ID
        id: u64,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        offset: Option<u32>,
    },
    /// Add ROMs to a collection (non-destructive)
    #[command(name = "add-roms")]
    AddRoms {
        /// Collection ID
        id: u64,
        /// ROM ID to add (repeatable: --rom-id 1 --rom-id 2)
        #[arg(long = "rom-id", required = true)]
        rom_ids: Vec<u64>,
    },
    /// Remove ROMs from a collection
    #[command(name = "remove-roms")]
    RemoveRoms {
        /// Collection ID
        id: u64,
        /// ROM ID to remove (repeatable: --rom-id 1 --rom-id 2)
        #[arg(long = "rom-id", required = true)]
        rom_ids: Vec<u64>,
    },
    /// Replace a collection's ROM list entirely
    #[command(name = "set-roms")]
    SetRoms {
        /// Collection ID
        id: u64,
        /// ROM ID (repeatable: --rom-id 1 --rom-id 2)
        #[arg(long = "rom-id")]
        rom_ids: Vec<u64>,
    },
}

pub async fn handle(
    cmd: CollectionsCommand,
    client: &RommClient,
    format: OutputFormat,
) -> Result<()> {
    let action = cmd.action.unwrap_or(CollectionsAction::List);
    let service = CollectionService::new(client);

    match action {
        CollectionsAction::List => {
            let collections = service.list_collections().await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&collections)?),
                OutputFormat::Text => print_collections_table(&collections),
            }
        }
        CollectionsAction::Get { id } => {
            let detail = service.get_collection(id).await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
        CollectionsAction::Create { name, description } => {
            let detail = service.create_collection(&name, description.as_deref()).await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
        CollectionsAction::Update { id, name, description } => {
            if name.is_none() && description.is_none() {
                return Err(anyhow!("at least one of --name or --description is required"));
            }
            let detail = service
                .update_collection(id, name.as_deref(), description.as_deref())
                .await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
        CollectionsAction::Delete { id } => {
            service.delete_collection(id).await?;
            match format {
                OutputFormat::Json => println!("null"),
                OutputFormat::Text => println!("Deleted collection {id}."),
            }
        }
        CollectionsAction::ListRoms { id, limit, offset } => {
            let results = service.list_roms(id, limit, offset).await?;
            match format {
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&results)?),
                OutputFormat::Text => print_roms_table(&results),
            }
        }
        CollectionsAction::AddRoms { id, rom_ids } => {
            let detail = service.add_roms(id, &rom_ids).await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
        CollectionsAction::RemoveRoms { id, rom_ids } => {
            let detail = service.remove_roms(id, &rom_ids).await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
        CollectionsAction::SetRoms { id, rom_ids } => {
            let detail = service.set_roms(id, &rom_ids).await?;
            println!("{}", serde_json::to_string_pretty(&detail)?);
        }
    }
    Ok(())
}
