use bgpkit_parser::BgpkitParser;
use radix_trie::Trie;
use std::net::IpAddr;

fn main() {
    let parser = BgpkitParser::new("rib.20260401.0000").unwrap();
    let mut tree = Trie::new();

    for elem in parser {
        let prefix = elem.prefix.to_string();
        let bits = prefix_to_bits(&prefix);
        tree.insert(bits, prefix);
    }

    // 検索: IPアドレスに最長一致するネットワークを取得
    let query: IpAddr = "133.1.144.174".parse().unwrap();
    let query_bits = addr_to_bits(&query);

    match tree.get_ancestor_value(&query_bits) {
        Some(network) => println!("{} → {}", query, network),
        None => println!("{} に一致するネットワークなし", query),
    }
}

/// IPプレフィックスをビット列(Vec<u8>)に変換する
/// 例: 192.168.1.0/24 → 先頭24ビット分のVec
fn prefix_to_bits(prefix: &str) -> Vec<u8> {
    let parts: Vec<&str> = prefix.split('/').collect();
    let addr: IpAddr = parts[0].parse().unwrap();
    let prefix_len: usize = parts[1].parse().unwrap();

    let bytes = match addr {
        IpAddr::V4(v4) => v4.octets().to_vec(),
        IpAddr::V6(v6) => v6.octets().to_vec(),
    };

    let mut bits = Vec::with_capacity(prefix_len);
    for byte in &bytes {
        for i in (0..8).rev() {
            bits.push((byte >> i) & 1);
            if bits.len() == prefix_len {
                return bits;
            }
        }
    }
    bits
}

/// IPアドレスをフルビット列に変換する（検索用）
fn addr_to_bits(addr: &IpAddr) -> Vec<u8> {
    let bytes = match addr {
        IpAddr::V4(v4) => v4.octets().to_vec(),
        IpAddr::V6(v6) => v6.octets().to_vec(),
    };

    let mut bits = Vec::new();
    for byte in &bytes {
        for i in (0..8).rev() {
            bits.push((byte >> i) & 1);
        }
    }
    bits
}
