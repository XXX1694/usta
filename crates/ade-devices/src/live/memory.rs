use std::fs::File;
use std::io;
use std::os::fd::AsRawFd;
use std::ptr::{self, NonNull};
use std::slice;

#[derive(Debug)]
pub struct Memory {
    start: NonNull<u8>,
    length: usize,
    whole: usize,
}

unsafe impl Send for Memory {}
unsafe impl Sync for Memory {}

impl Memory {
    pub fn blank(length: usize) -> io::Result<Self> {
        Self::mapped(length, libc::MAP_PRIVATE | libc::MAP_ANON, -1)
    }

    pub fn of_file(file: &File, length: usize) -> io::Result<Self> {
        Self::mapped(length, libc::MAP_SHARED, file.as_raw_fd())
    }

    pub fn holding(bytes: &[u8]) -> io::Result<Self> {
        let mut memory = Self::blank(bytes.len())?;
        memory.bytes_mut().copy_from_slice(bytes);
        Ok(memory)
    }

    pub fn with_rows(rows: &[u8], row: usize, stride: usize) -> io::Result<Self> {
        let mut memory = Self::blank(rows.len().div_ceil(row.max(1)) * stride)?;
        let kept = row.min(stride);
        for (to, from) in memory
            .bytes_mut()
            .chunks_mut(stride)
            .zip(rows.chunks(row.max(1)))
        {
            let kept = kept.min(from.len());
            to[..kept].copy_from_slice(&from[..kept]);
        }
        Ok(memory)
    }

    pub fn start(&self) -> NonNull<u8> {
        self.start
    }

    pub fn whole_pages(&self) -> usize {
        self.whole
    }

    pub fn bytes(&self) -> &[u8] {
        unsafe { slice::from_raw_parts(self.start.as_ptr(), self.length) }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        unsafe { slice::from_raw_parts_mut(self.start.as_ptr(), self.length) }
    }

    fn mapped(length: usize, flags: i32, descriptor: i32) -> io::Result<Self> {
        let page = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) })
            .map_err(|_| io::Error::last_os_error())?;
        let whole = length.max(1).next_multiple_of(page);
        let start = unsafe {
            libc::mmap(
                ptr::null_mut(),
                whole,
                libc::PROT_READ | libc::PROT_WRITE,
                flags,
                descriptor,
                0,
            )
        };
        if start == libc::MAP_FAILED {
            return Err(io::Error::last_os_error());
        }
        let start = NonNull::new(start.cast()).ok_or_else(io::Error::last_os_error)?;
        Ok(Self {
            start,
            length,
            whole,
        })
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        unsafe {
            libc::munmap(self.start.as_ptr().cast(), self.whole);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Seek, SeekFrom, Write};

    use super::*;

    #[test]
    fn memory_starts_on_a_page_and_keeps_what_was_written() -> io::Result<()> {
        let memory = Memory::holding(&[1, 2, 3])?;
        assert_eq!(memory.bytes(), [1, 2, 3]);
        assert_eq!(memory.start().as_ptr() as usize % memory.whole_pages(), 0);
        Ok(())
    }

    #[test]
    fn rows_are_laid_out_with_room_between_them() -> io::Result<()> {
        let memory = Memory::with_rows(&[1, 2, 3, 4, 5, 6], 3, 4)?;
        assert_eq!(memory.bytes(), [1, 2, 3, 0, 4, 5, 6, 0]);
        Ok(())
    }

    #[test]
    fn a_file_is_seen_as_it_is_written() -> io::Result<()> {
        let mut file = tempfile::tempfile()?;
        file.set_len(64)?;
        let mut memory = Memory::of_file(&file, 64)?;
        file.write_all(&[7; 64])?;
        assert_eq!(memory.bytes(), [7; 64]);
        memory.bytes_mut()[0] = 9;
        file.seek(SeekFrom::Start(0))?;
        let mut read = [0; 1];
        file.read_exact(&mut read)?;
        assert_eq!(read, [9]);
        Ok(())
    }
}
