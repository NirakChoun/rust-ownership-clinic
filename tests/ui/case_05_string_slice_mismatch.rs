fn byte_length(value: &str) -> usize {
    value.len()
}

fn main() {
    let value = String::from("Rust");
    println!("{}", byte_length(value));
}
