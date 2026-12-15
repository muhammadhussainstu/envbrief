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

    let present: Vec<&str> = TOOLS
        .iter()
        .copied()
        .filter(|t| found.contains(*t))
        .collect();
    println!("Tools: {}", present.join(", "));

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
