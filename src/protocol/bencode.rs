// use std::f32::consts::E;

use anyhow::{Error, anyhow};
use bytes::{Buf, Bytes};

#[allow(unused)]
#[derive(Debug, Clone, PartialEq, Eq)]
/// Bencode Enum
pub enum BencodeValue {
    List(Vec<BencodeValue>),
    /// Dictionary
    Dictionary(Vec<(Bytes, BencodeValue)>),
    Bytes(Bytes),
    Integer(i64),key
}

impl BencodeValue {
    pub fn decode(bytes: &[u8]) -> Result<BencodeValue, Error> {
        let mut reader: Bytes = Bytes::from(bytes.to_vec());
        // calls decode_from_reader to decode each data type present
        let value: BencodeValue = Self::decode_from_reader(&mut reader)?;

        if reader.has_remaining() {
            return Err(anyhow::anyhow!(
                "Leftover data after decoding Bencode value. Remaining: {} bytes",
                reader.remaining()
            ));
        }
        Ok(value)
    }

    pub fn get(self : key) -> {

    }
    // 
    pub fn decode_from_reader(reader: &mut Bytes) -> Result<BencodeValue, anyhow::Error> {
        if !reader.has_remaining() {
            return Err(anyhow!("No Data Remaining To Decode"));
        }

        match reader.chunk()[0] {
            b'l' => Self::decode_list(reader),
            b'i' => Self::decode_integer(reader),
            b'd' => Self::decode_dictionary(reader),
            b'0'..=b'9' => Self::decode_bytes(reader),
            other => Err(anyhow!("Value cannot be decoded {}", other)),
        }
    }

    // Decoding Functionality for Lists
    pub fn decode_list(reader: &mut Bytes) -> Result<BencodeValue, anyhow::Error> {
        reader.advance(1);
        let mut list = Vec::new();

        while reader.has_remaining() && reader.chunk()[0] != b'e' {
            list.push(Self::decode_from_reader(reader)?);
        }

        if !reader.has_remaining() || reader.chunk()[0] != b'e' {
            return Err(anyhow!("List not terminated by 'e'"));
        }

        reader.advance(1);
        Ok(BencodeValue::List(list))
    }

    /// Decoding Functionality for Integers
    ///
    /// Integers begin at b'i' and end at b'e'
    pub fn decode_integer(reader: &mut Bytes) -> Result<BencodeValue, anyhow::Error> {
        reader.advance(1);
        let mut number_bytes = Vec::new();

        while reader.has_remaining() && !reader.chunk().is_empty() {
            let byte = reader.chunk()[0];

            if byte == b'e' {
                break;
            }

            number_bytes.push(byte);
            reader.advance(1);
        }

        if !reader.has_remaining() || reader.chunk()[0] != b'e' {
            return Err(anyhow!("Integer not terminated by 'e'".to_string()));
        }
        reader.advance(1);

        let number_str =
            String::from_utf8(number_bytes).map_err(|_| anyhow!("Invalid UTF-8 in integer"))?;

        let number = number_str
            .parse::<i64>()
            .map_err(|_| anyhow!("Invalid integer format: {}", number_str))?;

        Ok(BencodeValue::Integer(number))
    }

    // Decoding Functionality for Dictionaries
    pub fn decode_dictionary(reader: &mut Bytes) -> Result<BencodeValue, anyhow::Error> {
        reader.advance(1);
        let mut dictionary = Vec::new();

        while reader.has_remaining() && reader.chunk()[0] != b'e' {
            // Make sure the key is a byte
            let key = match Self::decode_from_reader(reader)? {
                BencodeValue::Bytes(b) => b,
                _ => return Err(anyhow!("Dictionary key must be a byte string"))
            }; 
            let value = Self::decode_from_reader(reader)?;

            dictionary.push((key, value));
        }

        if !reader.has_remaining() || reader.chunk()[0] != b'e' {
            return Err(anyhow!("Dictionary not terminated by 'e'".to_string()));
        }
        reader.advance(1);

        Ok(BencodeValue::Dictionary(dictionary))
    }

 
    /// Decodes bytes
    pub fn decode_bytes(reader: &mut Bytes) -> Result<BencodeValue, anyhow::Error> {
        let mut length_bytes = Vec::new();

        while reader.has_remaining() && !reader.chunk().is_empty() {
            let byte = reader.chunk()[0];

            if byte == b':' {
                break;
            }

            if !byte.is_ascii_digit() {
                return Err(anyhow!("Invalid Bytes Length Prefix"));
            }
            length_bytes.push(byte);
            reader.advance(1);
        }

        if !reader.has_remaining() || reader.chunk()[0] != b':' {
            return Err(anyhow!("Expected Values not Found"));
        }

        reader.advance(1);

        let length_str = String::from_utf8(length_bytes)?;
        let length: usize = length_str.parse()?;

        if reader.remaining() < length {
            return Err(anyhow!("Not enough bytes to read string"));
        }

        let value = reader.copy_to_bytes(length);
        Ok(BencodeValue::Bytes(value))
    }
}
