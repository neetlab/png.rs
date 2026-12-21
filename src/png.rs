use std::cmp;
use std::io::Read;
use std::io::{self, Cursor};

use flate2::read::ZlibDecoder;

use thiserror::Error;

use crate::{chunk::Chunk, ihdr::IHDR};

const HEADER: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

#[derive(Debug, Error)]
pub enum PngError {
    #[error("Not a PNG")]
    NotAPng,

    #[error("Failed to convert")]
    Io(#[from] io::Error),
}

pub struct Png {
    chunks: Vec<Chunk>,
}

/*
   function PaethPredictor (a, b, c)
   begin
        ; a = left, b = above, c = upper left
        p := a + b - c        ; initial estimate
        pa := abs(p - a)      ; distances to a, b, c
        pb := abs(p - b)
        pc := abs(p - c)
        ; return nearest of a,b,c,
        ; breaking ties in order a,b,c.
        if pa <= pb AND pa <= pc then return a
        else if pb <= pc then return b
        else return c
   end
*/
fn paeth_predictor(a: i32, b: i32, c: i32) -> i32 {
    let p = a + b - c;
    let pa = (p - a).abs();
    let pb = (p - b).abs();
    let pc = (p - c).abs();

    if pa <= pb && pa <= pc {
        return a;
    } else if pb <= pc {
        return b;
    } else {
        return c;
    }
}

impl Png {
    pub fn new(read: &mut impl Read) -> Result<Self, PngError> {
        let mut header = vec![0; 8];
        read.read_exact(&mut header)?;

        if header != HEADER {
            return Err(PngError::NotAPng);
        }

        let mut chunks: Vec<Chunk> = vec![];

        loop {
            let mut length_buf = [0; 4];
            read.read_exact(&mut length_buf)?;
            let length = u32::from_be_bytes(length_buf);

            let mut chunk_type_buf = [0; 4];
            read.read_exact(&mut chunk_type_buf)?;
            let chunk_type = String::from_utf8(chunk_type_buf.into()).unwrap();

            let mut data = vec![0; length as usize];
            read.read_exact(&mut data)?;

            let mut crc_buf = [0; 4];
            read.read_exact(&mut crc_buf)?;
            let crc = u32::from_be_bytes(crc_buf);

            let chunk = Chunk::new(length, chunk_type.into(), data, crc);
            chunks.push(chunk);

            if length == 0 {
                break;
            }
        }

        let png = Png { chunks };
        Ok(png)
    }

    pub fn chunks(&self) -> &Vec<Chunk> {
        &self.chunks
    }

    pub fn ihdr(&self) -> IHDR {
        let chunk = self.chunks().iter().nth(0).unwrap();
        let chunk = chunk.clone();
        chunk.try_into().unwrap()
    }

    pub fn idats(&self) -> Vec<&Chunk> {
        self.chunks()
            .iter()
            .filter(|chunk| chunk.chunk_type().is_idat())
            .collect()
    }

    // bpp is defined as the number of bytes per complete pixel, rounding up to one. For example, for color
    // type 2 with a bit depth of 16, bpp is equal to 6 (three samples, two bytes per sample); for
    // color type 0 with a bit depth of 2, bpp is equal to 1 (rounding up); for color type 4 with a bit
    // depth of 16, bpp is equal to 4 (two-byte grayscale sample, plus two-byte alpha sample).
    pub fn bpp(&self) -> u8 {
        let color_type_bytes = self.ihdr().color_type().size_bytes();
        let bit_depth_bytes = cmp::max(self.ihdr().bit_depth() / 8, 1);
        let bpp = color_type_bytes * bit_depth_bytes;
        bpp
    }

    pub fn data(&self) -> Vec<u8> {
        let mut input = vec![];
        let mut output = vec![];

        let width = self.ihdr().width();
        let height = self.ihdr().height();
        let bpp = self.bpp();

        for idat in self.idats() {
            input.extend(idat.chunk_data());
        }

        let mut cursor = Cursor::new(input);
        let mut decoder = ZlibDecoder::new(&mut cursor);

        // let mut filter_type_buf = [0; 1];
        // decoder.read_exact(&mut filter_type_buf).unwrap();
        // let filter_type = u8::from_be_bytes(filter_type_buf);
        // println!("filter type of first streamline: {}", filter_type);
        //
        // let mut line = vec![0; width as usize * self.bpp() as usize];
        // decoder.read_exact(&mut line).unwrap();
        //
        // if filter_type == 1 {
        //     for x in 0..line.len() {
        //         let offset = x as i32 - self.bpp() as i32;
        //         let rhs = if offset >= 0 {
        //             line[offset as usize]
        //         } else {
        //             0
        //         };
        //         line[x] = ((line[x] as i32 + rhs as i32) % 256) as u8
        //     }
        // }
        //
        // for _ in 0..height {
        //     output.extend(line.clone());
        // }

        loop {
            let mut filter_type_buf = [0; 1];

            let result = decoder.read_exact(&mut filter_type_buf);
            if result.is_err() {
                break;
            }

            let filter_type = u8::from_be_bytes(filter_type_buf);
            print!("{}", filter_type);

            let mut line = vec![0; width as usize * self.bpp() as usize];
            decoder.read_exact(&mut line).unwrap();

            let raw = |x: i32| -> u8 {
                if x >= 0 {
                    return line[x as usize];
                } else {
                    return 0;
                };
            };

            if filter_type == 1 {
                for x in 0..line.len() {
                    let offset = x as i32 - bpp as i32;
                    let value = ((line[x] as i32 + raw(offset) as i32) % 256) as u8;
                    line[x] = value;
                }
            } else if filter_type == 4 {
                for x in 0..line.len() {
                    let offset = x as i32 - self.bpp() as i32;

                    let lines_decoded = output.len() / width as usize * bpp as usize;
                    let last_line_index = lines_decoded - 1;

                    let prior = |x: i32| -> u8 {
                        return output
                            [last_line_index * bpp as usize * width as usize + x as usize];
                    };

                    line[x] = (line[x] as i32
                        + paeth_predictor(
                            raw(offset) as i32,
                            prior(x as i32) as i32,
                            prior(x as i32 - bpp as i32) as i32,
                        ) % 256) as u8
                }
            }

            output.extend(line);
        }

        output
    }
}
