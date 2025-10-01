//! Search functionality for finding games
//! 
//! This module provides functions to search for games on freegogpcgames.com
//! and return structured search results.

use anyhow::{Context, Result};
use scraper::Html;
use crate::types::SearchResult;
use crate::config::SEARCH_BASE_URL;
use crate::http::get_http_client;
use crate::selectors::get_search_result_selector;

/// Searches for games on the GOG site and returns a list of search results.
/// 
/// This function performs a search query on the freegogpcgames.com website and
/// extracts the game titles and URLs from the search results. It implements
/// fuzzy matching to find games that contain the search term in their title,
/// even if the title includes version numbers, DLC information, or other metadata.
/// 
/// # Arguments
/// * `query` - A string slice containing the search term to look for
/// 
/// # Returns
/// * `Ok(Vec<SearchResult>)` - A vector of search results containing game titles and URLs
/// * `Err(anyhow::Error)` - If the search fails, the request fails, or no results are found
/// 
/// # Errors
/// This function will return an error if:
/// - The HTTP request to the search URL fails
/// - The HTTP response status is not successful
/// - The response body cannot be read as text
/// - The HTML parsing fails
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::search::search_games;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let results = search_games("cyberpunk").await?;
///     for result in results {
///         println!("Found: {} at {}", result.title, result.url);
///     }
///     Ok(())
/// }
/// ```
pub async fn search_games(query: &str) -> Result<Vec<SearchResult>> {
    if query.trim().is_empty() {
        return Err(anyhow::anyhow!("Search query cannot be empty"));
    }

    // Construct the search URL by appending the query to the base search URL
    let search_url = format!("{}{}", SEARCH_BASE_URL, urlencoding::encode(query));

    // Send GET request to the search URL
    let response = get_http_client()
        .get(&search_url)
        .send()
        .await
        .with_context(|| format!("Failed to send search request to {}", search_url))?;

    // Check if the HTTP response indicates success
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "Search request failed with status: {}", 
            response.status()
        ));
    }

    // Extract the response body as text
    let body = response
        .text()
        .await
        .context("Failed to read search response body")?;

    // Parse the HTML document
    let document = Html::parse_document(&body);

    // Extract search results using the pre-compiled selector
    let mut results = Vec::new();
    let query_lower = query.to_lowercase();

    for element in document.select(get_search_result_selector()) {
        if let (Some(title), Some(href)) = (element.text().next(), element.value().attr("href")) {
            let title = title.trim();
            let title_lower = title.to_lowercase();
            
            // Implement fuzzy matching: check if the title contains the search query
            // This handles cases where titles include version numbers, DLC info, etc.
            if title_lower.contains(&query_lower) {
                results.push(SearchResult {
                    title: title.to_string(),
                    url: href.to_string(),
                });
            }
        }
    }

    if results.is_empty() {
        return Err(anyhow::anyhow!("No search results found for query: {}", query));
    }

    Ok(results)
}