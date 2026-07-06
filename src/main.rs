fn attack_of_the_clone(string: &str) -> String {
    let mut clone = string.to_string();
    clone.push_str(" clone");
    clone
}
fn main() {
    let string = String::from("Hello");
    let clone = attack_of_the_clone(&string);

    println!("Original: {}", string);
    println!("Clone: {}", clone);
}
