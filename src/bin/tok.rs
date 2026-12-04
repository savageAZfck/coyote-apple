use tokenizers::Tokenizer;
fn main() {
    let t = Tokenizer::from_file("/Users/adamclark/cy4b/qwen4b/tokenizer.json").unwrap();
    let a: Vec<String> = std::env::args().collect();
    if a.get(1).map(|s| s.as_str()) == Some("--dec") {
        let ids: Vec<u32> = a[2..].iter().filter_map(|s| s.parse().ok()).collect();
        println!("{}", t.decode(&ids, true).unwrap());
    } else {
        let enc = t.encode(a[1].clone(), false).unwrap();
        println!("{}", enc.get_ids().iter().map(|i| i.to_string()).collect::<Vec<_>>().join(","));
    }
}
