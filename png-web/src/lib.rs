use std::io::Cursor;

use png::png::Png;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
pub fn decode_png(input: Vec<u8>) -> Vec<u8> {
    let mut cursor = Cursor::new(input);
    Png::new(&mut cursor).unwrap().data()
}

#[wasm_bindgen]
pub fn decode_width(input: Vec<u8>) -> u32 {
    let mut cursor = Cursor::new(input);
    Png::new(&mut cursor).unwrap().ihdr().width()
}

#[wasm_bindgen]
pub fn decode_height(input: Vec<u8>) -> u32 {
    let mut cursor = Cursor::new(input);
    Png::new(&mut cursor).unwrap().ihdr().height()
}
