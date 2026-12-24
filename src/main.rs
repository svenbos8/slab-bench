fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}

#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }

#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
// rev 4 (2026-12-24): polish config (check=114ms, ref=5e0f)
