use std::fs;
use std::path::{Path, PathBuf};
use std::process;

fn main() {
    let (year, day) = aoc::parse_args();
    init_day(year, day);
}

fn init_day(year: u16, day: u8) {
    let src_dir = get_src_dir();
    let year_dir = src_dir.join(format!("year{}", year));
    let day_dir = year_dir.join(format!("day{:02}", day));
    let template_dir = src_dir.join("template").join("dayXX");

    // Check if day already exists
    if day_dir.exists() {
        eprintln!("Error: year{}/day{:02} already exists!", year, day);
        process::exit(1);
    }

    // Check if template exists
    if !template_dir.exists() {
        eprintln!("Error: Template directory not found at {:?}", template_dir);
        process::exit(1);
    }

    // Create year directory if it doesn't exist
    if let Err(e) = fs::create_dir_all(&year_dir) {
        eprintln!("Error creating year directory: {}", e);
        process::exit(1);
    }

    // Copy template
    if let Err(e) = copy_dir_recursive(&template_dir, &day_dir) {
        eprintln!("Error copying template: {}", e);
        process::exit(1);
    }

    // Replace placeholders in the new day's mod.rs
    let day_mod_rs = day_dir.join("mod.rs");
    if let Err(e) = replace_placeholders(&day_mod_rs, year, day) {
        eprintln!("Error updating placeholders: {}", e);
        process::exit(1);
    }

    // Register the day (and the year, if new) in the `days!` / `years!` macros
    let year_mod_rs = year_dir.join("mod.rs");
    let registered = (|| {
        if !year_mod_rs.exists() {
            fs::write(&year_mod_rs, "days! {\n}\n")?;
            register(&src_dir.join("lib.rs"), "years", &format!("{year} => year{year}"))?;
        }
        register(&year_mod_rs, "days", &format!("{day} => day{day:02}"))
    })();
    if let Err(e) = registered {
        eprintln!("Error registering day: {}", e);
        process::exit(1);
    }

    println!("✓ Created year{}/day{:02}", year, day);
    println!("✓ Run 'cargo run --bin run {} {}' to work on this day", year, day);
}

fn get_src_dir() -> PathBuf {
    // Get the manifest directory (project root)
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).join("src")
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let dest_path = dst.join(entry.file_name());

        if path.is_dir() {
            copy_dir_recursive(&path, &dest_path)?;
        } else {
            fs::copy(&path, &dest_path)?;
        }
    }

    Ok(())
}

fn replace_placeholders(file_path: &Path, year: u16, day: u8) -> std::io::Result<()> {
    let content = fs::read_to_string(file_path)?;
    let updated_content = content
        .replace("YYYY", &year.to_string())
        .replace("DD", &day.to_string());
    fs::write(file_path, updated_content)
}

/// Appends `entry` as the last line of the `<macro_name>! { ... }` block in `file`.
fn register(file: &Path, macro_name: &str, entry: &str) -> std::io::Result<()> {
    let mut content = fs::read_to_string(file)?;
    let not_found = || std::io::Error::new(
        std::io::ErrorKind::NotFound,
        format!("no `{macro_name}! {{ ... }}` block in {}", file.display()),
    );
    let start = content.find(&format!("{macro_name}! {{")).ok_or_else(not_found)?;
    let end = start + content[start..].find("\n}").ok_or_else(not_found)? + 1;
    content.insert_str(end, &format!("    {entry},\n"));
    fs::write(file, content)
}
