const MESSAGE: &str = "3Drraft — HEXAW to Rust programming language

hexawer generates Rust code from HEXAW programs.

The project extends the HEXAW concept beyond WASM generation,
with Rust as a native compilation target.

Repository:
  https://github.com/Pengeszikra/3Drraft

Tüskék és Gyökerek:
  https://tuskek-gyokerek.petervivo.chatgpt.site/";

fn main() {
    if std::env::args().any(|a| a == "-V" || a == "--version") {
        println!("hexawer {}", env!("CARGO_PKG_VERSION"));
        return;
    }

    println!("{MESSAGE}");
}
