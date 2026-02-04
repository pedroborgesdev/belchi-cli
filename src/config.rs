use once_cell::sync::Lazy;
use std::path::PathBuf;
use std::env;
use std::fs;

pub const API_URL: &str = "http://bellchi.com";

pub static _EXECUTABLE_DIR: Lazy<PathBuf> = Lazy::new(|| {
    env::current_exe()
        .expect("failed to get current executable path")
        .parent()
        .expect("executable must have a parent directory")
        .to_path_buf()
});

pub static STAGE_PATH: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().expect("failed to get local data directory");
    path.push(".bellchi/stage");

    if !path.exists() {
        fs::create_dir_all(&path).expect("failed to create stage path");
    } 

    path
});

pub static STAGE_PATH_LOCAL: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().expect("failed to get local data directory");
    path.push(".bellchi/stage/local");

    if !path.exists() {
        fs::create_dir_all(&path).expect("failed to create stage path");
    } 

    path
});

pub static STAGE_PATH_ONLINE: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().expect("failed to get local data directory");
    path.push(".bellchi/stage/online");

    if !path.exists() {
        fs::create_dir_all(&path).expect("failed to create stage path");
    } 
    
    path
});


pub static PROGRAM_PATH: Lazy<PathBuf> = Lazy::new(|| {
    let mut path = dirs::data_local_dir().expect("failed to get local data directory");
    path.push(".bellchi/");

    if !path.exists() {
        println!("program folder not found. Trying create");
        fs::create_dir_all(&path).expect("failed to create program path");
        println!("program folder has been created");
    } 

    path
});

