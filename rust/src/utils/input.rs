use std::{
    fs,
    io::{self, Write},
    path::PathBuf,
    process,
};

/// Returns the puzzle input, from `~/.cache/aoc/inputs/<year>/<day>` or downloaded and cached.
pub fn get(year: u16, day: u8) -> String {
    let path = cache_dir().join(format!("inputs/{year}/{day}"));
    if let Ok(input) = fs::read_to_string(&path) {
        return input;
    }

    println!("could not find cached file, downloading...");
    let url = format!("https://adventofcode.com/{year}/day/{day}/input");
    let input = loop {
        match ureq::get(&url).header("Cookie", session()).call() {
            Ok(mut res) => match res.body_mut().read_to_string() {
                Ok(text) => break text,
                Err(e) => die(&format!("could not read response: {e}")),
            },
            // 400: missing/expired session, 500: malformed session
            Err(ureq::Error::StatusCode(400 | 500)) => {
                eprintln!("Session cookie is invalid or expired.");
                ask_session();
            }
            Err(ureq::Error::StatusCode(404)) => die(&format!("{year}/{day:02} is not unlocked yet")),
            Err(e) => die(&format!("could not download {url}: {e}")),
        }
    };

    println!("caching input to {}", path.display());
    let cached = fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(&path, &input));
    if let Err(e) = cached {
        eprintln!("Warning: could not cache input: {e}");
    }
    input
}

fn die(msg: &str) -> ! {
    eprintln!("Error: {msg}");
    process::exit(1)
}

fn cache_dir() -> PathBuf {
    std::env::home_dir()
        .expect("could not get home dir")
        .join(".cache/aoc")
}

fn session_path() -> PathBuf {
    cache_dir().join("sessionid")
}

fn session() -> String {
    match fs::read_to_string(session_path()) {
        Ok(id) => id.trim().to_owned(),
        Err(_) => ask_session(),
    }
}

fn ask_session() -> String {
    let path = session_path();
    eprintln!("\n=== Advent of Code Session Cookie Required ===");
    eprintln!("  1. Go to https://adventofcode.com and log in");
    eprintln!("  2. Open browser DevTools (F12) > Application/Storage > Cookies");
    eprintln!("  3. Copy the 'session' cookie as: session=abc123...");
    eprintln!("===============================================\n");

    loop {
        print!("Paste your session cookie here: ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 {
            die("no session cookie given");
        }
        let line = line.trim();
        if line.starts_with("session=") {
            fs::create_dir_all(cache_dir()).unwrap();
            fs::write(&path, line).expect("unable to write session cookie to file");
            eprintln!("✓ Session cookie saved to {}\n", path.display());
            return line.to_owned();
        }
        eprintln!("invalid session cookie '{line}', must start with 'session='");
    }
}
