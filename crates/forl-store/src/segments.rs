//! The files of a log (§62.3): the first one, and one more for each time that [`crate::Journal::rotate`] began another.
//!
//! The records in all of them are one chain, and a place in the log counts from the first byte of the first file. A later
//! file begins with its header: its number, the sequence of its first record and the digest of the last record before it.
//! All of that follows from the records before, so a header is compared and never believed. The first file has none,
//! because nothing stands before it.

use crate::{
    Anchor, SEGMENT_HEADER_DOMAIN, SegmentHeader, StoreError,
    steps::{Step, Steps},
};
use forl_types::Digest32;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

pub(crate) const SEGMENT: &str = "journal.provisional";

fn name(number: u32) -> String {
    match number {
        0 => SEGMENT.to_owned(),
        later => format!("{SEGMENT}.{later:06}"),
    }
}

/// The header of a segment whose first record comes after `head`.
pub(crate) fn header(segment: u32, head: Anchor) -> SegmentHeader {
    SegmentHeader {
        segment,
        first_seq: head.seq + 1,
        prev_last: head.head,
        codec: SegmentHeader::PROVISIONAL_CODEC_V1,
    }
}

/// What a later segment begins with: its header and the header's digest.
fn beginning(segment: u32, head: Anchor) -> Vec<u8> {
    let mut bytes = header(segment, head).encode();
    let digest = Digest32::of(SEGMENT_HEADER_DOMAIN, &bytes);
    bytes.extend(digest.as_bytes());
    bytes
}

/// How many segments come after the first in `root`, by the number of the last one. A log that misses one of them does not
/// open. If the last ones are missing, only a checkpoint shows it.
pub(crate) fn later(root: &Path) -> Result<u32, StoreError> {
    let mut last = 0;
    for entry in fs::read_dir(root).map_err(|e| StoreError::io(root, e))? {
        let file = entry.map_err(|e| StoreError::io(root, e))?.file_name();
        let number = file.to_str().and_then(|file| {
            let number = file
                .strip_prefix(SEGMENT)?
                .strip_prefix('.')?
                .parse()
                .ok()?;
            (name(number) == file).then_some(number)
        });
        last = last.max(number.unwrap_or(0));
    }
    Ok(last)
}

struct Part {
    path: PathBuf,
    file: File,
    /// Where its first byte stands in the log.
    from: u64,
}

impl Part {
    fn end(&self) -> Result<u64, StoreError> {
        let stat = self.file.metadata();
        Ok(self.from + stat.map_err(|e| StoreError::io(&self.path, e))?.len())
    }
}

/// The files of one log, read and written as if they were one. A read ends where a file ends, and only the last file is
/// written.
pub(crate) struct Segments {
    /// Never empty.
    parts: Vec<Part>,
    at: u64,
}

impl Segments {
    pub(crate) fn one(path: PathBuf, file: File) -> Self {
        let first = Part {
            path,
            file,
            from: 0,
        };
        Self {
            parts: vec![first],
            at: 0,
        }
    }

    /// Open the segments of `root` after the first, each with `how`.
    pub(crate) fn join(&mut self, root: &Path, how: &OpenOptions) -> Result<(), StoreError> {
        for number in 1..=later(root)? {
            let path = root.join(name(number));
            let file = how.open(&path);
            let file = file.map_err(|source| StoreError::SegmentUnreadable {
                path: path.clone(),
                source,
            })?;
            let from = self.size()?;
            self.parts.push(Part { path, file, from });
        }
        Ok(())
    }

    fn last(&self) -> &Part {
        self.parts.last().expect("a log has a first file")
    }

    pub(crate) fn count(&self) -> usize {
        self.parts.len()
    }

    /// Where the last segment begins, with its header.
    pub(crate) fn last_from(&self) -> u64 {
        self.last().from
    }

    /// Where the log ends.
    pub(crate) fn size(&self) -> Result<u64, StoreError> {
        self.last().end()
    }

    /// Where the segment ends that stands at `index`.
    pub(crate) fn end_of(&self, index: usize) -> Result<u64, StoreError> {
        self.parts[index].end()
    }

    fn holding(&self, at: u64) -> usize {
        self.parts.partition_point(|part| part.from <= at) - 1
    }

    /// Where the segment ends that holds the byte at `at`.
    pub(crate) fn end_at(&self, at: u64) -> Result<u64, StoreError> {
        self.end_of(self.holding(at))
    }

    /// `source` with the path of the file that was last read or written.
    pub(crate) fn error(&self, source: io::Error) -> StoreError {
        StoreError::io(&self.parts[self.holding(self.at)].path, source)
    }

    /// Hold the header of the segment at `index` against the record before it, and say where its own records begin.
    pub(crate) fn begin(&mut self, index: usize, head: Anchor) -> Result<u64, StoreError> {
        let from = self.parts[index].from;
        if index == 0 {
            return Ok(from);
        }
        let wanted = beginning(index as u32, head);
        let first = from + wanted.len() as u64;
        let mut found = vec![0; wanted.len()];
        let whole = first <= self.end_of(index)?;
        if whole {
            self.seek(SeekFrom::Start(from))
                .and_then(|_| self.read_exact(&mut found))
                .map_err(|e| self.error(e))?;
        }
        if !whole || found != wanted {
            return Err(StoreError::Corrupt { offset: from });
        }
        Ok(first)
    }

    /// Put another segment behind the others, for the records after `head`, and say where the first of them goes. The file is
    /// synced before it has its name, so nobody finds half a header.
    pub(crate) fn add(
        &mut self,
        root: &Path,
        head: Anchor,
        steps: &Steps,
    ) -> Result<u64, StoreError> {
        let number = u32::try_from(self.parts.len())
            .map_err(|_| StoreError::Invalid("the log has too many segments"))?;
        let from = self.size()?;
        let bytes = beginning(number, head);
        let (temp, path) = (root.join("segment.tmp"), root.join(name(number)));
        let mut how = OpenOptions::new();
        how.read(true).write(true).create(true).truncate(true);
        let mut file = how.open(&temp).map_err(|e| StoreError::io(&temp, e))?;
        file.write_all(&bytes)
            .and_then(|()| steps.sync(Step::FileSynced, &file))
            .map_err(|e| StoreError::io(&temp, e))?;
        // The writer holds the log, and the log would have been opened with a file of this name.
        fs::rename(&temp, &path).map_err(|e| StoreError::io(&path, e))?;
        steps
            .sync_folder(Step::FolderSynced, root)
            .map_err(|e| StoreError::io(root, e))?;
        self.parts.push(Part { path, file, from });
        Ok(from + bytes.len() as u64)
    }

    /// Cut the last segment off at `at`.
    pub(crate) fn cut(&mut self, at: u64, steps: &Steps) -> Result<(), StoreError> {
        let last = self.last();
        last.file
            .set_len(at - last.from)
            .map_err(|e| StoreError::io(&last.path, e))?;
        self.sync(steps)
    }

    pub(crate) fn sync(&self, steps: &Steps) -> Result<(), StoreError> {
        let last = self.last();
        steps
            .sync(Step::LogSynced, &last.file)
            .map_err(|e| StoreError::io(&last.path, e))
    }

    /// Write all records to `out`, one after the other, without the headers between them.
    pub(crate) fn copy_records(&mut self, out: &mut File) -> Result<(), StoreError> {
        for index in 0..self.parts.len() {
            let header = match index {
                0 => 0,
                _ => beginning(index as u32, Anchor::genesis()).len() as u64,
            };
            let from = self.parts[index].from + header;
            let length = self.end_of(index)?.saturating_sub(from);
            self.seek(SeekFrom::Start(from))
                .and_then(|_| io::copy(&mut Read::by_ref(self).take(length), out))
                .map_err(|e| self.error(e))?;
        }
        Ok(())
    }
}

impl Read for Segments {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let index = self.holding(self.at);
        let part = &mut self.parts[index];
        part.file.seek(SeekFrom::Start(self.at - part.from))?;
        let read = part.file.read(buffer)?;
        self.at += read as u64;
        Ok(read)
    }
}

impl Seek for Segments {
    /// Places count from the log's beginning. Nobody asks for another one.
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let SeekFrom::Start(at) = to else {
            return Err(io::ErrorKind::Unsupported.into());
        };
        self.at = at;
        Ok(at)
    }
}

impl Write for Segments {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let last = self.parts.last_mut().expect("a log has a first file");
        let Some(at) = self.at.checked_sub(last.from) else {
            return Err(io::ErrorKind::PermissionDenied.into());
        };
        last.file.seek(SeekFrom::Start(at))?;
        let written = last.file.write(bytes)?;
        self.at += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
