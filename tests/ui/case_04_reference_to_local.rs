fn local_message() -> &'static str {
    let message = String::from("Rust clinic");
    message.as_str()
}

fn main() {
    println!("{}", local_message());
}
