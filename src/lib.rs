#![feature(portable_simd)]
mod errors;
// use std::simd::prelude::*;
mod lexer;
mod mesh;
mod num;
mod parser;

#[cfg(test)]
mod test {
    use super::*;
    // use std::simd::f32x4;
    // use std::simd::prelude::*;

    // #[test]
    // fn main() {
    //     // Construct SIMD vectors from arrays
    //     let x = f32x4::from_array([1.0, 2.0, 3.0, 4.0]);
    //     let y = f32x4::from_array([4.0, 3.0, 2.0, 1.0]);
    //
    //     // SIMD element-wise product
    //     let z = x * y;
    //
    //     // Convert back to an array to destructure
    //     let [a, b, c, d] = z.to_array();
    //
    //     println!("{:?}", (a, b, c, d)); // (4.0, 6.0, 6.0, 4.0)
    // }
    //
    // #[test]
    // fn test() {
    //     use memmap2::{Advice, MmapOptions};
    //     use std::fs::File;
    //
    //     let file = File::open("mesh.msh").unwrap();
    //     let mmap = unsafe { MmapOptions::new().map(&file).unwrap() };
    //
    //     // Hint sequential access (works on Unix and gracefully no-ops where unsupported)
    //     mmap.advise(Advice::Sequential).unwrap();
    // }
}
