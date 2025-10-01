//! GOG.com integration functionality
//! 
//! This module provides functions to extract GOG.com URLs from game pages,
//! extract game IDs from GOG.com pages, and fetch comprehensive game information
//! from the official GOG API.

use anyhow::{Context, Result};
use scraper::Html;
use crate::types::GameInfo;
use crate::config::GOG_API_BASE_URL;
use crate::http::get_http_client;
use crate::selectors::{get_gog_url_selector, get_gog_game_id_selector};

/// Extracts the official GOG.com URL from a freegogpcgames.com game page.
/// 
/// This function fetches the HTML content from the provided game page URL and searches for
/// the official GOG.com link in the "More info here" section. The link is typically found
/// in a paragraph with the format "More info here: https://www.gog.com/en/game/game_name".
/// 
/// # Arguments
/// * `game_page_url` - A string slice containing the URL of the freegogpcgames.com game page
/// 
/// # Returns
/// * `Ok(String)` - The official GOG.com URL for the game
/// * `Err(anyhow::Error)` - If the URL is invalid, the request fails, or no GOG URL is found
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::gog::get_gog_url;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let gog_url = get_gog_url("https://freegogpcgames.com/28276/iron-dungeon/").await?;
///     println!("Official GOG URL: {}", gog_url);
///     Ok(())
/// }
/// ```
pub async fn get_gog_url(game_page_url: &str) -> Result<String> {
    // Validate URL format early to fail fast on invalid input
    if !game_page_url.starts_with("http://") && !game_page_url.starts_with("https://") {
        return Err(anyhow::anyhow!("Invalid URL format: {}", game_page_url));
    }

    // Send GET request to the game page URL
    let response = get_http_client()
        .get(game_page_url)
        .send()
        .await
        .with_context(|| format!("Failed to send request to {}", game_page_url))?;

    // Check if the HTTP response indicates success
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "HTTP request failed with status: {}", 
            response.status()
        ));
    }

    // Extract the response body as text
    let body = response
        .text()
        .await
        .context("Failed to read response body")?;

    // Parse the HTML document
    let document = Html::parse_document(&body);

    // Search for the GOG.com URL using the pre-compiled selector
    document
        .select(get_gog_url_selector())
        .find_map(|element| {
            let text = element.text().collect::<String>();
            // Look for text containing "More info here:" followed by a GOG.com URL
            if text.contains("More info here:") && text.contains("gog.com") {
                // Extract the URL part after "More info here:"
                if let Some(url_start) = text.find("https://") {
                    let url_part = &text[url_start..];
                    // Find where the URL ends (usually at whitespace or end of string)
                    let url_end = url_part.find(char::is_whitespace).unwrap_or(url_part.len());
                    return Some(url_part[..url_end].to_string());
                }
            }
            None
        })
        .ok_or_else(|| anyhow::anyhow!("No GOG.com URL found on the page"))
}

/// Extracts the game ID from an official GOG.com game page.
/// 
/// This function fetches the HTML content from the provided GOG.com URL and searches for
/// the game ID in the layout div's card-product attribute. The game ID is used internally
/// by GOG for identifying games.
/// 
/// # Arguments
/// * `gog_url` - A string slice containing the official GOG.com game page URL
/// 
/// # Returns
/// * `Ok(String)` - The game ID found in the card-product attribute
/// * `Err(anyhow::Error)` - If the URL is invalid, the request fails, or no game ID is found
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::gog::get_gog_game_id;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let game_id = get_gog_game_id("https://www.gog.com/en/game/iron_dungeon").await?;
///     println!("Game ID: {}", game_id);
///     Ok(())
/// }
/// ```
pub async fn get_gog_game_id(gog_url: &str) -> Result<String> {
    // Validate URL format and ensure it's a GOG.com URL
    if !gog_url.starts_with("https://www.gog.com/") {
        return Err(anyhow::anyhow!("Invalid GOG.com URL format: {}", gog_url));
    }

    // Send GET request to the GOG.com URL
    let response = get_http_client()
        .get(gog_url)
        .send()
        .await
        .with_context(|| format!("Failed to send request to {}", gog_url))?;

    // Check if the HTTP response indicates success
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "HTTP request failed with status: {}", 
            response.status()
        ));
    }

    // Extract the response body as text
    let body = response
        .text()
        .await
        .context("Failed to read response body")?;

    // Parse the HTML document
    let document = Html::parse_document(&body);

    // Search for the game ID using the pre-compiled selector
    document
        .select(get_gog_game_id_selector())
        .find_map(|element| {
            // Look for the card-product attribute
            element.value().attr("card-product").map(|id| id.to_string())
        })
        .ok_or_else(|| anyhow::anyhow!("No game ID found in card-product attribute"))
}

/// Gets comprehensive game information from the GOG API using a game ID.
/// 
/// This function fetches detailed game information from the official GOG API,
/// including title, description, download information, screenshots, videos,
/// DLCs, system requirements, and more. The API provides much more detailed
/// information than what can be scraped from web pages.
/// 
/// # Arguments
/// * `game_id` - A string slice or u64 containing the GOG game ID
/// 
/// # Returns
/// * `Ok(GameInfo)` - Comprehensive game information from the GOG API
/// * `Err(anyhow::Error)` - If the API request fails or the game ID is not found
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::gog::get_game_info;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let game_info = get_game_info("1795284252").await?;
///     println!("Game: {} ({})", game_info.title, game_info.id);
///     println!("Description: {}", game_info.description.lead);
///     Ok(())
/// }
/// ```
pub async fn get_game_info<T: AsRef<str>>(game_id: T) -> Result<GameInfo> {
    let game_id = game_id.as_ref();
    
    // Validate that the game_id is numeric
    if game_id.parse::<u64>().is_err() {
        return Err(anyhow::anyhow!("Invalid game ID format: {}", game_id));
    }

    // Construct the API URL with expand parameters to get comprehensive information
    let api_url = format!(
        "{}{}?expand=downloads,expanded_dlcs,description,screenshots,videos,related_products,changelog",
        GOG_API_BASE_URL,
        game_id
    );

    // Send GET request to the GOG API
    let response = get_http_client()
        .get(&api_url)
        .send()
        .await
        .with_context(|| format!("Failed to send request to GOG API: {}", api_url))?;

    // Check if the HTTP response indicates success
    if !response.status().is_success() {
        return Err(anyhow::anyhow!(
            "GOG API request failed with status: {} for game ID: {}", 
            response.status(),
            game_id
        ));
    }

    // Parse the JSON response
    let game_info: GameInfo = response
        .json()
        .await
        .with_context(|| format!("Failed to parse JSON response for game ID: {}", game_id))?;

    Ok(game_info)
}