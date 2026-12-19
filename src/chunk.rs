use std::io::Read;

pub const HEADER: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

pub struct ChunkType(String);

// TODO: Ancillary, private, reserved, safe-to-copy のチェックを実装する
impl ChunkType {
    pub fn new(chunk_type: String) -> ChunkType {
        ChunkType(chunk_type)
    }

    pub fn is_ihdr(&self) -> bool {
        self.0 == "IHDR"
    }
}

impl From<String> for ChunkType {
    fn from(value: String) -> Self {
        ChunkType::new(value)
    }
}

pub struct Chunk {
    /// A 4-byte unsigned integer giving the number of bytes in the chunk's data field. The length counts
    /// only the data field, not itself, the chunk type code, or the CRC. Zero is a valid length.
    /// Although encoders and decoders should treat the length as unsigned, its value must not exceed
    /// (2^31)-1 bytes.
    length: u32,

    /// A 4-byte chunk type code. For convenience in description and in examining PNG files, type codes are
    /// restricted to consist of uppercase and lowercase ASCII letters (A-Z and a-z, or 65-90 and 97-122
    /// decimal). However, encoders and decoders must treat the codes as fixed binary values, not
    /// character strings. For example, it would not be correct to represent the type code IDAT by the
    /// EBCDIC equivalents of those letters. Additional naming conventions for chunk types are discussed
    /// in the next section.
    chunk_type: ChunkType,

    /// The data bytes appropriate to the chunk type, if any. This field can be of zero length.
    chunk_data: Vec<u8>,

    /// A 4-byte CRC (Cyclic Redundancy Check) calculated on the preceding bytes in the chunk, including the
    /// chunk type code and chunk data fields, but not including the length field. The CRC is always
    /// present, even for chunks containing no data. See CRC algorithm.
    crc: u32,
}

impl Chunk {
    pub fn new(length: u32, chunk_type: ChunkType, chunk_data: Vec<u8>, crc: u32) -> Chunk {
        Chunk {
            length,
            chunk_type,
            chunk_data,
            crc,
        }
    }

    pub fn length(&self) -> u32 {
        self.length
    }

    pub fn chunk_type(&self) -> &ChunkType {
        &self.chunk_type
    }

    pub fn chunk_data(&self) -> &Vec<u8> {
        &self.chunk_data
    }

    pub fn into_chunk_data(self) -> Vec<u8> {
        self.chunk_data
    }

    pub fn crc(&self) -> u32 {
        self.crc
    }
}

impl Read for Chunk {}
