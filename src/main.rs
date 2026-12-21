mod chunk;
mod ihdr;
mod png;

use anyhow::Result;
use std::fs::File;
use std::io::Seek;
use std::path::Path;
use std::{env, fs};

use crate::png::Png;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let arg1 = &args[1];

    let path = Path::new(arg1);

    let mut file = File::open(path)?;
    file.seek(std::io::SeekFrom::Start(0))?;

    let png = Png::new(&mut file)?;
    let ihdr = png.ihdr();

    println!("Width              = {}", ihdr.width());
    println!("Height             = {}", ihdr.height());
    println!("Bit depth          = {}", ihdr.bit_depth());
    println!("Color type         = {:?}", ihdr.color_type());
    println!("Compression method = {}", ihdr.compression_method());
    println!("Filter method      = {}", ihdr.filter_method());
    println!("Interface method   = {}", ihdr.interface_method());

    let mut ppm: Vec<u8> = vec![];

    ppm.extend("P6\n".as_bytes());
    ppm.extend(format!("{} {}\n", ihdr.width(), ihdr.height()).as_bytes());
    ppm.extend("255\n".as_bytes());

    // alpha を捨てる処理
    let data: Vec<u8> = png
        .data()
        .into_iter()
        .enumerate()
        .filter(|(i, _)| i % 4 != 3)
        .map(|(_, v)| v)
        .collect();

    ppm.extend(data);

    fs::write("./test.ppm", ppm)?;

    Ok(())
}
