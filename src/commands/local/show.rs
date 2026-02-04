use std::fs;
use std::path::Path;

use crate::config::{STAGE_PATH_LOCAL, STAGE_PATH_ONLINE};

pub fn run() {
    println!("Listing staged packages...\n");

    // Função auxiliar para listar pacotes de um caminho específico
    fn list_packages(path: &Path, label: &str) -> usize {
        println!("Checking {}...", label);

        if !path.exists() {
            println!("  - Directory does not exist: {}\n", path.display());
            return 0;
        }

        let entries = match fs::read_dir(path) {
            Ok(e) => e,
            Err(_) => {
                println!("  - Failed to read directory contents: {}\n", path.display());
                return 0;
            }
        };

        let mut count = 0;

        for entry in entries {
            match entry {
                Ok(entry) => {
                    let file_path = entry.path();

                    if file_path.extension().and_then(|ext| ext.to_str()) == Some("bellchi") {
                        if let Some(file_name) = file_path.file_stem() {
                            println!("  - {}", file_name.to_string_lossy());
                            count += 1;
                        }
                    }
                }
                Err(_) => {
                    println!("  - Failed to process a file entry.");
                }
            }
        }

        if count == 0 {
            println!("  - No packages found in {}\n", label);
        } else {
            println!("  - Total in {}: {}\n", label, count);
        }

        count
    }

    let local_count = list_packages(&STAGE_PATH_LOCAL, "Local Stage");
    let online_count = list_packages(&STAGE_PATH_ONLINE, "Online Stage");

    let total = local_count + online_count;

    if total == 0 {
        println!("No staged packages found in either local or online stage.");
        println!("Ensure package files are correctly placed in the respective directories.\n");
    } else {
        println!("Total packages found across both stages: {}\n", total);
    }
}
