# GOG Games Unofficial Client

A Rust library for searching and downloading GOG games through unofficial sources, with integration to the official GOG API for comprehensive game information.

## Features

- **Search Games**: Search for games on freegogpcgames.com
- **Extract Links**: Get download URLs and magnet links
- **GOG Integration**: Extract official GOG.com URLs and game IDs
- **Game Information**: Fetch comprehensive game details from GOG API
- **Convenience Functions**: High-level functions for common workflows

## Architecture

The project is modularized into several focused modules:

### Core Modules

- **`types`** - Data structures (SearchResult, GameInfo, etc.)
- **`config`** - Configuration constants and URLs
- **`http`** - HTTP client configuration
- **`selectors`** - Pre-compiled CSS selectors for web scraping

### Feature Modules

- **`search`** - Game search functionality
- **`downloads`** - Download and magnet link extraction
- **`gog`** - GOG.com integration and API access
- **`convenience`** - High-level convenience functions

## Usage

### Library Usage

Add to your `Cargo.toml`:

```toml
[dependencies]
gog-games-unofficial-client = "0.1.0"
```

### Basic Search

```rust
use gog_games_unofficial_client::search_games;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let results = search_games("cyberpunk").await?;
    
    for result in results {
        println!("Found: {} at {}", result.title, result.url);
    }
    
    Ok(())
}
```

### Complete Workflow

```rust
use gog_games_unofficial_client::{search_games, get_download_link, get_magnet_link};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Search for games
    let results = search_games("iron dungeon").await?;
    
    if let Some(game) = results.first() {
        // Get download link from game page
        let download_url = get_download_link(&game.url).await?;
        
        // Get magnet link from download URL
        let magnet = get_magnet_link(&download_url).await?;
        
        println!("Magnet: {}", magnet);
    }
    
    Ok(())
}
```

### Convenience Function

```rust
use gog_games_unofficial_client::search_and_get_magnet;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (game, magnet) = search_and_get_magnet("cyberpunk 2077").await?;
    println!("Found {} with magnet: {}", game.title, magnet);
    Ok(())
}
```

### GOG API Integration

```rust
use gog_games_unofficial_client::{get_gog_url, get_gog_game_id, get_game_info};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let game_url = "https://freegogpcgames.com/28276/iron-dungeon/";
    
    // Extract official GOG URL
    let gog_url = get_gog_url(game_url).await?;
    
    // Extract game ID from GOG page
    let game_id = get_gog_game_id(&gog_url).await?;
    
    // Get comprehensive game information
    let game_info = get_game_info(&game_id).await?;
    
    println!("Game: {} ({})", game_info.title, game_info.id);
    println!("Description: {}", game_info.description.lead);
    
    Ok(())
}
```

## Data Flow

The typical workflow follows this pattern:

1. **Search** → Find games using `search_games()`
2. **Game Page** → Extract download URL using `get_download_link()`
3. **Download URL** → Extract magnet link using `get_magnet_link()`
4. **Optional**: Get official info via `get_gog_url()` → `get_gog_game_id()` → `get_game_info()`

## CLI Usage

Run the example application:

```bash
cargo run
```

This will demonstrate all functionality including:

- Game searching
- Link extraction
- GOG integration
- API information retrieval

## Dependencies

- `reqwest` - HTTP client with JSON support
- `scraper` - HTML parsing and CSS selector support
- `serde` - JSON serialization/deserialization
- `anyhow` - Error handling
- `urlencoding` - URL encoding for search queries
- `tokio` - Async runtime

## Project Structure

```text
src/
├── lib.rs          # Library entry point with re-exports
├── main.rs         # CLI example application
├── types.rs        # Data structures and type definitions
├── config.rs       # Configuration constants
├── http.rs         # HTTP client utilities
├── selectors.rs    # CSS selector management
├── search.rs       # Game search functionality
├── downloads.rs    # Download/magnet link extraction
├── gog.rs          # GOG.com integration
└── convenience.rs  # High-level convenience functions
```

## Disclaimer

This project is for educational purposes only. Use at your own risk and discretion.

Not endorsed by GOG.com, CD PROJEKT, or freegogpcgames.com.

The author is not responsible for any malicious software, legal issues, or other consequences from using this software. Please support developers by purchasing games officially.

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
