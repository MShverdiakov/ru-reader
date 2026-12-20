fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: prep TEXT...");
        return;
    }
    for source in args {
        println!("{}", ru_reader_core::prepare::prepare(&source));
    }
}
