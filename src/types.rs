//! Type definitions for the GOG Games Unofficial Client
//! 
//! This module contains all the data structures used throughout the application,
//! including search results, game information from the GOG API, and related types.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Search result item representing a game found in search
#[derive(Debug, Clone)]
pub struct SearchResult {
    /// The title/name of the game
    pub title: String,
    /// The URL to the game's page
    pub url: String,
}

/// Game information from GOG API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GameInfo {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub release_date: String,
    pub is_pre_order: bool,
    pub game_type: String,
    pub content_system_compatibility: SystemCompatibility,
    pub languages: HashMap<String, String>,
    pub description: GameDescription,
    pub images: GameImages,
    pub downloads: GameDownloads,
    #[serde(default)]
    pub screenshots: Vec<Screenshot>,
    #[serde(default)]
    pub videos: Vec<Video>,
    #[serde(default)]
    pub expanded_dlcs: Vec<DlcInfo>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SystemCompatibility {
    pub windows: bool,
    pub osx: bool,
    pub linux: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GameDescription {
    pub lead: String,
    pub full: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GameImages {
    pub background: String,
    pub logo: String,
    pub logo2x: String,
    pub icon: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GameDownloads {
    #[serde(default)]
    pub installers: Vec<Installer>,
    #[serde(default)]
    pub patches: Vec<Patch>,
    #[serde(default)]
    pub bonus_content: Vec<BonusContent>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Installer {
    pub id: String,
    pub name: String,
    pub os: String,
    pub language: String,
    pub language_full: String,
    pub version: String,
    pub total_size: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Patch {
    pub id: String,
    pub name: String,
    pub os: String,
    pub language: String,
    pub language_full: String,
    pub version: String,
    pub total_size: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BonusContent {
    pub id: u64,
    pub name: String,
    #[serde(rename = "type")]
    pub content_type: String,
    pub count: u32,
    pub total_size: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Screenshot {
    pub image_id: String,
    pub formatter_template_url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Video {
    pub video_url: String,
    pub thumbnail_url: String,
    pub provider: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct DlcInfo {
    pub id: u64,
    pub title: String,
    pub slug: String,
    pub game_type: String,
    pub release_date: String,
    pub is_installable: bool,
}