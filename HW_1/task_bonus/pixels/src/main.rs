fn main() {
    let image = [
        "..####..",
        ".#....#.",
        "#.#..#.#",
        "#..##..#",
        "#......#",
        "#.#..#.#",
        ".#....#.",
        "..####..",
    ];

    let bytes = convas::parse_bitmap_8x8(image);

    println!("Bytes:");
    for byte in bytes {
        println!("{byte:08b} 0x{byte:02X}");
    }

    println!();

    println!("Rendered:");
    for line in convas::render_bitmap_8x8(bytes) {
        println!("{line}");
    }

    println!();

    println!("Inverted:");
    for line in convas::render_bitmap_8x8(convas::invert_bitmap_8x8(bytes)) {
        println!("{line}");
    }
}

mod convas {

    pub fn parse_bitmap_8x8(lines: [&str; 8]) -> [u8; 8] {
        let mut conv = [0u8; 8];

        for i in 0..8 {
            let line_bytes = &lines[i].as_bytes();
            for j in 0..8 {
                let bit = if line_bytes[j] == ('.' as u8) { 0 } else { 1 };
                conv[i] |= bit << 7 - j;
            }
        }

        conv
    }

    pub fn render_bitmap_8x8(bytes: [u8; 8]) -> [String; 8] {
        let mut lines: [String; 8] = Default::default();
        for i in 0..8 {
            lines[i] = String::with_capacity(8);
            for j in 0..8 {
                if bytes[i] & (1 << 7 - j) != 0 {
                    lines[i].push('#');
                }
                else {
                    lines[i].push('.');
                }
            }
        }

        lines
    }

    pub fn invert_bitmap_8x8(lines: [u8; 8]) -> [u8; 8] {
        let mut result = [0u8; 8];
        for i in 0..8 {
            result[i] = lines[i] ^ u8::MAX;
        }

        result
    }
}