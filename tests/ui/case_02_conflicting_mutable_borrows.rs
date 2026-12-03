fn main() {
    let mut value = String::from("Rust");
    let first = &mut value;
    let second = &mut value;
    first.push_str(" ownership");
    second.push_str(" clinic");
}
