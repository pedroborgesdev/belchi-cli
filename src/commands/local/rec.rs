use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, BufRead};
use std::path::{Path, PathBuf};

use crate::config::STAGE_PATH_LOCAL;

#[derive(Debug)]
struct ProjectStructure {
    name: String,
    version: String,
    folders: Vec<(usize, String)>,
    files: Vec<(usize, usize, String)>,
    contents: Vec<(usize, String)>,
    ignore_dirs: Vec<String>,
    ignore_exts: Vec<String>,
}

impl ProjectStructure {
    fn new() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            folders: Vec::new(),
            files: Vec::new(),
            contents: Vec::new(),
            ignore_dirs: Vec::new(),
            ignore_exts: Vec::new(),
        }
    }

    fn load_conf(&mut self, conf_path: &Path) -> io::Result<()> {
        let file = fs::File::open(conf_path)?;
        let reader = io::BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if let Some(name_value) = trimmed.strip_prefix("NAME =") {
                self.name = name_value.trim().to_string();
            } else if let Some(version_value) = trimmed.strip_prefix("VERSION =") {
                self.version = version_value.trim().to_string();
            } else if trimmed.starts_with('*') || trimmed.starts_with('/') {
                // ignorar: handled separately
            } else {
                // ignorar: handled separately
            }
        }
        Ok(())
    }

    fn load_ignore_from_conf(&mut self, conf_path: &Path) -> io::Result<()> {
        self.load_ignore_file(conf_path)
    }

    fn load_ignore_file(&mut self, path: &Path) -> io::Result<()> {
        let file = fs::File::open(path)?;
        let reader = io::BufReader::new(file);

        for line in reader.lines() {
            let line = line?;
            let trimmed = line.trim();

            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            if trimmed.starts_with('*') {
                if let Some(ext) = trimmed.strip_prefix("*.") {
                    self.ignore_exts.push(ext.to_lowercase());
                }
            } else {
                let cleaned = trimmed.trim_start_matches('/').to_string();
                self.ignore_dirs.push(cleaned);
            }
        }

        let forbidden = [".bellchi", "bellchi.lock", "bellchi.conf"];

        let mut found_forbidden = Vec::new();

        for forbidden_item in forbidden.iter() {
            if self.ignore_dirs.iter().any(|d| d == forbidden_item)
                || self.ignore_exts.iter().any(|e| e == forbidden_item)
            {
                found_forbidden.push(*forbidden_item);
            }
        }

        if !found_forbidden.is_empty() {
            let mut msg = String::from("bellchi files and folder cannot be ignored in the package, remove them from IGNORE and try again.\nRemove these files or folders: ");
            for (i, item) in found_forbidden.iter().enumerate() {
                if i > 0 {
                    msg.push_str(", ");
                }
                msg.push_str(&format!("'{}'", item));
            }
            msg.push('\n');

            return Err(io::Error::new(io::ErrorKind::Other, msg));
        }

        Ok(())
    }

    fn should_ignore(&self, path: &Path) -> bool {
        let forbidden = [".bellchi", "bellchi.lock", "bellchi.conf"];

        let is_forbidden = forbidden.iter().any(|f| {
            path.ends_with(f) || path.to_string_lossy().contains(".bellchi/")
        });

        if is_forbidden {
            return false;
        }

        let dir_name = path.file_name().and_then(|n| n.to_str());

        let ignored_dir = match dir_name {
            Some(_) => self.ignore_dirs.iter().any(|d| {
                path.components().any(|c| c.as_os_str().to_str().map_or(false, |s| s == d))
            }),
            None => false,
        };

        let ignored_ext = path
            .extension()
            .and_then(|ext| ext.to_str())
            .map_or(false, |ext| self.ignore_exts.contains(&ext.to_lowercase()));

        ignored_dir || ignored_ext
    }

    fn scan_directory(&mut self, base_path: &Path) -> io::Result<()> {
        println!("Scanning project directory structure");

        let locked_exts = Self::load_locked_extensions(Path::new(".bellchi/bellchi.lock"))?;

        let mut folder_map = HashMap::new();
        let mut file_counter = 0;

        self.index_folders(base_path, base_path, &mut folder_map)?;

        for entry in walkdir::WalkDir::new(base_path).into_iter().filter_map(Result::ok) {
            let path = entry.path();

            if self.should_ignore(path) || !entry.file_type().is_file() {
                continue;
            }

            if path.extension().is_none() {
                continue;
            }

            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if locked_exts.contains(&ext.to_lowercase()) {
                    continue;
                }
            }

            let parent_path = path.parent().unwrap_or(base_path);
            let parent_key = parent_path
                .strip_prefix(base_path)
                .unwrap_or(parent_path)
                .to_string_lossy()
                .to_string();

            let folder_index = *folder_map.get(&parent_key).unwrap_or(&0);
            let file_name = path.file_name().unwrap().to_string_lossy().into_owned();

            self.files.push((file_counter, folder_index, file_name));

            match fs::read_to_string(path) {
                Ok(content) => {
                    self.contents.push((file_counter, content));
                }
                Err(_e) => {
                    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                        if let Err(e) = add_lock_extension(ext) {
                            eprintln!("Failed to update lock file for extension {}: {:?}", ext, e);
                        }
                    }
                    continue;
                }
            }

            file_counter += 1;
        }

        Ok(())
    }

    fn load_locked_extensions(lock_path: &Path) -> io::Result<HashSet<String>> {
        let mut locked = HashSet::new();

        if lock_path.exists() {
            let content = fs::read_to_string(lock_path)?;
            let mut inside_lock_block = false;

            for line in content.lines() {
                let trimmed = line.trim();

                if trimmed.starts_with("LOCK") && trimmed.contains('[') {
                    inside_lock_block = true;
                    continue;
                }
                if inside_lock_block {
                    if trimmed.starts_with(']') {
                        break;
                    }

                    if trimmed.starts_with("*.") {
                        if let Some(ext) = trimmed.strip_prefix("*.") {
                            locked.insert(ext.to_lowercase());
                        }
                    }
                }
            }
        }

        Ok(locked)
    }

    fn index_folders(
        &mut self,
        base: &Path,
        current: &Path,
        map: &mut HashMap<String, usize>,
    ) -> io::Result<()> {
        if map.is_empty() {
            self.folders.push((0, "./".to_string()));
            map.insert("".to_string(), 0);
        }

        if self.should_ignore(current) {
            return Ok(());
        }

        let relative = current.strip_prefix(base).unwrap_or(current);
        let key = relative.to_string_lossy();

        if !key.is_empty() && !map.contains_key(key.as_ref()) {
            let index = self.folders.len();
            self.folders.push((index, key.to_string()));
            map.insert(key.to_string(), index);
        }

        if current.is_dir() {
            for entry in fs::read_dir(current)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    self.index_folders(base, &entry.path(), map)?;
                }
            }
        }

        Ok(())
    }

    fn serialize(&self) -> String {
        let mut output = format!("!NAME={}\n!VERSION={}\n", self.name, self.version);

        output += "FOLDERS = [\n";
        for (i, p) in &self.folders {
            output += &format!("    {} = {}\n", i, p);
        }
        output += "]\n";

        output += "FILES = [\n";
        for (f, d, n) in &self.files {
            output += &format!("    {} > {} = {}\n", f, d, n);
        }
        output += "]\n";

        output += "CONTENT = [\n";
        for (f, c) in &self.contents {
        let escaped = c.replace("\r\n", "^^").replace('\n', "^^");
            output += &format!("    {} > --{}--\n", f, escaped);
        }
        output += "]\n";

        output
    }
}

fn add_lock_extension(ext: &str) -> io::Result<()> {
    let lock_path = Path::new(".bellchi/bellchi.lock");
    let mut exts = HashSet::new();

    if lock_path.exists() {
        let content = fs::read_to_string(lock_path)?;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("*.") {
                exts.insert(trimmed.to_string());
            }
        }
    }

    let new_ext = format!("*.{}", ext.to_lowercase());
    if !exts.contains(&new_ext) {
        exts.insert(new_ext);
    }

    let mut output = String::from("LOCK = [\n");
    for e in exts.iter() {
        output.push_str("    ");
        output.push_str(e);
        output.push('\n');
    }
    output.push_str("]\n");

    fs::create_dir_all(lock_path.parent().unwrap_or_else(|| Path::new(".")))?;

    fs::write(lock_path, output)?;

    Ok(())
}

fn show_error(description: &str, reason: &str, tip: &str) {
    eprintln!("Error: {}", description);
    eprintln!("Reason: {} \n", reason);
    eprintln!("Tip: {} \n", tip);
    std::process::exit(1);
}

pub fn run() {
    let stage_path = &*STAGE_PATH_LOCAL;

    let bellchi_path = PathBuf::from(".bellchi/");

    if !bellchi_path.exists() {
        show_error(
            &format!("no bellchi project found"),
            "bellchi not initialized",
            "use 'bellchi init' to start project"
        );
        return;
    }

    let conf_path = PathBuf::from(".bellchi/bellchi.conf");

    if !conf_path.exists() {
        show_error(
            "no configuration file found",
            "missing configuration file",
            "use 'bellchi init' to start project again"
        );
        return;
    }

    let mut project = ProjectStructure::new();

    match project.load_conf(&conf_path) {
        Ok(_) => println!("Recording '{}' on stage", project.name),
        Err(_e) => {
            show_error(
                "no configuration file found",
                "missing configuration file",
                "use 'bellchi init' to start project again"
            );
            return;
        }
    }

    match project.load_ignore_from_conf(&conf_path) {
        Ok(_) => println!("Loaded ignore rules"),
        Err(_e) => show_error(
            "no configuration file found",
            "missing configuration file",
            "use 'bellchi init' to start project again"
        ),
    }

    // if project.name.len() < 6 {
    //     show_error(
    //         "Structure cannot be saved!",
    //         "name must be at least 6 characters.",
    //     );
    //     return;
    // }

    if let Err(e) = project.scan_directory(Path::new(".")) {
        show_error(
            "failed to scan project directory",
            &format!("{:?}", e),
            "check the project directory"
        );
        return;
    }

    let file_name = format!("{}.bellchi", project.name);
    let file_path = stage_path.join(file_name);

    match fs::write(&file_path, project.serialize()) {
        Ok(_) => println!("\nPackage saved on stage"),
        Err(e) => {
            show_error(
                "failed to save structure!",
                &format!("{:?}", e),
                "try again"
            );
        }
    }
}
