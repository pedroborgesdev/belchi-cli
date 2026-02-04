use std::fs;
use std::path::Path;

use crate::config::{STAGE_PATH_LOCAL, STAGE_PATH_ONLINE};

pub fn run(file: &str) {
    let (stage_path, clean_file) = if file.starts_with('@') {
        (
            STAGE_PATH_ONLINE.display().to_string(),
            file.trim_start_matches('@'), // Remove o '@' do começo
        )
    } else {
        (
            STAGE_PATH_LOCAL.display().to_string(),
            file,
        )
    };

    let stage_file_path = Path::new(&stage_path).join(format!("{}.bellchi", clean_file));

    println!("Deleting package '{}' from stage...", clean_file);

    if !stage_file_path.exists() {
        println!("Failed to locate file in stage path.");
        println!("Reason: Package not found in the configured stage directory\n");
        return;
    }

    match fs::remove_file(&stage_file_path) {
        Ok(_) => {
            println!("\nPackage successfully deleted from stage.");
        }
        Err(_) => {
            println!("Failed to delete package from stage.");
            println!("Reason: Unable to remove specified file\n");
        }
    }
}
