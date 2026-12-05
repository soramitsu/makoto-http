//! Emit Rust http status and header observations for the independent Makoto corpus.
use http::{HeaderName, HeaderValue, StatusCode};

fn status(code: Option<StatusCode>) -> u32 {
    let Some(code) = code else { return 0 };
    let group = if code.is_informational() {
        1
    } else if code.is_success() {
        2
    } else if code.is_redirection() {
        3
    } else if code.is_client_error() {
        4
    } else if code.is_server_error() {
        5
    } else {
        6
    };
    let [a, b, c] = <[u8; 3]>::try_from(code.as_str().as_bytes()).unwrap();
    group * 1_000_000 + u32::from(a) * 10_000 + u32::from(b) * 100 + u32::from(c)
}

fn main() {
    for n in 0..=u16::MAX {
        println!("{}", status(StatusCode::from_u16(n).ok()));
    }
    for slot in 0..3 {
        for b in 0..=u8::MAX {
            let mut bytes = *b"407";
            bytes[slot] = b;
            println!("{}", status(StatusCode::from_bytes(&bytes).ok()));
        }
    }
    for b in 0..=u8::MAX {
        let name = HeaderName::from_bytes(&[b]).ok();
        let canonical = name.as_ref().map_or(0, |n| n.as_str().as_bytes()[0]);
        let value = [0x61, b, 0x7a];
        let kind =
            HeaderValue::from_bytes(&value).map_or(0, |v| if v.to_str().is_ok() { 1 } else { 2 });
        println!("{}", u32::from(canonical) * 10 + kind);
    }
    for n in [0, 1, 63, 64, 65, 65534, 65535, 65536] {
        let name = HeaderName::from_bytes(&vec![b'X'; n]).ok();
        println!(
            "{}",
            name.map_or(0, |v| v.as_str().bytes().map(u32::from).sum::<u32>())
        );
    }
}
