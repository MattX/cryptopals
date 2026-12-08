#![cfg(test)]

use crate::hex_io::hex_string_to_bytes;
use crate::base64;

#[test]
fn challenge_1() {
    const EXAMPLE_STRING: &'static str = "49276d206b696c6c696e6720796f757220627261696e206c\
    696b65206120706f69736f6e6f7573206d757368726f6f6d";

    assert_eq!(
        base64::encode(&hex_string_to_bytes(EXAMPLE_STRING).unwrap()),
        "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t"
    )
}
