pub fn decode_string(s: &[u8]) -> Result<Vec<u8>, String> {
    let mut ret = Vec::new();
    for block in s.chunks(4) {
        decode_block(block, &mut ret)?;
    }
    Ok(ret)
}

const ERROR_CODE: u32 = 64;

fn decode_block(b: &[u8], into: &mut Vec<u8>) -> Result<(), String> {
    if b.len() != 4 {
        return Err(format!("invalid source length"))
    }
    let mut result = 0u32;
    for chr in b {
        let conv = char_to_int(*chr);
        if conv == ERROR_CODE {
            return Err(format!("invalid character: {} ({})", chr, char::from(*chr)))
        }
        result <<= 6;
        result += conv;
    }
    let bytes = result.to_be_bytes();
    into.push(bytes[1]);
    if b[2] != b'=' {
        into.push(bytes[2]);
        if b[3] != b'=' {
            into.push(bytes[3]);
        }
    }
    Ok(())
}

fn char_to_int(c: u8) -> u32 {
    let converted = if (b'A'..=b'Z').contains(&c) {
        c - b'A'
    } else if (b'a'..=b'z').contains(&c) {
        c - b'a' + 26
    } else if (b'0'..=b'9').contains(&c) {
        c - b'0' + 52
    } else if c == b'+' {
        62
    } else if c == b'/' {
        63
    } else if c == b'=' {
        0
    } else {
        return ERROR_CODE
    };
    u32::from(converted)
}

struct Chunker<T, U> where T: Iterator<Item=U>, U: Copy {
    it: T,
    chunk: Vec<U>,
    n: usize,
}

impl<'u, T: Iterator<Item=U>, U: 'u + Copy> Iterator for Chunker<T, U> {
    type Item = &'u Vec<U>;

    fn next(&mut self) -> Option<Self::Item> {
        self.chunk.clear();
        for _i in 0..self.n {
            if let Some(x) = self.it.next() {
                self.chunk.push(x.copy());
            } else {
                break;
            }
        }
        if self.chunk.len() == 0 {
            None
        } else {
            Some(&self.chunk)
        }
    }
}

fn chunks<'t, T, U>(it: &'t mut T, n: usize) -> impl Iterator<Item=&'t Vec<U>> where T: Iterator<Item=U>, U: 't + Copy {
    Chunker {
        it,
        chunk: Vec::with_capacity(n),
        n,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_short() {
        assert_eq!(decode_string("TWFu".as_bytes()).unwrap(), "Man".as_bytes());
    }

    #[test]
    fn test_decode_long() {
        let source = "TWFuIGlzIGRpc3Rpbmd1aXNoZWQsIG5vdCBvbmx5IGJ5IGhpcyByZWFzb24sIGJ1dCBieSB0aGlz
                            IHNpbmd1bGFyIHBhc3Npb24gZnJvbSBvdGhlciBhbmltYWxzLCB3aGljaCBpcyBhIGx1c3Qgb2Yg
                            dGhlIG1pbmQsIHRoYXQgYnkgYSBwZXJzZXZlcmFuY2Ugb2YgZGVsaWdodCBpbiB0aGUgY29udGlu
                            dWVkIGFuZCBpbmRlZmF0aWdhYmxlIGdlbmVyYXRpb24gb2Yga25vd2xlZGdlLCBleGNlZWRzIHRo
                            ZSBzaG9ydCB2ZWhlbWVuY2Ugb2YgYW55IGNhcm5hbCBwbGVhc3VyZS4=";
        let dest = "Man is distinguished, not only by his reason, but by this singular passion from other animals, \
                          which is a lust of the mind, that by a perseverance of delight in the continued and indefatigable \
                          generation of knowledge, exceeds the short vehemence of any carnal pleasure.";
        let source_bytes = source.chars().filter(|x| !x.is_ascii_whitespace()).collect::<String>();

        assert_eq!(decode_string(source_bytes.as_bytes()).unwrap(), dest.as_bytes())
    }
}
