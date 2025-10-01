//! GOG Games Unofficial Client
//! 
//! This library provides functionality to search for games, extract magnet links and download links
//! from GOG game pages, and fetch comprehensive game information from the official GOG API.
//! It uses web scraping techniques to parse HTML content and extract relevant download information.
//! 
//! # Main Modules
//! 
//! - [`search`] - Search for games by name and get a list of results
//! - [`downloads`] - Extract download URLs and magnet links from game pages
//! - [`gog`] - Integration with GOG.com for official game information
//! - [`convenience`] - High-level functions that combine multiple operations
//! - [`types`] - Data structures used throughout the library
//! 
//! # Data Flow
//! 
//! The typical workflow is:
//! 1. Search for a game using [`search::search_games()`]
//! 2. Select a game from the results
//! 3. Get the download URL from the game page using [`downloads::get_download_link()`]
//! 4. Get the final magnet link using [`downloads::get_magnet_link()`]
//! 
//! Or simply use [`convenience::search_and_get_magnet()`] to do all steps at once.
//! 
//! # Examples
//! 
//! ```rust,no_run
//! use gog_games_unofficial_client::search::search_games;
//! use gog_games_unofficial_client::downloads::{get_download_link, get_magnet_link};
//! 
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Search for games
//!     let results = search_games("cyberpunk").await?;
//!     
//!     if let Some(game) = results.first() {
//!         println!("Found: {}", game.title);
//!         
//!         // Get download link
//!         let download_url = get_download_link(&game.url).await?;
//!         
//!         // Get magnet link
//!         let magnet = get_magnet_link(&download_url).await?;
//!         
//!         println!("Magnet: {}", magnet);
//!     }
//!     
//!     Ok(())
//! }
//! ```

pub mod types;
pub mod config;
pub mod http;
pub mod selectors;
pub mod search;
pub mod downloads;
pub mod gog;
pub mod convenience;

// Re-export commonly used types and functions for convenience
pub use types::{SearchResult, GameInfo};
pub use search::search_games;
pub use downloads::{get_download_link, get_magnet_link};
pub use gog::{get_gog_url, get_gog_game_id, get_game_info};
pub use convenience::search_and_get_magnet;