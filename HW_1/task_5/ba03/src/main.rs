fn main() {
    let mut args = std::env::args().skip(1).collect::<Vec<_>>();

    args.sort_by(|a, b| a.cmp(b));

    for arg in args {
        println!("{arg}");
    }
}
