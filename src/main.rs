use json_five::rt::parser::from_str;

fn main() {
    let out = from_str("{ /* block */ \"a\": 1 }").unwrap().to_string();
    println!("{out}"); // { /* block * "a": 1 }
    assert!(from_str(&out).is_ok()); // fails
}
