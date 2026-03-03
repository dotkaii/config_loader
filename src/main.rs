use std::collections::HashMap;
use std::fs;
use std::io;

#[derive(Debug)]
struct Config {
    host: String,
    port: u16,
    debug: bool,
    max_connections: usize,
}

fn parse_config_file(path: &str) -> io::Result<HashMap<String, String>> {
    let content = fs::read_to_string(path)?;
    let mut map = HashMap::new();

    for (line_number, line) in content.lines().enumerate() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split('=').collect();

        if parts.len() != 2 {
            eprintln!("Warning: Invalid line {}: '{}'", line_number + 1, line);
            continue;
        }

        map.insert(parts[0].trim().to_string(),
                   parts[1].trim().to_string());
    }

    Ok(map)
}

fn build_config(map: HashMap<String, String>) -> Result<Config, String> {
    let host = map.get("host")
        .cloned()
        .unwrap_or_else(|| "127.0.0.1".to_string());

    let port = match map.get("port") {
        Some(p) => p.parse::<u16>()
            .map_err(|_| "Invalid port number")?,
        None => return Err("Missing required field: port".into()),
    };

    let debug = map.get("debug")
        .map(|d| d == "true")
        .unwrap_or(false);

    let max_connections = map.get("max_connections")
        .map(|m| m.parse::<usize>()
            .map_err(|_| "Invalid max_connections"))
        .unwrap_or(Ok(10))?;

    Ok(Config {
        host,
        port,
        debug,
        max_connections,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_map = parse_config_file("config.txt")?;
    let config = build_config(raw_map)
        .map_err(|e| format!("Config error: {}", e))?;

    println!("{:#?}", config);

    Ok(())
}