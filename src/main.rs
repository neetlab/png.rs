mod chunk;
mod ihdr;

use std::env;
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;

use crate::chunk::Chunk;

fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = env::args().collect();
    let arg1 = &args[1];

    let path = Path::new(arg1);
    let mut file = File::open(path)?;

    file.seek(std::io::SeekFrom::Start(0))?;

    let mut header = vec![0; 8];
    file.read_exact(&mut header)?;

    if header == chunk::HEADER {
        println!("it is a PNG!")
    } else {
        println!("nooo not a png…")
    }

    let mut chunks: Vec<Chunk> = vec![];

    loop {
        let mut length_buf = [0; 4];
        file.read_exact(&mut length_buf)?;
        let length = u32::from_be_bytes(length_buf);

        let mut chunk_type_buf = [0; 4];
        file.read_exact(&mut chunk_type_buf)?;
        let chunk_type = String::from_utf8(chunk_type_buf.into()).unwrap();

        let mut data = vec![0; length as usize];
        file.read_exact(&mut data)?;

        let mut crc_buf = [0; 4];
        file.read_exact(&mut crc_buf)?;
        let crc = u32::from_be_bytes(crc_buf);

        let chunk = Chunk::new(length, chunk_type.into(), data, crc);
        chunks.push(chunk);

        if length == 0 {
            break;
        }
    }

    println!("{} chunks loaded", chunks.len());

    Ok(())
}
