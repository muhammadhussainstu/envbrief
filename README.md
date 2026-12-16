# envbrief

One command that tells your AI agent what is on your computer.

When an AI coding agent starts working on a machine, it often runs many commands to find out what is installed. Each command costs time and tokens. `envbrief` answers all of those questions at once, in a few short lines, and leaves out anything that is missing.

Website: https://muhammadhussainstu.github.io/envbrief/

## Example

```
================
=== envbrief ===
================
OS: linux
Hardware: 4 cores, 12 GB RAM, 94 GB free disk
Tools: git 2.53.0, cargo 1.100.1, python3 3.14.4, gcc 15.2.0, make 4.4.1
Python env: none
Project: Rust
Build: cargo build
Test: cargo test
Busy ports: 53, 631
Git: 2 changed files
```

## What it reports

- Operating system (Linux, Windows or macOS)
- CPU cores, RAM and free disk space
- Common developer tools found on your PATH, with their versions
- Active Python virtual environment (venv or conda)
- Project type, with the usual build and test commands
- Ports that are already in use
- Git status of the current folder

envbrief does not print environment variables, so passwords and API keys are not shown.

## Download

Get the file for your system from the [latest release](https://github.com/muhammadhussainstu/envbrief/releases/latest):

| System | File |
|---|---|
| Linux (Intel/AMD) | `x86_64-unknown-linux-musl.tar.gz` |
| Linux (ARM, aarch64) | `aarch64-unknown-linux-musl.tar.gz` |
| Windows | `x86_64-pc-windows-msvc.zip` |

On Linux:

```
tar -xzf x86_64-unknown-linux-musl.tar.gz
./envbrief
```

On Windows, extract the zip and run `.\envbrief.exe` in a terminal. Windows may warn about an unknown app. Choose More info, then Run anyway.

## Usage

```
envbrief          short summary for an AI agent
envbrief --all    list every command found on your PATH
```

Run it inside your project folder, so it can detect the project type and git status.

## Build from source

You need [Rust](https://www.rust-lang.org/tools/install).

```
git clone https://github.com/muhammadhussainstu/envbrief.git
cd envbrief
cargo run
```

## Status

Early version. The idea is that agents spend fewer commands and tokens finding out about their environment. Measured savings are still being tested.
