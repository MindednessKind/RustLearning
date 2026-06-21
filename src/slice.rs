fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[..i];
        }
    }

    &s[..]
}

pub fn main() {
    let mut strs = String::from("Hello World");
    let word = first_word(&strs).to_string();

    println!("Whole String: {strs}");
    println!("First Word: {}", word);
    
    strs.push_str(" Append");
    println!("After the slice used, You can change the string.\n String: {strs}");
}
