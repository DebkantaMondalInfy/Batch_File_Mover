use chrono::{DateTime, Datelike, Local, Months};
use clap::Parser;
use log::{error, info, warn};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(author, version, about = "Enterprise Cross-Platform File Archiver")]
struct Args {
    /// Source directory to scan (defaults to current directory if not specified)
    #[arg(short, long, default_value = ".")]
    source: PathBuf,
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    println!("========================================================");
    println!("        Enterprise Cross-Platform File Archiver (Rust)");
    println!("========================================================");
    println!();

    let args = Args::parse();

    // 1. User Prompt for Months Old
    print!("Enter the number of months old the files should be to qualify for moving: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let months_str = input.trim();

    // Validate positive integer input
    let months: u32 = match months_str.parse() {
        Ok(n) if n > 0 => n,
        _ => {
            error!("Invalid input. Please enter a valid positive integer greater than 0.");
            std::process::exit(1);
        }
    };

    // 2. Set Directories based on CLI argument
    let source_dir = match args.source.canonicalize() {
        Ok(path) => path,
        Err(_) => {
            error!("Source directory does not exist: {:?}", args.source);
            std::process::exit(1);
        }
    };

    let target_root = source_dir.join("Moved_data");

    // 3. Date Calculation
    let now: DateTime<Local> = Local::now();
    let cutoff_date = match now.checked_sub_months(Months::new(months)) {
        Some(date) => date,
        None => {
            error!("Failed to calculate cutoff date with the specified month range.");
            std::process::exit(1);
        }
    };

    println!();
    info!("Scanning source directory: {:?}", source_dir);
    info!("Target archive directory: {:?}", target_root);
    info!("Threshold: Files older than {} month(s) (Cutoff: {})", months, cutoff_date.format("%Y-%m-%d"));
    println!();

    // 4. Prepare Target Root Directory
    if !target_root.exists() {
        if let Err(e) = fs::create_dir_all(&target_root) {
            error!("Failed to create root target directory 'Moved_data': {}", e);
            std::process::exit(1);
        }
        info!("Created root target directory: Moved_data");
    }

    info!("Processing files, please wait...");
    println!();

    let mut moved_count = 0;

    // 5. File Discovery & Movement (Non-recursive search on source directory)
    for entry in WalkDir::new(&source_dir).min_depth(1).max_depth(1) {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                warn!("Skipping inaccessible path: {}", e);
                continue;
            }
        };

        let path = entry.path();

        // Skip the Moved_data directory itself
        if path == target_root {
            continue;
        }

        if path.is_file() {
            let metadata = match fs::metadata(path) {
                Ok(m) => m,
                Err(e) => {
                    warn!("Could not read metadata for {:?}: {}", path, e);
                    continue;
                }
            };

            let modified_time: DateTime<Local> = match metadata.modified() {
                Ok(time) => time.into(),
                Err(_) => continue,
            };

            // Check if file is older than the cutoff threshold
            if modified_time < cutoff_date {
                let year_month = format!("{:04}{:02}", modified_time.year(), modified_time.month());
                let dest_sub_dir = target_root.join(&year_month);

                if !dest_sub_dir.exists() {
                    if let Err(e) = fs::create_dir_all(&dest_sub_dir) {
                        error!("Failed to create subfolder {}: {}", year_month, e);
                        continue;
                    }
                }

                let file_name = path.file_name().unwrap();
                let dest_path = dest_sub_dir.join(file_name);

                // Move file
                if let Err(e) = fs::rename(path, &dest_path) {
                    error!("Failed to move file {:?}: {}", path, e);
                } else {
                    info!("Moved: {:?} -> {}", path.file_name().unwrap(), year_month);
                    moved_count += 1;
                }
            }
        }
    }

    if moved_count == 0 {
        info!("No files found matching the specified age criteria.");
    } else {
        println!();
        info!("Compressing categorized directories into ZIP archives...");

        let subdirs = match fs::read_dir(&target_root) {
            Ok(entries) => entries,
            Err(e) => {
                error!("Failed to read target directory: {}", e);
                std::process::exit(1);
            },
        };

        for entry in subdirs {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };

            let path = entry.path();
            if path.is_dir() {
                if let Some(dir_name) = path.file_name().and_then(|n| n.to_str()) {
                    let zip_path = target_root.join(format!("{}.zip", dir_name));
                    
                    if let Err(e) = create_zip_from_dir(&path, &zip_path) {
                        error!("Failed to create ZIP for {}: {}", dir_name, e);
                    } else {
                        info!("Created ZIP archive: {}.zip", dir_name);
                    }
                }
            }
        }
    }

    println!();
    println!("========================================================");
    println!("        Cross-Platform Archiving Operation Completed");
    println!("========================================================");
}

/// Helper function to recursively zip a target directory
/// Helper function to recursively zip a target directory
fn create_zip_from_dir(src_dir: &Path, dest_file: &Path) -> zip::result::ZipResult<()> {
    let file = File::create(dest_file)?;
    let mut zip = zip::ZipWriter::new(file);
    // Use FileOptions for broad version compatibility with the zip crate
    let options = zip::write::FileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);

    let walkdir = WalkDir::new(src_dir);
    let iter = walkdir.into_iter().filter_map(|e| e.ok());

    let prefix_path = src_dir.parent().unwrap();

    for entry in iter {
        let path = entry.path();
        let name = path.strip_prefix(prefix_path).unwrap();

        if path.is_file() {
            #[allow(deprecated)]
            zip.start_file_from_path(name, options)?;
            let mut f = File::open(path)?;
            let mut buffer = Vec::new();
            io::Read::read_to_end(&mut f, &mut buffer)?;
            zip.write_all(&buffer)?;
        } else if !name.as_os_str().is_empty() {
            #[allow(deprecated)]
            zip.add_directory_from_path(name, options)?;
        }
    }

    zip.finish()?;
    Ok(())
}