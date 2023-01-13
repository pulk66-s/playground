fn str_to_word_array(s: String, sep: String) -> Vec<String> {
    let mut words = Vec::new();
    let mut buff = String::new();
    for c in s.chars() {
        if sep.contains(c) {
            words.push(buff);
            buff = String::new();
        } else {
            buff.push(c);
        }
    }
    if buff.len() > 0 {
        words.push(buff);
    }
    words.retain(|w| w.len() > 0);
    return words;
}

fn main() {
    let s = "Hello,  world!".to_string();
    let v = str_to_word_array(s, ", ".to_string());
    println!("{:?}", v);
}
