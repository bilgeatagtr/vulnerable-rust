use sha1::{Sha1, Digest};

fn hash_password(password: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(password.as_bytes());
    let result = hasher.finalize();
    hex::encode(result)
}

fn main() {
    let stored = hash_password("hunter2");
    println!("Stored password hash: {}", stored);
}