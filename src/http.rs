//! HTTP client utilities for the GOG Games Unofficial Client
//! 
//! This module provides a configured HTTP client with appropriate
//! timeout and user agent settings for web scraping.

use reqwest::Client;
use std::sync::OnceLock;
use std::time::Duration;

/// Configured HTTP client with timeout and user agent settings
/// Uses a realistic browser user agent to avoid being blocked by websites
static HTTP_CLIENT: OnceLock<Client> = OnceLock::new();

/// Returns a reference to the configured HTTP client.
/// 
/// This function uses lazy initialization to create the HTTP client only once.
/// The client is configured with:
/// - 30-second timeout for requests
/// - Realistic browser user agent to avoid being blocked
/// 
/// # Returns
/// A reference to the configured reqwest Client
pub fn get_http_client() -> &'static Client {
    HTTP_CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .build()
            .expect("Failed to create HTTP client")
    })
}