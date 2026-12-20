use std::io::Read;
use std::io::{self, Cursor};

use flate2::read::GzDecoder;
use flate2::write::ZlibDecoder;
use flate2::{Decompress, FlushDecompress};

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
        let chunk = self.chunks.iter().nth(0).unwrap();
        let chunk = chunk.clone();
        chunk.try_into().unwrap()
    }

    pub fn data(&self) -> Vec<u8> {
        let mut entries = vec![];

        for chunk in self.chunks() {
            entries.extend(chunk.chunk_data());
        }

        let mut data = vec![];
        let mut cursor = Cursor::new(entries);

        let mut z = ZlibDecoder::new(&mut cursor);
        z.read_to_end(&mut data).unwrap();

        data
    }
}
