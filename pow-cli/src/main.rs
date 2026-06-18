use sha2::{Digest, Sha256};
use std::env;
use std::time::Instant;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 4 {
        eprintln!("Usage: pow-cli <repo_name> <branch_name> <difficulty>");
        std::process::exit(1);
    }

    let repo = &args[1];
    let branch = &args[2];
    let difficulty: usize = args[3].parse().expect("Difficulty must be an integer");

    let prefix = format!("{}:{}", repo, branch);
    let target = "0".repeat(difficulty);

    println!("Mining PoW for '{}' with difficulty {}...", prefix, difficulty);
    let start_time = Instant::now();
    let mut nonce: u64 = 0;

    loop {
        let payload = format!("{}:{}", prefix, nonce);
        let mut hasher = Sha256::new();
        hasher.update(payload.as_bytes());
        let result = hasher.finalize();
        let hash_hex = format!("{:x}", result);

        if hash_hex.starts_with(&target) {
            let duration = start_time.elapsed();
            println!("\nSuccess! Valid Proof of Work found.");
            println!("Time taken: {:?}", duration);
            println!("Nonce: {}", nonce);
            println!("Hash: {}", hash_hex);
            println!("\nPaste this block at the bottom of your PR description:");
            println!("---\nPOW-NONCE: {}\n---", nonce);
            break;
        }
        nonce += 1;
    }
}
