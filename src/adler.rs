pub struct Adler32 {
    a: u32,
    b: u32,
}

impl Adler32 {
    pub fn new() -> Self {
        Self { a: 1, b: 0 }
    }

    pub fn update(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.a = (self.a + u32::from(*byte)) % 65_521;
            self.b = (self.b + self.a) % 65_521;
        }
    }

    pub fn finish(&self) -> u32 {
        (self.b << 16) | self.a
    }
}

impl Default for Adler32 {
    fn default() -> Self {
        Self::new()
    }
}

pub fn checksum(bytes: &[u8]) -> u32 {
    let mut adler = Adler32::new();
    adler.update(bytes);
    adler.finish()
}

#[cfg(test)]
mod tests {
    use super::{checksum, Adler32};

    #[test]
    fn known_vector() {
        assert_eq!(checksum(b"123456789"), 0x091e_01de);
    }

    #[test]
    fn empty_input_is_one() {
        assert_eq!(checksum(b""), 1);
    }

    #[test]
    fn chunked_updates_match_one_shot() {
        let mut chunked = Adler32::new();
        chunked.update(b"nginx ");
        chunked.update(b"access");
        chunked.update(b".log");
        assert_eq!(chunked.finish(), checksum(b"nginx access.log"));
    }
}
