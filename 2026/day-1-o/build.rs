use std::{env, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo::rerun-if-changed=input.txt");
    let text = fs::read_to_string("input.txt")?;
    let mut compact = Vec::new();
    let mut other = Vec::new();
    for id in text
        .lines()
        .filter_map(|line| line.trim().parse::<i64>().ok())
    {
        if (0..1000).contains(&id) {
            compact.push(id as u16);
        } else {
            other.push(id);
        }
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    fs::write(
        out.join("ids.rs"),
        format!("Input::Decoded {{ compact: &{compact:?}, other: &{other:?} }}"),
    )
}
