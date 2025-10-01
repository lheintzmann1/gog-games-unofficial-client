//! Download and magnet link extraction functionality
//! 
//! This module provides functions to extract download links and magnet links
//! from various GOG-related pages.

use anyhow::{Context, Result};
use scraper::Html;
use crate::config::{MAGNET_LINK_PREFIX, DOWNLOAD_LINK_PREFIX};
use crate::http::get_http_client;
use crate::selectors::{get_magnet_selector, get_download_selector};

/// Extracts a magnet link from a given webpage URL.
/// 
/// This function fetches the HTML content from the provided URL and searches for
/// magnet links using CSS selectors. It validates the URL format, handles HTTP
/// errors, and efficiently searches for magnet links that match the expected format.
/// 
/// # Arguments
/// * `url` - A string slice containing the URL to scrape for magnet links
/// 
/// # Returns
/// * `Ok(String)` - The first valid magnet link found on the page
/// * `Err(anyhow::Error)` - If the URL is invalid, the request fails, or no magnet link is found
/// 
/// # Errors
/// This function will return an error if:
/// - The URL format is invalid (not starting with http:// or https://)
/// - The HTTP request fails (network error, timeout, etc.)
/// - The HTTP response status is not successful (4xx, 5xx status codes)
/// - No magnet link is found on the page
/// - The response body cannot be read as text
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::downloads::get_magnet_link;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let magnet = get_magnet_link("https://gdl.freegogpcgames.xyz/download-gen.php?url=bWFnbmV0Oj94dD11cm46YnRpaDpkMDUwOGFlZTU3NTJlZWIzNjYzYjQxY2UyYWMxYzY1ZDRiY2U4ZWZiJiMwMzg7ZG49YXp0ZWNzX3RoZV9sYXN0X3N1bl84NTI4NCYjMDM4O3hsPTQ3MTQ2NjE1NDcmIzAzODt0cj11ZHAlM0ElMkYlMkZ0cmFja2VyLm9wZW50cmFja3Iub3JnJTNBMTMzNyUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGb3Blbi5kZW1vbmlpLmNvbSUzQTEzMzclMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRm9wZW4uc3RlYWx0aC5zaSUzQTgwJTJGYW5ub3VuY2UmIzAzODt0cj11ZHAlM0ElMkYlMkZ0cmFja2VyLnNydjAwLmNvbSUzQTY5NjklMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRm9wZW50cmFja2VyLmlvJTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGdHRrMi5uYmFvbmxpbmVzZXJ2aWNlLmNvbSUzQTY5NjklMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRnRyYWNrZXIudHJ5aGFja3gub3JnJTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGdHJhY2tlci5wbHguaW0lM0E2OTY5JTJGYW5ub3VuY2UmIzAzODt0cj11ZHAlM0ElMkYlMkZ0cmFja2VyLmZpbGVtYWlsLmNvbSUzQTY5NjklMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRnRyNGNrM3IuZHVja2Rucy5vcmclM0E2OTY5JTJGYW5ub3VuY2UmIzAzODt0cj11ZHAlM0ElMkYlMkZ0Lm92ZXJmbG93LmJpeiUzQTY5NjklMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRnJldHJhY2tlcjAxLW1zay12aXJ0LmNvcmJpbmEubmV0JTNBODAlMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRnJldHJhY2tlci5sYW50YS5tZSUzQTI3MTAlMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRnA0cC5hcmVuYWJnLmNvbSUzQTEzMzclMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRmlwdjRhbm5vdW5jZS5za3RvcnJlbnQuZXUlM0E2OTY5JTJGYW5ub3VuY2UmIzAzODt0cj11ZHAlM0ElMkYlMkZldmFuLmltJTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGZDQwOTY5LmFjb2QucmVncnVjb2xvLnJ1JTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGYmFuZGl0by5ieXRlcnVubmVyLmlvJTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGNmFoZGR1dGIxdWNjM2NwLnJ1JTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9dWRwJTNBJTJGJTJGMWMucHJlbWllcnphbC5ydSUzQTY5NjklMkZhbm5vdW5jZSYjMDM4O3RyPWh0dHBzJTNBJTJGJTJGdHJhY2tlci56aHVxaXkudG9wJTNBNDQzJTJGYW5ub3VuY2UmIzAzODt0cj1odHRwcyUzQSUyRiUyRnRyYWNrZXIueWVtZWt5ZWRpbS5jb20lM0E0NDMlMkZhbm5vdW5jZSYjMDM4O3RyPWh0dHBzJTNBJTJGJTJGdHJhY2tlci5tb2VibG9nLmNuJTNBNDQzJTJGYW5ub3VuY2UmIzAzODt0cj1odHRwcyUzQSUyRiUyRnRyYWNrZXIubGVlY2hzaGllbGQubGluayUzQTQ0MyUyRmFubm91bmNlJiMwMzg7dHI9aHR0cHMlM0ElMkYlMkZ0cmFja2VyLmdjcmVud3AudG9wJTNBNDQzJTJGYW5ub3VuY2UmIzAzODt0cj1odHRwcyUzQSUyRiUyRnRyYWNrZXIuYnQ0Zy5jb20lM0E0NDMlMkZhbm5vdW5jZSYjMDM4O3RyPWh0dHBzJTNBJTJGJTJGdHIuenVraXp1a2kub3JnJTNBNDQzJTJGYW5ub3VuY2UmIzAzODt0cj11ZHAlM0ElMkYlMkZ0cmFja2VyLnZhbGV0ZS50ZiUzQTk5OTklMkZhbm5vdW5jZSYjMDM4O3RyPXVkcCUzQSUyRiUyRndlcHpvbmUubmV0JTNBNjk2OSUyRmFubm91bmNlJiMwMzg7dHI9aHR0cHMlM0ElMkYlMkZ0cmFja2VyLmdob3N0Y2h1LXNlcnZpY2VzLnRvcCUzQTQ0MyUyRmFubm91bmNlJiMwMzg7dHI9aHR0cCUzQSUyRiUyRndlcHpvbmUubmV0JTNBNjk2OSUyRmFubm91bmNl").await?;
///     println!("Found magnet link: {}", magnet);
///     Ok(())
/// }
/// ```
pub async fn get_magnet_link(url: &str) -> Result<String> {
    // Validate URL format early to fail fast on invalid input
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(anyhow::anyhow!("Invalid URL format: {}", url));
    }

    // Send GET request to the target URL
    let response = get_http_client()
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to send request to {}", url))?;

    // Check if the HTTP response indicates success (2xx status codes)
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

    // Parse the HTML document for processing
    let document = Html::parse_document(&body);

    // Search for magnet links using the pre-compiled selector
    // Use find_map for efficient iteration that stops at the first match
    document
        .select(get_magnet_selector())
        .find_map(|element| {
            element.value().attr("href").and_then(|href| {
                // Validate that the href is actually a magnet link with the expected format
                if href.starts_with(MAGNET_LINK_PREFIX) {
                    Some(href.to_string())
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| anyhow::anyhow!("No magnet link found on the page"))
}

/// Extracts a download link from a given webpage URL.
/// 
/// This function fetches the HTML content from the provided URL and searches for
/// download links using CSS selectors. It specifically looks for links that start
/// with the GOG download generation service prefix and are located in download button elements.
/// 
/// # Arguments
/// * `url` - A string slice containing the URL to scrape for download links
/// 
/// # Returns
/// * `Ok(String)` - The first valid download link found on the page
/// * `Err(anyhow::Error)` - If the URL is invalid, the request fails, or no download link is found
/// 
/// # Errors
/// This function will return an error if:
/// - The URL format is invalid (not starting with http:// or https://)
/// - The HTTP request fails (network error, timeout, etc.)
/// - The HTTP response status is not successful (4xx, 5xx status codes)
/// - No download link is found at the expected location on the page
/// - The response body cannot be read as text
/// 
/// # Examples
/// ```
/// use gog_games_unofficial_client::downloads::get_download_link;
/// 
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///     let download_url = get_download_link("https://freegogpcgames.com/31853/aztecs-the-last-sun/").await?;
///     println!("Found download link: {}", download_url);
///     Ok(())
/// }
/// ```
pub async fn get_download_link(url: &str) -> Result<String> {
    // Validate URL format early to fail fast on invalid input
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(anyhow::anyhow!("Invalid URL format: {}", url));
    }

    // Send GET request to the target URL
    let response = get_http_client()
        .get(url)
        .send()
        .await
        .with_context(|| format!("Failed to send request to {}", url))?;

    // Check if the HTTP response indicates success (2xx status codes)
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

    // Parse the HTML document for processing
    let document = Html::parse_document(&body);

    // Search for download link using the specific CSS selector for download buttons
    // This targets the specific location where download links are expected to be found
    document
        .select(get_download_selector())
        .find_map(|element| {
            element.value().attr("href").and_then(|href| {
                // Validate that the href matches the expected download link format
                if href.starts_with(DOWNLOAD_LINK_PREFIX) {
                    Some(href.to_string())
                } else {
                    None
                }
            })
        })
        .ok_or_else(|| anyhow::anyhow!("No download link found at the specified location"))
}