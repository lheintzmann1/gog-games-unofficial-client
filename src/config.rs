//! Configuration constants for the GOG Games Unofficial Client
//! 
//! This module contains all the URL constants and configuration values
//! used throughout the application.

/// Prefix for magnet links using BitTorrent hash format
pub const MAGNET_LINK_PREFIX: &str = "magnet:?xt=urn:btih:";

/// Base URL prefix for GOG download generation service
pub const DOWNLOAD_LINK_PREFIX: &str = "https://gdl.freegogpcgames.xyz/download-gen.php?url=";

/// Base URL for search functionality
pub const SEARCH_BASE_URL: &str = "https://freegogpcgames.com/?s=";

/// Base URL for GOG API
pub const GOG_API_BASE_URL: &str = "https://api.gog.com/products/";