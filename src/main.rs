mod chunk;
mod ihdr;
mod png;

use anyhow::Result;
use std::env;
use std::fs::File;
use std::io::Seek;
use std::path::Path;

use crate::png::Png;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let arg1 = &args[1];

    let path = Path::new(arg1);

    let mut file = File::open(path)?;
    file.seek(std::io::SeekFrom::Start(0))?;

    let png = Png::new(&mut file)?;

    println!("{} chunks loaded", png.chunks().len());

    for (i, chunk) in png.chunks().iter().enumerate() {
        println!("{}: {:?}", i, chunk.chunk_type());
    }

    let ihdr = png.ihdr();

    println!("Width      = {}", ihdr.width());
    println!("Height     = {}", ihdr.height());
    println!("Bit depth  = {}", ihdr.bit_depth());
    println!("Color type = {}", ihdr.color_type());
    println!("Compression method = {}", ihdr.compression_method());
    println!("Filter method      = {}", ihdr.filter_method());
    println!("Interface method   = {}", ihdr.interface_method());

    Ok(())
}
