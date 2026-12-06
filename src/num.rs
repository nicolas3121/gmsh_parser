#![feature(portable_simd)]
use std::simd::prelude::*;

fn parse_ascii_int(s: &[u8]) -> i32 {
    const ZEROS: Simd<u8, 4> = u8x4::splat(b'0');
    let digits = u8x4::from_slice(s) - ZEROS;
    let digits = digits.cast::<i32>();
    let left = digits.shift_elements_left::<1>(0);
    let mult = i32x4::splat(10);
    let digits = digits * mult + left;
    let left = digits.shift_elements_left::<2>(0);
    let digits = digits * mult * mult + left;

    println!("{digits:?}");
    todo!()
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn test1() {
        let s = b"1234";
        parse_ascii_int(s);
        panic!("end")
    }
}
