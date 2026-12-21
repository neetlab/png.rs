use std::io::{self, Cursor, Read};

use thiserror::Error;

use crate::chunk::Chunk;

#[derive(Debug, Error)]
pub enum IHDRError {
    #[error("Not an IHDR")]
    NotIHDR,

    #[error("Failed to convert")]
    Io(#[from] io::Error),

    #[error("Invalid")]
    Invalid,
}

#[derive(Debug)]
pub enum ColorType {
    Grayscale = 0,
    Truecolor = 2,
    IndexedColor = 3,
    GrayscaleWithAlpha = 4,
    TruecolorWithAlpha = 6,
}

impl ColorType {
    pub fn size_bytes(&self) -> u8 {
        match self {
            ColorType::Grayscale => 1,
            ColorType::Truecolor => 3,
            ColorType::IndexedColor => 0, // TODO
            ColorType::GrayscaleWithAlpha => 2,
            ColorType::TruecolorWithAlpha => 4,
        }
    }
}

impl TryFrom<u8> for ColorType {
    type Error = IHDRError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(ColorType::Grayscale),
            2 => Ok(ColorType::Truecolor),
            3 => Ok(ColorType::IndexedColor),
            4 => Ok(ColorType::GrayscaleWithAlpha),
            6 => Ok(ColorType::TruecolorWithAlpha),
            _ => Err(IHDRError::Invalid),
        }
    }
}

pub struct IHDR {
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: ColorType,
    compression_method: u8,
    filter_method: u8,
    interface_method: u8,
}

impl IHDR {
    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn bit_depth(&self) -> u8 {
        self.bit_depth
    }

    pub fn color_type(&self) -> &ColorType {
        &self.color_type
    }

    pub fn compression_method(&self) -> u8 {
        self.compression_method
    }

    pub fn filter_method(&self) -> u8 {
        self.filter_method
    }

    pub fn interface_method(&self) -> u8 {
        self.interface_method
    }
}

impl TryFrom<&Chunk> for IHDR {
    type Error = IHDRError;

    fn try_from(value: &Chunk) -> Result<Self, Self::Error> {
        if !value.chunk_type().is_ihdr() {
            return Err(IHDRError::NotIHDR);
        }

        let mut chunk_data = Cursor::new(value.chunk_data());

        let mut width_buf = [0; 4];
        chunk_data.read_exact(&mut width_buf)?;
        let width = u32::from_be_bytes(width_buf);

        let mut height_buf = [0; 4];
        chunk_data.read_exact(&mut height_buf)?;
        let height = u32::from_be_bytes(height_buf);

        let mut bit_depth = [0; 1];
        chunk_data.read_exact(&mut bit_depth)?;
        let bit_depth = u8::from_be_bytes(bit_depth);

        let mut color_type = [0; 1];
        chunk_data.read_exact(&mut color_type)?;
        let color_type: ColorType = u8::from_be_bytes(color_type).try_into()?;

        let mut compression_method_buf = [0; 1];
        chunk_data.read_exact(&mut compression_method_buf)?;
        let compression_method = u8::from_be_bytes(compression_method_buf);

        let mut filter_method_buf = [0; 1];
        chunk_data.read_exact(&mut filter_method_buf)?;
        let filter_method = u8::from_be_bytes(filter_method_buf);

        let mut interface_method_buf = [0; 1];
        chunk_data.read_exact(&mut interface_method_buf)?;
        let interface_method = u8::from_be_bytes(interface_method_buf);

        let ihdr = IHDR {
            width,
            height,
            bit_depth,
            color_type,
            compression_method,
            filter_method,
            interface_method,
        };

        Ok(ihdr)
    }
}
