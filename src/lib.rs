pub fn ft_isalpha(c: u8) -> bool {
	matches!(c, b'A'..=b'Z' | b'a'..=b'z')
}

pub fn ft_isdigit(c: u8) -> bool {
	matches!(c, b'0'..=b'9')
}

pub fn ft_isalnum(c: u8) -> bool {
	ft_isalpha(c) || ft_isdigit(c)
}

pub fn ft_isascii(c: u8) -> bool {
	matches!(c, 0..128)
}

pub fn ft_isprint(c: u8) -> bool {
	matches!(c, 32..=126)
}

pub fn ft_toupper(c: u8) -> u8 {
	if matches!(c, b'a'..=b'z') {
		c - b'a' + b'A'
	} else {
		c
	}
}

pub fn ft_tolower(c: u8) -> u8 {
	if matches!(c, b'A'..=b'Z') {
		c - b'A' + b'a'
	} else {
		c
	}
}

pub fn ft_strlen(s: &[u8]) -> usize {
	let mut i: usize = 0;
	while (i < s.len()) && (s[i] != b'\0') {
		i += 1;
	}
	i
}

pub fn ft_memset(s: &mut [u8], c: u8) {
	let mut i: usize = 0;
	while i < s.len() {
		s[i] = c;
		i += 1;
	}
}

pub fn ft_bzero(s: &mut [u8]) {
	ft_memset(s, 0);
}

pub fn ft_memcpy(dst: &mut [u8], src: &[u8]) {
	let mut i: usize = 0;
	while i < src.len() {
		dst[i] = src[i];
		i += 1;
	}
}

pub fn ft_memmove(buf: &mut [u8], dst: usize, src: usize, n: usize) {
	let mut i: isize = 0;
	let mut incr: isize = 1;
	if dst > src {
		i = n as isize - 1;
		incr = -1;
	}
	while (i >= 0) && (i < (n as isize)) {
		buf[dst + (i as usize)] = buf[src + (i as usize)];
		i += incr;
	}
}

pub fn ft_strlcpy(dst: &mut [u8], src: &[u8]) -> usize {
	let srclen: usize = ft_strlen(src);
	if dst.is_empty() {
		return srclen;
	}

	let mut i: usize = 0;
	while (i < dst.len() - 1) && (i < srclen) {
		dst[i] = src[i];
		i += 1;
	}
	dst[i] = b'\0';
	srclen
}

pub fn ft_strlcat(dst: &mut [u8], src: &[u8]) -> usize {
	let len_dst = ft_strlen(dst);
	let len_src = ft_strlen(src);
	let len_total: usize = len_dst + len_src;
	if len_dst == dst.len() {
		return len_total;
	}

	let mut i: usize = len_dst;
	let mut k: usize = 0;
	while (k < len_src) && (i < dst.len() - 1) {
		dst[i] = src[k];
		i += 1;
		k += 1;
	}
	dst[i] = b'\0';
	len_total
}

pub fn ft_strchr(s: &[u8], c: u8) -> Option<usize> {
	let len_s: usize = ft_strlen(s);
	if c == 0 && len_s < s.len() {
		return Some(len_s);
	}

	let mut i: usize = 0;
	while i < len_s {
		if s[i] == c {
			return Some(i);
		}
		i += 1;
	}
	None
}

pub fn ft_strrchr(s: &[u8], c: u8) -> Option<usize> {
	let len_s: usize = ft_strlen(s);
	if c == 0 && len_s < s.len() {
		return Some(len_s);
	}

	let mut i: usize = len_s;
	while i > 0 {
		i -= 1;
		if s[i] == c {
			return Some(i);
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn test_isalpha() {
		for c in 0..=255u8 {
			assert_eq!(ft_isalpha(c), c.is_ascii_alphabetic());
		}
	}

	#[test]
	fn test_isdigit() {
		for c in 0..=255u8 {
			assert_eq!(ft_isdigit(c), c.is_ascii_digit());
		}
	}

	#[test]
	fn test_isalnum() {
		for c in 0..=255u8 {
			assert_eq!(ft_isalnum(c), c.is_ascii_alphanumeric());
		}
	}

	#[test]
	fn test_isascii() {
		for c in 0..=255u8 {
			assert_eq!(ft_isascii(c), c.is_ascii());
		}
	}

	#[test]
	fn test_isprint() {
		for c in 0..=255u8 {
			assert_eq!(ft_isprint(c), c.is_ascii_graphic() || c == b' ');
		}
	}

	#[test]
	fn test_toupper() {
		for c in 0..=255u8 {
			assert_eq!(ft_toupper(c), c.to_ascii_uppercase());
		}
	}

	#[test]
	fn test_tolower() {
		for c in 0..=255u8 {
			assert_eq!(ft_tolower(c), c.to_ascii_lowercase());
		}
	}

	#[test]
	fn test_strlen() {
		assert_eq!(ft_strlen(b"hello"), 5);
		assert_eq!(ft_strlen(b"hi\0xy"), 2);
		assert_eq!(ft_strlen(b""), 0);
		assert_eq!(ft_strlen(b"\0"), 0);
	}

	#[test]
	fn test_memset() {
		let mut buf = [0u8; 5];
		ft_memset(&mut buf, b'x');
		assert_eq!(buf, [b'x'; 5]);
		buf = [0; 5];
		ft_memset(&mut buf[1..3], b'x');
		assert_eq!(buf, [0, b'x', b'x', 0, 0]);
		buf = [0; 5];
		ft_memset(&mut buf[..0], b'x');
		assert_eq!(buf, [0; 5]);
	}

	#[test]
	fn test_bzero() {
		let mut buf = [1u8; 5];
		ft_bzero(&mut buf);
		assert_eq!(buf, [0; 5]);
	}

	#[test]
	fn test_memcpy() {
		let mut dst = [0u8; 5];
		ft_memcpy(&mut dst, b"abcde");
		assert_eq!(dst, *b"abcde");
		let mut dst = [0u8; 5];
		ft_memcpy(&mut dst[1..3], b"ab");
		assert_eq!(dst, [0, b'a', b'b', 0, 0]);
		let mut dst = [0u8; 5];
		ft_memcpy(&mut dst, b"");
		assert_eq!(dst, [0u8; 5]);
		// let mut dst = [0u8; 5];
		// ft_memcpy(&mut dst, b"asdasdasdas");
		// assert_eq!(dst, [0u8; 5]);
	}

	#[test]
	fn test_memmove() {
		let mut buf = [1u8, 2, 3, 4, 5];
		ft_memmove(&mut buf, 1, 0, 4);
		assert_eq!(buf, [1u8, 1, 2, 3, 4]);
	}

	#[test]
	fn test_strlcpy() {
		let mut dst = [b'x'; 10];
		assert_eq!(ft_strlcpy(&mut dst, b"hello"), 5);
		assert_eq!(dst, *b"hello\0xxxx");
		let mut dst = [b'x'; 3];
		assert_eq!(ft_strlcpy(&mut dst, b"hello"), 5);
		assert_eq!(dst, *b"he\0");
		let mut dst = [0u8; 0];
		assert_eq!(ft_strlcpy(&mut dst, b"hwhw"), 4);
		assert_eq!(dst, *b"");
	}

	#[test]
	fn test_strlcat() {
		let mut dst = *b"ab\0xxxxx";
		assert_eq!(ft_strlcat(&mut dst, b"cde"), 5);
		assert_eq!(dst, *b"abcde\0xx");
		let mut dst = *b"ab\0x";
		assert_eq!(ft_strlcat(&mut dst, b"cde"), 5);
		assert_eq!(dst, *b"abc\0");
		let mut dst = *b"abc\0";
		assert_eq!(ft_strlcat(&mut dst, b"de"), 5);
		assert_eq!(dst, *b"abc\0");
		let mut dst = *b"abcd";
		assert_eq!(ft_strlcat(&mut dst, b"ef"), 6);
		assert_eq!(dst, *b"abcd");
		let mut dst = [0u8; 0];
		assert_eq!(ft_strlcat(&mut dst, b"hi"), 2);
		let mut dst = *b"\0xxx";
		assert_eq!(ft_strlcat(&mut dst, b"hi\0yo"), 2);
		assert_eq!(dst, *b"hi\0x");
	}

	#[test]
	fn test_strchr() {
		let str = b"hello";
		assert_eq!(ft_strchr(str, b'o'), Some(4));
		assert_eq!(ft_strchr(str, b'l'), Some(2));
		assert_ne!(ft_strchr(str, b'l'), Some(3));
		assert_eq!(ft_strchr(str, b'\0'), None);
		assert_eq!(ft_strchr(str, b'z'), None);
		let str1 = b"hello\0stop";
		assert_eq!(ft_strchr(str1, b'\0'), Some(5));
		assert_eq!(ft_strchr(b"hi\0yo", b'y'), None);
	}
	#[test]
	fn test_strrchr() {
		let str = b"hello";
		assert_eq!(ft_strrchr(str, b'o'), Some(4));
		assert_eq!(ft_strrchr(str, b'l'), Some(3));
		assert_eq!(ft_strrchr(str, b'\0'), None);
		assert_eq!(ft_strrchr(str, b'z'), None);
		let str1 = b"hello\0stop";
		assert_eq!(ft_strrchr(str1, b'\0'), Some(5));
		assert_eq!(ft_strrchr(b"hi\0yo", b'y'), None);
	}
}
