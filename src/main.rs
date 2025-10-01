use gog_games_unofficial_client::{
    search_games, 
    get_download_link, 
    get_magnet_link, 
    search_and_get_magnet,
    get_gog_url,
    get_gog_game_id,
    get_game_info
};

#[tokio::main]
async fn main() {
    // Example 1: Search for games
    println!("=== Searching for games ===");
    match search_games("cyberpunk").await {
        Ok(results) => {
            println!("Found {} results for 'cyberpunk':", results.len());
            for (i, result) in results.iter().enumerate() {
                println!("{}. {} - {}", i + 1, result.title, result.url);
            }
        }
        Err(e) => println!("Search error: {}", e),
    }

    println!("\n=== Testing magnet link extraction ===");
    let url = "https://gdl.freegogpcgames.xyz/download-gen.php?url=bWFnbmV0Oj94dD11cm46YnRpaDpEREY2NzBDNUNFRjI0MTc0MjA0M0NEMjUzNEY4M0Y1MUFFQkM1RTY3JiMwMzg7dHI9aHR0cCUzQSUyRiUyRmJ0NC50LXJ1Lm9yZyUyRmFubiUzRm1hZ25ldCYjMDM4O2RuPSU1QkRMJTVEJTIwUGFsZW8lMjBQaW5lcyUyMCU1QlAlNUQlMjAlNUJSVVMlMjAlMkIlMjBFTkclMjAlMkIlMjA3JTVEJTIwKDIwMjMlMkMlMjBTaW11bGF0aW9uJTJDJTIwRmFybSUyMHNpbXVsYXRvciklMjAoMS41LjIyJTIwJTJCJTIwMiUyMERMQyklMjAlNUJHT0clNUQ=";
    match get_magnet_link(url).await {
        Ok(magnet_link) => println!("Magnet link: {}", magnet_link),
        Err(e) => println!("Error: {}", e),
    }

    println!("\n=== Testing download link extraction ===");
    let url = "https://freegogpcgames.com/31314/paleo-pines";
    match get_download_link(url).await {
        Ok(download_link) => println!("Download link: {}", download_link),
        Err(e) => println!("Error: {}", e),
    }
    
    // Example of the complete flow: search -> game page -> download url -> magnet url
    println!("\n=== Complete flow example ===");
    match search_games("book of hours").await {
        Ok(results) => {
            if let Some(first_result) = results.first() {
                println!("Found game: {} at {}", first_result.title, first_result.url);
                
                // Get download link from the game page
                match get_download_link(&first_result.url).await {
                    Ok(download_url) => {
                        println!("Download URL: {}", download_url);
                        
                        // Get magnet link from the download URL
                        match get_magnet_link(&download_url).await {
                            Ok(magnet_link) => println!("Final magnet link: {}", magnet_link),
                            Err(e) => println!("Error getting magnet link: {}", e),
                        }
                    }
                    Err(e) => println!("Error getting download link: {}", e),
                }
            }
        }
        Err(e) => println!("Search error: {}", e),
    }
    
    // Example of the convenience function
    println!("\n=== Convenience function example ===");
    match search_and_get_magnet("cyberpunk 2077").await {
        Ok((game, magnet)) => {
            println!("Quick search result:");
            println!("Game: {}", game.title);
            println!("URL: {}", game.url);
            println!("Magnet: {}", magnet);
        }
        Err(e) => println!("Quick search error: {}", e),
    }
    
    // Example of GOG URL and Game ID extraction
    println!("\n=== GOG URL and Game ID extraction ===");
    let test_game_url = "https://freegogpcgames.com/28276/iron-dungeon/";
    
    match get_gog_url(test_game_url).await {
        Ok(gog_url) => {
            println!("Found GOG URL: {}", gog_url);
            
            // Now get the game ID from the GOG.com page
            match get_gog_game_id(&gog_url).await {
                Ok(game_id) => println!("Game ID: {}", game_id),
                Err(e) => println!("Error getting game ID: {}", e),
            }
        }
        Err(e) => println!("Error getting GOG URL: {}", e),
    }
    
    // Test with a search result
    println!("\n=== Complete flow with GOG info ===");
    match search_games("iron dungeon").await {
        Ok(results) => {
            if let Some(game) = results.first() {
                println!("Found game: {} at {}", game.title, game.url);
                
                match get_gog_url(&game.url).await {
                    Ok(gog_url) => {
                        println!("Official GOG URL: {}", gog_url);
                        
                        match get_gog_game_id(&gog_url).await {
                            Ok(game_id) => println!("Official Game ID: {}", game_id),
                            Err(e) => println!("Error getting game ID: {}", e),
                        }
                    }
                    Err(e) => println!("Error getting GOG URL: {}", e),
                }
            }
        }
        Err(e) => println!("Search error: {}", e),
    }
    
    // Example of GOG API game information retrieval
    println!("\n=== GOG API Game Information ===");
    match get_game_info("1795284252").await {
        Ok(game_info) => {
            println!("=== Game Information ===");
            println!("ID: {}", game_info.id);
            println!("Title: {}", game_info.title);
            println!("Release Date: {}", game_info.release_date);
            println!("Game Type: {}", game_info.game_type);
            
            println!("\n=== System Compatibility ===");
            println!("Windows: {}", game_info.content_system_compatibility.windows);
            println!("macOS: {}", game_info.content_system_compatibility.osx);
            println!("Linux: {}", game_info.content_system_compatibility.linux);
            
            println!("\n=== Description ===");
            println!("Lead: {}", game_info.description.lead);
            
            println!("\n=== Available Languages ===");
            for (code, name) in game_info.languages.iter().take(5) {
                println!("{}: {}", code, name);
            }
            if game_info.languages.len() > 5 {
                println!("... and {} more languages", game_info.languages.len() - 5);
            }
            
            println!("\n=== Downloads ===");
            println!("Installers: {}", game_info.downloads.installers.len());
            for installer in game_info.downloads.installers.iter().take(2) {
                println!("  - {} ({}) - {} MB", 
                    installer.name, 
                    installer.os, 
                    installer.total_size / 1024 / 1024
                );
            }
            
            println!("Patches: {}", game_info.downloads.patches.len());
            println!("Bonus Content: {}", game_info.downloads.bonus_content.len());
            
            if !game_info.expanded_dlcs.is_empty() {
                println!("\n=== DLCs ===");
                for dlc in game_info.expanded_dlcs.iter().take(3) {
                    println!("  - {} ({})", dlc.title, dlc.id);
                }
            }
            
            println!("\n=== Media ===");
            println!("Screenshots: {}", game_info.screenshots.len());
            println!("Videos: {}", game_info.videos.len());
        }
        Err(e) => println!("Error getting game info: {}", e),
    }
}
