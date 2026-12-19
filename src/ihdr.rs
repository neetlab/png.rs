use crate::chunk::Chunk;

// Width:              4 bytes
// Height:             4 bytes
// Bit depth:          1 byte
// Color type:         1 byte
// Compression method: 1 byte
// Filter method:      1 byte
// Interlace method:   1 byte
pub struct IHDR {
    width: u32,
    height: u32,
    bit_depth: u8,
    color_type: u8,
    compression_method: u8,
    filter_method: u8,
    interface_method: u8,
}

pub enum IHDRError {
    NotIHDR,
    FailedToConvert,
}

impl TryFrom<Chunk> for IHDR {
    type Error = IHDRError;

    fn try_from(value: Chunk) -> Result<Self, Self::Error> {
        if value.chunk_type().is_ihdr() {
            return Err(IHDRError::NotIHDR);
        }

        // Chunk に Read を実装する？とかしたらきもちよさそう
        // コピーしたくないし、チャンクを組み立てるコードと見た目を揃えたいし。
        let ihdr = IHDR {};

        Ok(ihdr)
    }
}
