use std::io::{Read, Seek, SeekFrom};
use windows::Win32::System::Com;

/// Wrapper around IStream that implements std::io::Read and std::io::Seek
/// This allows IStream to be used directly with Rust's standard I/O traits
pub struct IStreamWrapper<'a> {
    stream: &'a Com::IStream,
}

impl<'a> IStreamWrapper<'a> {
    /// Create a new wrapper around an IStream
    pub fn new(stream: &'a Com::IStream) -> Self {
        Self { stream }
    }
}

/// Implementation of std::io::Read for IStreamWrapper
impl<'a> Read for IStreamWrapper<'a> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let mut bytes_read: u32 = 0;
        let hr = unsafe {
            self.stream.Read(
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                buf.len() as u32,
                Some(&mut bytes_read),
            )
        };

        if hr.is_ok() {
            Ok(bytes_read as usize)
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("IStream::Read failed with HRESULT: {:?}", hr),
            ))
        }
    }
}

/// Implementation of std::io::Seek for IStreamWrapper
impl<'a> Seek for IStreamWrapper<'a> {
    fn seek(&mut self, pos: SeekFrom) -> std::io::Result<u64> {
        let (offset, origin) = match pos {
            SeekFrom::Start(pos) => (pos as i64, Com::STREAM_SEEK_SET),
            SeekFrom::End(pos) => (pos, Com::STREAM_SEEK_END),
            SeekFrom::Current(pos) => (pos, Com::STREAM_SEEK_CUR),
        };

        let mut new_position: u64 = 0;
        let hr = unsafe {
            self.stream.Seek(offset, origin, Some(&mut new_position))
        };

        if hr.is_ok() {
            Ok(new_position)
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!("IStream::Seek failed with HRESULT: {:?}", hr),
            ))
        }
    }
}
