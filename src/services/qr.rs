/// Compact, spec-compliant pure-Rust ISO/IEC 18004 QR Code encoder (Versions 1..=6, Level L, Byte mode).
/// Zero external crates — supports up to 134 UTF-8 bytes (URLs, Wi-Fi snippets, clipboard text).
#[derive(Debug, Clone)]
pub struct QrMatrix {
    pub size: usize,
    pub modules: Vec<bool>,
}

impl QrMatrix {
    pub fn get(&self, x: usize, y: usize) -> bool {
        self.modules[y * self.size + x]
    }
}

// Version table (v1..=v6, Error Correction Level L, single block for v1-v5, 2 blocks for v6)
// (version, size, data_codewords, ec_codewords_per_block, num_blocks, align_center)
const VERSIONS: [(usize, usize, usize, usize, usize, usize); 6] = [
    (1, 21, 19, 7, 1, 0),
    (2, 25, 34, 10, 1, 18),
    (3, 29, 55, 15, 1, 22),
    (4, 33, 80, 20, 1, 26),
    (5, 37, 108, 26, 1, 30),
    (6, 41, 136, 18, 2, 34),
];

pub fn encode_qr(text: &str) -> Option<QrMatrix> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return None;
    }
    // Truncate gracefully to <= 134 UTF-8 bytes on a valid character boundary (Version 6-L byte capacity)
    let mut end = bytes.len().min(134);
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let bytes = &bytes[..end];

    let &(_ver, size, data_cw, ec_cw, num_blocks, align_pos) = VERSIONS
        .iter()
        .find(|&&(_, _, dcw, _, _, _)| bytes.len() + 2 <= dcw)?;

    // 1. Build Byte-mode bitstream: 0100 (4b) + len (8b) + data + terminator + pad bytes
    let mut bits = Vec::with_capacity(data_cw * 8);
    push_bits(&mut bits, 0b0100, 4);
    push_bits(&mut bits, bytes.len() as u32, 8);
    for &b in bytes {
        push_bits(&mut bits, b as u32, 8);
    }
    let cap_bits = data_cw * 8;
    let term = (cap_bits - bits.len()).min(4);
    push_bits(&mut bits, 0, term);
    while bits.len() % 8 != 0 {
        bits.push(false);
    }
    let mut data = Vec::with_capacity(data_cw);
    for chunk in bits.chunks_exact(8) {
        let mut b = 0u8;
        for &bit in chunk {
            b = (b << 1) | (bit as u8);
        }
        data.push(b);
    }
    let pads = [0xECu8, 0x11u8];
    let mut pi = 0;
    while data.len() < data_cw {
        data.push(pads[pi % 2]);
        pi += 1;
    }

    // 2. Reed-Solomon Error Correction & Block Interleaving
    let block_data_len = data_cw / num_blocks;
    let mut data_blocks = Vec::with_capacity(num_blocks);
    let mut ec_blocks = Vec::with_capacity(num_blocks);
    for b in 0..num_blocks {
        let slice = &data[b * block_data_len..(b + 1) * block_data_len];
        data_blocks.push(slice.to_vec());
        ec_blocks.push(rs_encode(slice, ec_cw));
    }

    let mut final_cw = Vec::with_capacity(data_cw + ec_cw * num_blocks);
    for i in 0..block_data_len {
        for blk in &data_blocks {
            final_cw.push(blk[i]);
        }
    }
    for i in 0..ec_cw {
        for blk in &ec_blocks {
            final_cw.push(blk[i]);
        }
    }

    // 3. Place function patterns (finders, separators, timing, dark module, alignment, format reserve)
    let mut modules = vec![false; size * size];
    let mut reserved = vec![false; size * size];

    place_finder(&mut modules, &mut reserved, size, 0, 0);
    place_finder(&mut modules, &mut reserved, size, size - 7, 0);
    place_finder(&mut modules, &mut reserved, size, 0, size - 7);

    // Timing patterns
    for i in 8..(size - 8) {
        let dark = i % 2 == 0;
        set_fn(&mut modules, &mut reserved, size, i, 6, dark);
        set_fn(&mut modules, &mut reserved, size, 6, i, dark);
    }

    // Alignment pattern for v2..=v6
    if align_pos > 0 {
        place_alignment(&mut modules, &mut reserved, size, align_pos, align_pos);
    }

    // Reserve format information strips + dark module
    for i in 0..9 {
        if i != 6 {
            reserved[8 * size + i] = true;
            reserved[i * size + 8] = true;
        }
    }
    for i in 0..8 {
        reserved[8 * size + (size - 1 - i)] = true;
        reserved[(size - 1 - i) * size + 8] = true;
    }
    set_fn(&mut modules, &mut reserved, size, 8, size - 8, true);

    // 4. Zigzag data placement + Mask Pattern 0 ((x + y) % 2 == 0)
    let mut bit_idx = 0usize;
    let total_bits = final_cw.len() * 8;
    let mut col = (size - 1) as isize;
    let mut upward = true;
    while col > 0 {
        if col == 6 {
            col -= 1;
        }
        for step in 0..size {
            let y = if upward { size - 1 - step } else { step };
            for dx in 0..2 {
                let x = (col - dx) as usize;
                if !reserved[y * size + x] {
                    let bit = if bit_idx < total_bits {
                        ((final_cw[bit_idx / 8] >> (7 - (bit_idx % 8))) & 1) != 0
                    } else {
                        false
                    };
                    bit_idx += 1;
                    let mask = (x + y) % 2 == 0;
                    modules[y * size + x] = bit ^ mask;
                }
            }
        }
        col -= 2;
        upward = !upward;
    }

    // 5. Write Format Information for Level L (01) + Mask 0 (000) -> 15-bit BCH + XOR 0x5412 = 0x77C4
    let fmt: u16 = 0x77C4;
    let fmt_bit = |k: usize| ((fmt >> k) & 1) != 0;
    // Top-left horizontal & vertical
    for i in 0..6 {
        modules[8 * size + i] = fmt_bit(14 - i);
        modules[i * size + 8] = fmt_bit(i);
    }
    modules[8 * size + 7] = fmt_bit(8);
    modules[8 * size + 8] = fmt_bit(7);
    modules[7 * size + 8] = fmt_bit(6);
    // Top-right & bottom-left
    for i in 0..8 {
        modules[8 * size + (size - 1 - i)] = fmt_bit(i);
    }
    for i in 0..7 {
        modules[(size - 1 - i) * size + 8] = fmt_bit(14 - i);
    }

    Some(QrMatrix { size, modules })
}

fn push_bits(out: &mut Vec<bool>, val: u32, len: usize) {
    for i in (0..len).rev() {
        out.push(((val >> i) & 1) != 0);
    }
}

fn set_fn(modules: &mut [bool], reserved: &mut [bool], size: usize, x: usize, y: usize, val: bool) {
    modules[y * size + x] = val;
    reserved[y * size + x] = true;
}

fn place_finder(modules: &mut [bool], reserved: &mut [bool], size: usize, ox: usize, oy: usize) {
    for dy in -1isize..=7 {
        for dx in -1isize..=7 {
            let x = ox as isize + dx;
            let y = oy as isize + dy;
            if x < 0 || y < 0 || x >= size as isize || y >= size as isize {
                continue;
            }
            let dark = dx >= 0
                && dx <= 6
                && dy >= 0
                && dy <= 6
                && (dx == 0 || dx == 6 || dy == 0 || dy == 6 || ((2..=4).contains(&dx) && (2..=4).contains(&dy)));
            set_fn(modules, reserved, size, x as usize, y as usize, dark);
        }
    }
}

fn place_alignment(modules: &mut [bool], reserved: &mut [bool], size: usize, cx: usize, cy: usize) {
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            let x = (cx as isize + dx) as usize;
            let y = (cy as isize + dy) as usize;
            let dark = dx.abs() == 2 || dy.abs() == 2 || (dx == 0 && dy == 0);
            set_fn(modules, reserved, size, x, y, dark);
        }
    }
}

// GF(256) arithmetic with primitive polynomial 0x11D (ISO/IEC 18004)
fn gf_mul(mut a: u8, mut b: u8) -> u8 {
    let mut p = 0u8;
    for _ in 0..8 {
        if (b & 1) != 0 {
            p ^= a;
        }
        let hi = (a & 0x80) != 0;
        a <<= 1;
        if hi {
            a ^= 0x1D;
        }
        b >>= 1;
    }
    p
}

fn rs_generator(degree: usize) -> Vec<u8> {
    let mut poly = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0u8; poly.len() + 1];
        for i in 0..poly.len() {
            next[i] ^= poly[i];
            next[i + 1] ^= gf_mul(poly[i], root);
        }
        poly = next;
        root = gf_mul(root, 2);
    }
    poly
}

fn rs_encode(data: &[u8], ec_len: usize) -> Vec<u8> {
    let gen = rs_generator(ec_len);
    let mut rem = vec![0u8; ec_len];
    for &b in data {
        let factor = b ^ rem[0];
        rem.rotate_left(1);
        rem[ec_len - 1] = 0;
        for i in 0..ec_len {
            rem[i] ^= gf_mul(gen[i + 1], factor);
        }
    }
    rem
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_url_into_valid_qr_matrix() {
        let qr = encode_qr("https://xure.app").expect("qr");
        assert_eq!(qr.size, 21); // Version 1 (16 bytes <= 17)
        // Top-left finder corners must be dark, separator must be light
        assert!(qr.get(0, 0));
        assert!(qr.get(3, 3));
        assert!(!qr.get(7, 7));
        // Dark module at (8, size - 8)
        assert!(qr.get(8, 13));
    }

    #[test]
    fn handles_longer_text_up_to_v6() {
        let long = "https://example.com/some/really/long/path?param=1234567890&foo=bar&baz=qux";
        let qr = encode_qr(long).expect("qr v4");
        assert!(qr.size >= 33);
    }
}
