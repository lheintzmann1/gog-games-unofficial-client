//! CSS selector utilities for web scraping
//! 
//! This module provides pre-compiled CSS selectors for efficient
//! web scraping operations across different parts of the application.

use scraper::Selector;
use std::sync::OnceLock;

/// Pre-compiled CSS selector for magnet links to improve performance
/// This selector targets anchor tags with href attributes starting with "magnet:"
static LINK_SELECTOR: OnceLock<Selector> = OnceLock::new();

/// Pre-compiled CSS selector for download buttons
/// This targets elements with the "download-btn" class
static DOWNLOAD_SELECTOR: OnceLock<Selector> = OnceLock::new();

/// Pre-compiled CSS selector for search result titles and links
/// This targets the specific structure of search results on the GOG site
static SEARCH_RESULT_SELECTOR: OnceLock<Selector> = OnceLock::new();

/// Pre-compiled CSS selector for GOG.com URL extraction from game pages
/// This targets the "More info here" section containing the official GOG link
static GOG_URL_SELECTOR: OnceLock<Selector> = OnceLock::new();

/// Pre-compiled CSS selector for game ID extraction from GOG.com pages
/// This targets the layout div with the card-product attribute
static GOG_GAME_ID_SELECTOR: OnceLock<Selector> = OnceLock::new();

/// Returns a reference to the pre-compiled CSS selector for magnet links.
/// 
/// This function uses lazy initialization to compile the CSS selector only once
/// when first called, improving performance for subsequent calls.
/// 
/// # Returns
/// A reference to a CSS selector that matches anchor tags with magnet link hrefs
pub fn get_magnet_selector() -> &'static Selector {
    LINK_SELECTOR.get_or_init(|| {
        Selector::parse("a[href^='magnet:']")
            .expect("Failed to compile CSS selector")
    })
}

/// Returns a reference to the pre-compiled CSS selector for download buttons.
/// 
/// This function uses lazy initialization to compile the CSS selector only once.
/// The selector targets elements with the "download-btn" class, which corresponds
/// to the download button location on GOG game pages.
/// 
/// # Returns
/// A reference to a CSS selector that matches download button elements
pub fn get_download_selector() -> &'static Selector {
    DOWNLOAD_SELECTOR.get_or_init(|| {
        // Original XPath: /html/body/div[2]/div/div[1]/main/article/div/div/p[7]/strong/a
        // Converted to CSS selector for better compatibility
        Selector::parse(".download-btn")
            .expect("Failed to compile download CSS selector")
    })
}

/// Returns a reference to the pre-compiled CSS selector for search results.
/// 
/// This function uses lazy initialization to compile the CSS selector only once.
/// The selector targets the specific structure of search results on the GOG site,
/// looking for post headers with title links.
/// 
/// # Returns
/// A reference to a CSS selector that matches search result elements
pub fn get_search_result_selector() -> &'static Selector {
    SEARCH_RESULT_SELECTOR.get_or_init(|| {
        // CSS selector based on the structure: header > h2 > a
        // This matches the pattern where search results are displayed
        Selector::parse("header h2 a")
            .expect("Failed to compile search result CSS selector")
    })
}

/// Returns a reference to the pre-compiled CSS selector for GOG.com URLs.
/// 
/// This function uses lazy initialization to compile the CSS selector only once.
/// The selector targets the "More info here" section on game pages.
/// 
/// # Returns
/// A reference to a CSS selector that matches the GOG URL elements
pub fn get_gog_url_selector() -> &'static Selector {
    GOG_URL_SELECTOR.get_or_init(|| {
        // CSS selector for the specific paragraph containing the GOG.com link
        Selector::parse("#more-info > p:nth-child(6)")
            .expect("Failed to compile GOG URL CSS selector")
    })
}

/// Returns a reference to the pre-compiled CSS selector for GOG game IDs.
/// 
/// This function uses lazy initialization to compile the CSS selector only once.
/// The selector targets the layout div with card-product attribute on GOG.com.
/// 
/// # Returns
/// A reference to a CSS selector that matches the game ID elements
pub fn get_gog_game_id_selector() -> &'static Selector {
    GOG_GAME_ID_SELECTOR.get_or_init(|| {
        // CSS selector for the layout div containing the card-product attribute
        Selector::parse(".layout")
            .expect("Failed to compile GOG game ID CSS selector")
    })
}