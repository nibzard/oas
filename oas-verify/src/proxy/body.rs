//! Request/response body buffering for validation
//!
//! Provides size-limited buffering with automatic disk spillage
//! for large payloads exceeding memory thresholds.

use hyper::body::Bytes;
use std::fmt;
use std::io::{self, Read, Write};
use tempfile::NamedTempFile;

/// Buffered body with automatic size-based storage strategy
///
/// - Small payloads (≤ max_buffer_size): stored in memory
/// - Large payloads (> max_buffer_size): streamed to temp disk storage
pub enum BufferedBody {
    /// In-memory storage for small payloads
    Memory(Vec<u8>),
    /// Disk-backed storage for large payloads
    Disk(NamedTempFile, usize),
}

impl BufferedBody {
    /// Create a new buffered body, automatically choosing storage strategy
    pub fn new(data: Vec<u8>, max_buffer_size: usize) -> Self {
        if data.len() <= max_buffer_size {
            Self::Memory(data)
        } else {
            // Spill to disk for large payloads
            match Self::spill_to_disk(data.clone()) {
                Ok((file, size)) => Self::Disk(file, size),
                Err(e) => {
                    // Fallback to memory if disk write fails
                    eprintln!("Warning: Failed to spill to disk, keeping in memory: {}", e);
                    Self::Memory(data)
                }
            }
        }
    }

    /// Create from hyper Bytes
    pub fn from_bytes(bytes: Bytes, max_buffer_size: usize) -> Self {
        Self::new(bytes.to_vec(), max_buffer_size)
    }

    /// Spill data to temporary disk storage
    fn spill_to_disk(data: Vec<u8>) -> io::Result<(NamedTempFile, usize)> {
        let mut temp_file = NamedTempFile::new()?;
        let size = data.len();
        temp_file.write_all(&data)?;
        temp_file.flush()?;
        Ok((temp_file, size))
    }

    /// Get body size in bytes
    pub fn len(&self) -> usize {
        match self {
            Self::Memory(data) => data.len(),
            Self::Disk(_, size) => *size,
        }
    }

    /// Check if body is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Get storage type
    pub fn storage_type(&self) -> &'static str {
        match self {
            Self::Memory(_) => "memory",
            Self::Disk(_, _) => "disk",
        }
    }

    /// Read entire body into memory
    ///
    /// For memory-backed bodies, this is cheap.
    /// For disk-backed bodies, this reads the entire file.
    pub fn to_bytes(&self) -> io::Result<Vec<u8>> {
        match self {
            Self::Memory(data) => Ok(data.clone()),
            Self::Disk(file, size) => {
                let mut buf = Vec::with_capacity(*size);
                let mut handle = file.reopen()?;
                handle.read_to_end(&mut buf)?;
                Ok(buf)
            }
        }
    }

    /// Read body as UTF-8 string
    pub fn to_string(&self) -> io::Result<String> {
        let bytes = self.to_bytes()?;
        String::from_utf8(bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// Create a streaming reader for the body
    ///
    /// Returns a boxed reader that can be used to stream the body content.
    pub fn reader(&self) -> io::Result<Box<dyn Read + Send + 'static>> {
        match self {
            Self::Memory(data) => {
                Ok(Box::new(std::io::Cursor::new(data.clone())))
            }
            Self::Disk(file, _) => {
                Ok(Box::new(file.reopen()?))
            }
        }
    }

    /// Convert to hyper body
    pub fn to_hyper_body(&self) -> hyper::body::Bytes {
        match self {
            Self::Memory(data) => Bytes::copy_from_slice(data),
            Self::Disk(_file, _) => {
                // For disk-backed, we need to read into memory
                // This is a limitation for now - could be optimized
                match self.to_bytes() {
                    Ok(bytes) => Bytes::from(bytes),
                    Err(_) => Bytes::new(),
                }
            }
        }
    }
}

impl fmt::Debug for BufferedBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BufferedBody")
            .field("storage_type", &self.storage_type())
            .field("size", &self.len())
            .finish()
    }
}

impl Clone for BufferedBody {
    fn clone(&self) -> Self {
        match self {
            Self::Memory(data) => Self::Memory(data.clone()),
            Self::Disk(file, size) => {
                // Clone by reading from disk
                match file.reopen().and_then(|mut f| {
                    let mut buf = Vec::with_capacity(*size);
                    f.read_to_end(&mut buf)?;
                    Ok(buf)
                }) {
                    Ok(data) => Self::new(data, *size),
                    Err(e) => {
                        eprintln!("Warning: Failed to clone disk-backed body: {}", e);
                        Self::Memory(vec![])
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_small_body_memory() {
        let data = b"hello world".to_vec();
        let body = BufferedBody::new(data.clone(), 1024);

        assert!(matches!(body, BufferedBody::Memory(_)));
        assert_eq!(body.len(), 11);
        assert_eq!(body.storage_type(), "memory");
    }

    #[test]
    fn test_large_body_disk() {
        let data = vec![0u8; 11 * 1024 * 1024]; // 11MB
        let body = BufferedBody::new(data.clone(), 10 * 1024 * 1024);

        assert!(matches!(body, BufferedBody::Disk(_, _)));
        assert_eq!(body.len(), data.len());
        assert_eq!(body.storage_type(), "disk");
    }

    #[test]
    fn test_empty_body() {
        let body = BufferedBody::new(vec![], 1024);

        assert!(body.is_empty());
        assert_eq!(body.len(), 0);
    }

    #[test]
    fn test_to_bytes_memory() {
        let data = b"test data".to_vec();
        let body = BufferedBody::new(data.clone(), 1024);

        assert_eq!(body.to_bytes().unwrap(), data);
    }

    #[test]
    fn test_to_bytes_disk() {
        let data = vec![42u8; 11 * 1024 * 1024];
        let body = BufferedBody::new(data.clone(), 10 * 1024 * 1024);

        assert_eq!(body.to_bytes().unwrap().len(), data.len());
    }

    #[test]
    fn test_to_string() {
        let data = b"hello world".to_vec();
        let body = BufferedBody::new(data, 1024);

        assert_eq!(body.to_string().unwrap(), "hello world");
    }

    #[test]
    fn test_clone_memory() {
        let body = BufferedBody::new(vec![1, 2, 3], 1024);
        let clone = body.clone();

        assert_eq!(body.to_bytes().unwrap(), clone.to_bytes().unwrap());
    }
}
