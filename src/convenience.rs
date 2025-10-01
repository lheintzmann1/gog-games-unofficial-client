//! Convenience functions for common workflows
//! 
//! This module provides high-level convenience functions that combine
//! multiple operations into single function calls for common use cases.

use anyhow::{Context, Result};
use crate::types::SearchResult;
use crate::search::search_games;
use crate::downloads::{get_download_link, get_magnet_link};

/// Convenience function that performs a complete search-to-magnet flow.
/// 
/// This function searches for a game, selects the first result, extracts the download URL,
/// and then gets the final magnet link. This represents the complete workflow:
/// Search -> Game page -> Download URL -> Magnet URL
/// 
/// # Arguments
/// * `query` - A string slice containing the search term to look for
/// 
/// # Returns
/// * `Ok((SearchResult, String))` - A tuple containing the found game info and its magnet link
/// * `Err(anyhow::Error)` - If any step in the process fails
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::convenience::search_and_get_magnet;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let (game, magnet) = search_and_get_magnet("cyberpunk").await?;
///     println!("Found {} with magnet: {}", game.title, magnet);
///     Ok(())
/// }
/// ```
pub async fn search_and_get_magnet(query: &str) -> Result<(SearchResult, String)> {
    // First, search for games matching the query
    let search_results = search_games(query).await?;
    
    // Get the first result (most relevant)
    let first_result = search_results
        .into_iter()
        .next()
        .ok_or_else(|| anyhow::anyhow!("No search results found for query: {}", query))?;
    
    // Get the download URL from the game page
    let download_url = get_download_link(&first_result.url).await
        .with_context(|| format!("Failed to get download link from: {}", first_result.url))?;
    
    // Get the magnet link from the download URL
    let magnet_link = get_magnet_link(&download_url).await
        .with_context(|| format!("Failed to get magnet link from: {}", download_url))?;
    
    Ok((first_result, magnet_link))
}