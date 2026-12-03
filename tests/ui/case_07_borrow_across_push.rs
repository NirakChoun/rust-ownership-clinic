fn main() {
    let mut values = vec![String::from("Rust")];
    let first = &values[0];
    values.push(String::from("clinic"));
    println!("{first}");
}
