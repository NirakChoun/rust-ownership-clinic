fn main() {
    let mut value = String::from("Rust");
    let view = value.as_str();
    value.push_str(" clinic");
    println!("{}", view.len());
}
