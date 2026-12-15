use std::process::Command;

fn main() {
	println!("================");
	println!("=== envbrief ===");
	println!("================");	
	
	println!("OS: {}", std::env::consts::OS);

	let tools = ["git", "cargo", "python3", "node"];

	for tool in tools {
	match Command::new(tool).arg("--version").output() {
	Ok(out) => print!("{}", String::from_utf8_lossy(&out.stdout)),
	Err(_) => println!("{}: Not Found", tool),
     }	
}

println!("Done");

}
