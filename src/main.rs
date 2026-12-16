use std::{collections::BTreeSet, env, fs, path::Path, process::Command};

const TOOLS: [&str; 24] = [
    "git", "cargo", "rustc", "python", "python3", "pip", "node", "npm",
    "yarn", "pnpm", "docker", "go", "java", "mvn", "gradle", "gcc",
    "make", "cmake", "curl", "wget", "jq", "rg", "ssh", "tar",
];

fn main() {
    println!("================");
    println!("=== envbrief ===");
    println!("================");
    println!("OS: {}", env::consts::OS);

    let found = commands_in_path();

    if env::args().any(|a| a == "--all") {
        println!("Commands found: {}", found.len());
        for name in &found {
            println!("{}", name);
        }
        return;
    }

    if let Some(h) = hardware() {
        println!("Hardware: {}", h);
    }

    let tools: Vec<String> = TOOLS
        .iter()
        .copied()
        .filter(|t| found.contains(*t))
        .map(|t| match tool_version(t) {
            Some(v) => format!("{} {}", t, v),
            None => t.to_string(),
        })
        .collect();
    println!("Tools: {}", tools.join(", "));

    println!("Python env: {}", python_env());

    let projects = [
        ("Cargo.toml", "Rust", "cargo build", "cargo test"),
        ("package.json", "Node.js", "npm install", "npm test"),
        ("pyproject.toml", "Python", "pip install .", "pytest"),
        ("requirements.txt", "Python", "pip install -r requirements.txt", "pytest"),
        ("go.mod", "Go", "go build", "go test ./..."),
        ("pom.xml", "Java (Maven)", "mvn package", "mvn test"),
        ("Makefile", "Make", "make", "make test"),
    ];
    match projects.iter().find(|p| Path::new(p.0).exists()) {
        Some(p) => {
            println!("Project: {}", p.1);
            println!("Build: {}", p.2);
            println!("Test: {}", p.3);
        }
        None => println!("Project: none detected"),
    }

    let ports = busy_ports();
    if ports.is_empty() {
        println!("Busy ports: none");
    } else {
        let list: Vec<String> = ports.iter().map(|p| p.to_string()).collect();
        println!("Busy ports: {}", list.join(", "));
    }

    match git_status() {
        Some(s) => println!("Git: {}", s),
        None => println!("Git: not a repository"),
    }

    println!("Tip: run with --all to list every command.");
}

fn commands_in_path() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    if let Some(path) = env::var_os("PATH") {
        for dir in env::split_paths(&path) {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    if entry.path().is_file() {
                        let file = entry.file_name().to_string_lossy().to_lowercase();
                        let name = file
                            .trim_end_matches(".exe")
                            .trim_end_matches(".cmd")
                            .trim_end_matches(".bat");
                        found.insert(name.to_string());
                    }
                }
            }
        }
    }
    found
}

// Runs "tool --version" and returns the first version-like number, e.g. "2.53.0".
fn tool_version(tool: &str) -> Option<String> {
    if tool == "ssh" {
        return None;
    }
    let flag = if tool == "go" { "version" } else { "--version" };
    let output = if cfg!(windows) {
        Command::new("cmd").args(["/C", tool, flag]).output()
    } else {
        Command::new(tool).arg(flag).output()
    };
    let out = output.ok()?;
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    if text.trim().is_empty() {
        text = String::from_utf8_lossy(&out.stderr).to_string();
    }
    let first = text.lines().next()?;
    first.split_whitespace().find_map(|tok| {
        let t = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let t = t.strip_prefix('v').unwrap_or(t);
        if t.contains('.') && t.chars().all(|c| c.is_ascii_digit() || c == '.') {
            Some(t.to_string())
        } else {
            None
        }
    })
}

fn gb(bytes: u64) -> u64 {
    (bytes as f64 / 1_073_741_824.0).round() as u64
}

fn hardware() -> Option<String> {
    let mut parts = Vec::new();
    if let Ok(n) = std::thread::available_parallelism() {
        parts.push(format!("{} cores", n));
    }
    let (ram, disk) = ram_and_disk();
    if let Some(r) = ram {
        parts.push(format!("{} GB RAM", gb(r)));
    }
    if let Some(d) = disk {
        parts.push(format!("{} GB free disk", gb(d)));
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
}

// Returns (total RAM in bytes, free disk space in bytes for the current folder).
fn ram_and_disk() -> (Option<u64>, Option<u64>) {
    if cfg!(windows) {
        let script = "$m=(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory; $f=(Get-Location).Drive.Free; \"$m $f\"";
        if let Ok(o) = Command::new("powershell").args(["-NoProfile", "-Command", script]).output() {
            let text = String::from_utf8_lossy(&o.stdout).to_string();
            let nums: Vec<u64> = text.split_whitespace().filter_map(|x| x.parse().ok()).collect();
            return (nums.first().copied(), nums.get(1).copied());
        }
        return (None, None);
    }

    let ram = if cfg!(target_os = "macos") {
        Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse::<u64>().ok())
    } else {
        fs::read_to_string("/proc/meminfo").ok().and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("MemTotal:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|n| n.parse::<u64>().ok())
                .map(|kb| kb * 1024)
        })
    };

    let disk = Command::new("df").args(["-Pk", "."]).output().ok().and_then(|o| {
        String::from_utf8_lossy(&o.stdout)
            .lines()
            .nth(1)
            .and_then(|l| l.split_whitespace().nth(3))
            .and_then(|n| n.parse::<u64>().ok())
            .map(|kb| kb * 1024)
    });

    (ram, disk)
}

fn python_env() -> String {
    if let Ok(v) = env::var("VIRTUAL_ENV") {
        let name = Path::new(&v)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        return format!("venv active ({})", name);
    }
    if let Ok(c) = env::var("CONDA_DEFAULT_ENV") {
        return format!("conda active ({})", c);
    }
    for d in [".venv", "venv"] {
        if Path::new(d).join("pyvenv.cfg").exists() {
            return format!("{} found, not active", d);
        }
    }
    "none".to_string()
}

fn busy_ports() -> Vec<u16> {
    let mut ports = BTreeSet::new();
    let output = if cfg!(windows) {
        Command::new("netstat").arg("-an").output()
    } else {
        Command::new("ss").arg("-tln").output()
    };
    if let Ok(out) = output {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let cols: Vec<&str> = line.split_whitespace().collect();
            let addr = if cfg!(windows) {
                if line.contains("LISTENING") { cols.get(1) } else { None }
            } else if line.starts_with("LISTEN") {
                cols.get(3)
            } else {
                None
            };
            if let Some(addr) = addr {
                if let Some(p) = addr.rsplit(':').next() {
                    if let Ok(n) = p.parse::<u16>() {
                        ports.insert(n);
                    }
                }
            }
        }
    }
    ports.into_iter().collect()
}

fn git_status() -> Option<String> {
    let out = Command::new("git").args(["status", "--porcelain"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let n = String::from_utf8_lossy(&out.stdout).lines().count();
    Some(if n == 0 {
        "clean".to_string()
    } else {
        format!("{} changed files", n)
    })
}
