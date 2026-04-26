use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Computes the SHA-256 hash of a file, reading it in chunks to keep memory usage low.
fn compute_sha256(path: &Path) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 8192]; // Read in 8KB chunks

    loop {
        let bytes_read = file.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }

    let result = hasher.finalize();
    Ok(hex::encode(result))
}

fn main() {
    // Get the directory to scan from command line arguments, default to current dir
    let args: Vec<String> = env::args().collect();
    let target_dir = if args.len() > 1 { &args[1] } else { "." };

    println!("Scanning directory: {}", target_dir);

    // Step 1: Group files by their size
    let mut size_map: HashMap<u64, Vec<PathBuf>> = HashMap::new();

    for entry in WalkDir::new(target_dir).into_iter().filter_map(Result::ok) {
        let path = entry.path();
        
        // Only process files (skip directories, symlinks, etc.)
        if path.is_file() {
            if let Ok(metadata) = fs::metadata(path) {
                let size = metadata.len();
                // We ignore 0-byte files as they are trivially identical
                if size > 0 {
                    size_map.entry(size).or_default().push(path.to_path_buf());
                }
            }
        }
    }

    // Step 2: For files with matching sizes, compute and compare SHA-256 hashes
    let mut hash_map: HashMap<String, Vec<PathBuf>> = HashMap::new();

    // Filter out unique file sizes (if a size only appears once, it has no duplicates)
    let potential_duplicates = size_map.values().filter(|paths| paths.len() > 1);

    for paths in potential_duplicates {
        for path in paths {
            match compute_sha256(path) {
                Ok(hash) => {
                    hash_map.entry(hash).or_default().push(path.clone());
                }
                Err(e) => eprintln!("Failed to read file {}: {}", path.display(), e),
            }
        }
    }

    // Step 3: Print the actual duplicates found
    let mut found_duplicates = false;
    
    for (hash, paths) in hash_map.iter().filter(|(_, paths)| paths.len() > 1) {
        found_duplicates = true;
        println!("\n--- Duplicate File Set ---");
        println!("SHA-256: {}", hash);
        for path in paths {
            println!("  - {}", path.display());
        }
    }

    if !found_duplicates {
        println!("\nNo duplicate files found.");
    }
}