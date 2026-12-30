//! Read-only reader for Peachtree `.ptb` backup containers.
//!
//! A `.ptb` is a plain ZIP of Btrieve `.DAT` files, forms and reports. This
//! crate opens the container, reads the page layout of each `.DAT`, and
//! decodes the records as far as `spec/ptb-format.md` documents it. Anything
//! not proven there fails closed: no guess is ever reported as data.
//!
//! The importer never writes to the source file: everything is read into
//! memory, and only counts and mapped fields leave this crate.

use std::borrow::Cow;
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::io::{Read, Seek, SeekFrom};

/// Bytes at the start of every `.DAT` file.
pub const FILE_MAGIC: [u8; 2] = [0x46, 0x43];
/// Btrieve page header length in bytes.
pub const PAGE_HEADER_LEN: usize = 16;
/// Slot-table entry meaning "free slot".
pub const FREE_SLOT: u16 = 0xffff;
/// Offset of the page-size word inside the file header.
const PAGE_SIZE_AT: usize = 42;

// VM backups have ~123 members, up to 18 MiB per member and 28 MiB total
// uncompressed; the format notes also record a 527-member company backup.
// Leave room for much larger ledgers while bounding in-memory decompression.
const MAX_MEMBERS: u16 = 4096;
const MAX_DIRECTORY_BYTES: u64 = 8 * 1024 * 1024;
const MAX_MEMBER_BYTES: u64 = 256 * 1024 * 1024;
const MAX_BACKUP_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug)]
pub enum PtbError {
    Io(std::io::Error),
    Zip(String),
    UnknownContainer,
    ArchiveLimit(&'static str),
    DuplicateMember,
    BadFile(&'static str),
    BadPage(&'static str),
    UnknownPageSize(u16),
    MissingJournal(&'static str),
    MalformedJournal(&'static str),
    InvalidHeaderKey,
    AmbiguousHeader,
    OrphanJournalRows,
    /// A document names transactions but carries no figure for them, so an
    /// import would have to invent the money it moved.
    MissingAmounts(String),
    /// No journal in the file carries a figure at all: the money is absent by
    /// construction, so there is nothing faithful to import.
    NoFigures,
    /// The chart yielded no account, so the file cannot become a company.
    EmptyChart,
    /// A ledger row posts to an account the readable chart does not hold.
    UnknownAccount(String),
}

impl fmt::Display for PtbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            PtbError::Zip(m) => write!(f, "zip: {m}"),
            Self::UnknownContainer => write!(f, "not a .ptb container"),
            Self::ArchiveLimit(limit) => write!(f, "backup exceeds the {limit} limit"),
            Self::DuplicateMember => write!(f, "backup contains duplicate member names"),
            Self::BadFile(m) => write!(f, "bad file: {m}"),
            Self::BadPage(m) => write!(f, "bad page: {m}"),
            Self::UnknownPageSize(v) => write!(f, "unknown page size {v}"),
            Self::MissingJournal(table) => write!(f, "the backup is missing {table}"),
            Self::MalformedJournal(table) => write!(f, "{table} is unreadable or incomplete"),
            Self::InvalidHeaderKey => {
                write!(f, "a journal header has no usable date or transaction ID")
            }
            Self::AmbiguousHeader => {
                write!(f, "multiple journal headers claim the same transaction")
            }
            Self::OrphanJournalRows => {
                write!(f, "journal rows have no matching transaction header")
            }
            Self::MissingAmounts(reference) => write!(
                f,
                "document {reference} carries no debit or credit in this file, \
                 so the file cannot be imported"
            ),
            Self::NoFigures => write!(
                f,
                "the journals name transactions but not one of them carries a figure, \
                 so the file cannot be imported"
            ),
            Self::EmptyChart => write!(f, "the chart holds no account that could be read"),
            Self::UnknownAccount(number) => write!(
                f,
                "a journal row posts to account {number}, which could not be read from the chart"
            ),
        }
    }
}

impl std::error::Error for PtbError {}

impl From<std::io::Error> for PtbError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// A `.ptb` container: the members it holds, decompressed in memory.
pub struct Ptb {
    members: BTreeMap<String, Vec<u8>>,
}

impl Ptb {
    pub fn open(path: &std::path::Path) -> Result<Self, PtbError> {
        Self::read_archive(
            std::fs::File::open(path)?,
            MAX_MEMBER_BYTES,
            MAX_BACKUP_BYTES,
        )
    }

    fn read_archive(
        mut source: impl Read + Seek,
        member_limit: u64,
        total_limit: u64,
    ) -> Result<Self, PtbError> {
        let (count, directory_start) = zip_directory(&mut source)?;
        if count == 0 {
            return Err(PtbError::UnknownContainer);
        }
        let metadata_only = Cell::new(true);
        let mut zip = zip::ZipArchive::with_config(
            zip::read::Config {
                archive_offset: zip::read::ArchiveOffset::Known(0),
            },
            ZipSource {
                source,
                directory_start,
                metadata_only: &metadata_only,
            },
        )
        .map_err(|e| PtbError::Zip(e.to_string()))?;
        metadata_only.set(false);
        if zip.central_directory_start() != directory_start {
            return Err(PtbError::UnknownContainer);
        }
        // zip 2.x indexes by name during construction, before by_index().
        // A count mismatch means a duplicate was already silently replaced.
        if zip.len() != usize::from(count) {
            return Err(PtbError::DuplicateMember);
        }
        let mut members = BTreeMap::new();
        let mut names = HashSet::new();
        let (mut declared, mut actual) = (0, 0);
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| PtbError::Zip(e.to_string()))?;
            let name = entry.name().to_owned();
            if !names.insert(name.to_ascii_uppercase()) {
                return Err(PtbError::DuplicateMember);
            }
            let size = entry.size();
            check_member_size(size, member_limit, total_limit - declared)?;
            declared += size;
            let remaining = total_limit - actual;
            let mut data = Vec::new();
            // Read through EOF (including ZIP's CRC check) even when the entry
            // is exactly at the limit. The extra byte distinguishes overflow.
            entry
                .by_ref()
                .take(member_limit.min(remaining) + 1)
                .read_to_end(&mut data)?;
            let size = data.len() as u64;
            check_member_size(size, member_limit, remaining)?;
            if size != entry.size() {
                return Err(PtbError::BadFile(
                    "ZIP member size disagrees with its contents",
                ));
            }
            actual += size;
            members.insert(name, data);
        }
        Ok(Self { members })
    }

    /// Names of the backup's members, sorted.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.members.keys().map(String::as_str)
    }

    /// Names of the data files, in the order the reference keeps them.
    pub fn tables(&self) -> Vec<&str> {
        self.members
            .keys()
            .map(String::as_str)
            .filter(|n| n.to_ascii_uppercase().ends_with(".DAT"))
            .collect()
    }

    /// One member's bytes.
    pub fn member(&self, name: &str) -> Option<&[u8]> {
        self.members.get(name).map(Vec::as_slice).or_else(|| {
            self.members
                .iter()
                .find(|(candidate, _)| candidate.eq_ignore_ascii_case(name))
                .map(|(_, data)| data.as_slice())
        })
    }

    /// Reads one table. Unknown tables still parse; only the record layout is
    /// shared, and any page that does not check out is skipped, not guessed.
    pub fn table(&self, name: &str) -> Result<Dat<'_>, PtbError> {
        let bytes = self
            .member(name)
            .ok_or(PtbError::BadFile("no such member"))?;
        Dat::parse(name, bytes)
    }
}

fn check_member_size(size: u64, member_limit: u64, remaining: u64) -> Result<(), PtbError> {
    if size > member_limit {
        return Err(PtbError::ArchiveLimit("per-member decompression"));
    }
    if size > remaining {
        return Err(PtbError::ArchiveLimit("total decompression"));
    }
    Ok(())
}

/// Preflight the standard single-disk ZIP directory that Peachtree writes.
/// The library allocates its directory index before exposing the entry count.
fn zip_directory(source: &mut (impl Read + Seek)) -> Result<(u16, u64), PtbError> {
    const FOOTER_LEN: usize = 22;
    let length = source.seek(SeekFrom::End(0))?;
    let tail_len = length.min(FOOTER_LEN as u64 + u64::from(u16::MAX));
    let mut tail = vec![0; tail_len as usize];
    source.seek(SeekFrom::Start(length - tail_len))?;
    source.read_exact(&mut tail)?;
    const END_SIGNATURE: &[u8] = b"PK\x05\x06";
    let (at, footer) = tail
        .windows(FOOTER_LEN)
        .enumerate()
        .rfind(|&(at, footer)| {
            footer.starts_with(END_SIGNATURE)
                && at + FOOTER_LEN + usize::from(word(footer, 20)) == tail.len()
        })
        .ok_or(PtbError::UnknownContainer)?;
    if tail[at + 4..].windows(4).any(|part| part == END_SIGNATURE) {
        return Err(PtbError::UnknownContainer);
    }
    let count = word(footer, 10);
    if count > MAX_MEMBERS || word(footer, 8) > MAX_MEMBERS {
        return Err(PtbError::ArchiveLimit("archive member count"));
    }
    let directory_size = u64::from(dword(footer, 12));
    if directory_size > MAX_DIRECTORY_BYTES {
        return Err(PtbError::ArchiveLimit("ZIP directory size"));
    }
    let directory_start = u64::from(dword(footer, 16));
    let directory_end = directory_start + directory_size;
    if footer[4..8] != [0; 4]
        || word(footer, 8) != count
        || directory_end != length - tail_len + at as u64
    {
        return Err(PtbError::UnknownContainer);
    }
    // Check the uncollapsed directory before the ZIP crate indexes it. Do not
    // let the crate allocate from another end record in malformed metadata.
    source.seek(SeekFrom::Start(directory_start))?;
    let mut directory = vec![0; directory_size as usize];
    source.read_exact(&mut directory)?;
    if directory.windows(4).any(|part| part == END_SIGNATURE) {
        return Err(PtbError::UnknownContainer);
    }
    let mut rest = directory.as_slice();
    for _ in 0..count {
        let header = rest.get(..46).ok_or(PtbError::UnknownContainer)?;
        if !header.starts_with(b"PK\x01\x02") {
            return Err(PtbError::UnknownContainer);
        }
        let variable = [28, 30, 32]
            .into_iter()
            .map(|at| usize::from(word(header, at)))
            .sum::<usize>();
        rest = rest
            .get(46 + variable..)
            .ok_or(PtbError::UnknownContainer)?;
    }
    if !rest.is_empty() {
        return Err(PtbError::UnknownContainer);
    }
    Ok((count, directory_start))
}

// While ZIP scans for the directory, do not expose payload bytes that could
// look like an earlier directory and bypass preflight on the library's retry.
struct ZipSource<'a, R> {
    source: R,
    directory_start: u64,
    metadata_only: &'a Cell<bool>,
}

impl<R: Read + Seek> Read for ZipSource<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.metadata_only.get() && !buf.is_empty() {
            let distance = self
                .directory_start
                .saturating_sub(self.source.stream_position()?);
            if distance >= buf.len() as u64 {
                return Err(std::io::ErrorKind::InvalidData.into());
            }
            if distance != 0 {
                let prefix = distance as usize;
                buf[..prefix].fill(0);
                self.source.seek(SeekFrom::Start(self.directory_start))?;
                return self.source.read(&mut buf[prefix..]).map(|n| n + prefix);
            }
        }
        self.source.read(buf)
    }
}

impl<R: Seek> Seek for ZipSource<'_, R> {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        self.source.seek(position)
    }
}

fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn dword(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four-byte word"))
}

/// A field inside a record: identifier, flags and raw payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub tag: u16,
    pub flags: u8,
    pub data: Vec<u8>,
}

/// One Btrieve record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub number: u16,
    pub flags: u16,
    pub key_id: u16,
    /// The record's own key bytes. A chart account's number lives here, not in
    /// a field: in the synthetic backup the record at `CHART.DAT` page 13
    /// offset 16 reads `16 00 | 00 00 | 01 00 | 04 00 | "1010"`, then a
    /// description field `0e 00 | 00 | 0c 00 | "Cash on Hand"`.
    pub key: Vec<u8>,
    pub fields: Vec<Field>,
    /// The record ended in bytes that do not form an entry: the fields before
    /// that point are kept, but the caller must not treat the record as whole.
    pub truncated: bool,
}

impl Dat<'_> {
    /// Account number by the id the ledger rows carry.
    ///
    /// The chart keeps a number-keyed index page whose entries are the account
    /// number in sixteen NUL-padded bytes and then a word that reads as
    /// `0x6ff + id`. The same file proves the reading: 1010 carries id 1, 1100
    /// id 3, 1500 id 7, 4000 id 21, 5000 id 27 and 3920 id 51, and every one of
    /// those is the id the posted journal rows carry for that account.
    ///
    /// Entries that do not read as a number and an id are left out rather than
    /// guessed at; a caller that finds an account missing keeps its rows
    /// unattached. The map is kept by id because two ids that name the same
    /// number must both stay readable. The whole field is read: cut to four
    /// digits, a real chart's longer numbers pass for other accounts.
    pub fn account_numbers(&self) -> std::collections::BTreeMap<u16, String> {
        let mut numbers = std::collections::BTreeMap::new();
        let pages = self.raw.len() / self.page_size;
        for page in 0..pages {
            let base = page * self.page_size;
            let kind = u16::from_le_bytes([self.raw[base + 4], self.raw[base + 5]]);
            if kind != CHART_NUMBER_INDEX {
                continue;
            }
            let mut at = base + INDEX_HEADER_LEN;
            while at + INDEX_ENTRY_LEN <= base + self.page_size {
                let number = trim_text(&self.raw[at..at + INDEX_ID_AT]);
                if !looks_like_text(&number) {
                    break;
                }
                let Some(id) = dword(self.raw, at + INDEX_ID_AT).checked_sub(INDEX_ID_BIAS) else {
                    break;
                };
                if !(1..=0x1ff).contains(&id) {
                    break;
                }
                numbers.insert(id as u16, number);
                at += INDEX_ENTRY_LEN;
            }
        }
        numbers
    }

    /// The id each account number carries, the inverse of
    /// [`Dat::account_numbers`].
    pub fn account_ids(&self) -> std::collections::BTreeMap<String, u16> {
        self.account_numbers()
            .into_iter()
            .map(|(id, number)| (number, id))
            .collect()
    }
}

impl Record {
    pub fn field(&self, tag: u16) -> Option<&Field> {
        self.fields.iter().find(|f| f.tag == tag)
    }

    /// The key bytes as text, trimmed; `None` when empty.
    pub fn key_text(&self) -> Option<String> {
        if self.key.is_empty() {
            return None;
        }
        Some(String::from_utf8_lossy(&self.key).trim_end().to_string())
    }

    /// First text field for a tag, decoded as UTF-8 lossily.
    pub fn text(&self, tag: u16) -> Option<String> {
        self.field(tag)
            .map(|f| String::from_utf8_lossy(&f.data).trim_end().to_string())
    }

    /// Little-endian integer field.
    pub fn int(&self, tag: u16) -> Option<i64> {
        let f = self.field(tag)?;
        Some(signed_le(&f.data))
    }

    /// Length of the record once its runs are filled back in.
    fn size(&self) -> usize {
        self.key.len()
            + self
                .fields
                .iter()
                .map(|f| usize::from(f.tag) + f.data.len())
                .sum::<usize>()
    }

    /// The bytes at a fixed offset of the filled-in record. The file stores a
    /// record as literal bytes with runs between them, so what reads as an
    /// entry is `<run length><fill byte><literal length><literal>`.
    fn window<const N: usize>(&self, at: usize) -> [u8; N] {
        let mut bytes = self
            .key
            .iter()
            .copied()
            .chain(self.fields.iter().flat_map(|f| {
                std::iter::repeat_n(f.flags, usize::from(f.tag)).chain(f.data.iter().copied())
            }))
            .skip(at);
        std::array::from_fn(|_| bytes.next().unwrap_or(0))
    }
}

fn signed_le(data: &[u8]) -> i64 {
    let mut buf = [0u8; 8];
    let n = data.len().min(8);
    buf[..n].copy_from_slice(&data[..n]);
    let wide = i64::from_le_bytes(buf);
    match n {
        1 => (data[0] as i8) as i64,
        2 => i16::from_le_bytes([buf[0], buf[1]]) as i64,
        4 => i32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]) as i64,
        _ => wide,
    }
}

/// A parsed `.DAT` table.
#[derive(Debug)]
pub struct Dat<'a> {
    pub name: String,
    pub page_size: usize,
    pub pages: usize,
    /// Pages that looked like data pages and passed the framing check.
    pub data_pages: usize,
    /// Pages skipped because the framing did not check out.
    pub skipped_pages: usize,
    /// Records dropped because their framing did not check out.
    pub bad_records: usize,
    /// Slots whose key repeats an earlier record: the backup keeps whole pages
    /// of stale copies, so CHART.DAT has 104 slots for 53 accounts.
    pub duplicate_records: usize,
    pub records: Vec<Record>,
    raw: &'a [u8],
    invalid_pages: usize,
}

impl<'a> Dat<'a> {
    pub fn parse(name: &str, raw: &'a [u8]) -> Result<Self, PtbError> {
        if raw.len() < PAGE_SIZE_AT + 2 {
            return Err(PtbError::BadFile("file header too short"));
        }
        if raw[0..2] != FILE_MAGIC {
            return Err(PtbError::BadFile("bad magic"));
        }
        let page_size = u16::from_le_bytes([raw[PAGE_SIZE_AT], raw[PAGE_SIZE_AT + 1]]) as usize;
        // Btrieve page sizes are multiples of the 512-byte sector, not powers
        // of two: the fixture's customer file uses 3072 and its company file
        // 1536, both of which a power-of-two rule silently dropped.
        if !(512..=65_536).contains(&page_size) || !page_size.is_multiple_of(512) {
            return Err(PtbError::UnknownPageSize(page_size as u16));
        }
        let pages = raw.len() / page_size;
        let journal = matches!(name, JOURNAL_HEADERS | JOURNAL_ROWS);
        if journal {
            if let Some(dat) = Self::journal(name, raw, page_size) {
                return Ok(dat);
            }
        }
        let mut records = Vec::new();
        let mut data_pages = 0;
        let mut skipped_pages = 0;
        let mut bad_records = 0;
        let mut invalid_pages = 0;
        for (index, page) in raw.chunks_exact(page_size).enumerate() {
            match page_records(page, journal) {
                Some((mut recs, bad)) => {
                    data_pages += 1;
                    bad_records += bad;
                    records.append(&mut recs);
                }
                None => {
                    skipped_pages += 1;
                    if journal && index != 0 && !journal_metadata_page(page) {
                        invalid_pages += 1;
                    }
                }
            }
        }
        // Stale pages repeat whole records. Keep one copy per key, preferring a
        // whole record over a truncated one; the first copy wins otherwise, so
        // the order of the file survives. The address table is exempt: an
        // address record repeats its party's key, so dropping by key would keep
        // one address and lose the party's other copies with it.
        let before = records.len();
        if name == "ADDRESS.DAT" {
            let duplicate_records = 0;
            return Ok(Self {
                name: name.to_string(),
                page_size,
                pages,
                data_pages,
                skipped_pages,
                bad_records,
                duplicate_records,
                records,
                raw,
                invalid_pages,
            });
        }
        let mut kept: Vec<Record> = Vec::with_capacity(records.len());
        let mut at: std::collections::HashMap<Vec<u8>, usize> = std::collections::HashMap::new();
        for record in records {
            if record.key.is_empty() {
                kept.push(record);
                continue;
            }
            match at.get(&record.key) {
                Some(&i) => {
                    if name == JOURNAL_ROWS
                        && (row_amount(&kept[i]) != row_amount(&record)
                            || kept[i].field(ROW_AMOUNT_ENTRY).is_some()
                                != record.field(ROW_AMOUNT_ENTRY).is_some())
                    {
                        bad_records += 1;
                    }
                    if kept[i].truncated && !record.truncated {
                        kept[i] = record;
                    }
                }
                None => {
                    at.insert(record.key.clone(), kept.len());
                    kept.push(record);
                }
            }
        }
        let records = kept;
        let duplicate_records = before - records.len();
        Ok(Self {
            name: name.to_string(),
            page_size,
            pages,
            data_pages,
            skipped_pages,
            bad_records,
            duplicate_records,
            records,
            raw,
            invalid_pages,
        })
    }

    /// A journal table as the reference writes it: superseded page copies left
    /// out, records split between pages joined, and the result held against the
    /// file's own record count. Every loss counts as a bad record or an invalid
    /// page, which refuses the restore.
    ///
    /// `None` when the data pages carry no logical id. The reference numbers
    /// every data page; only hand-built tables have none, and their records
    /// stand alone.
    fn journal(name: &str, raw: &'a [u8], page_size: usize) -> Option<Self> {
        let total = raw.len() / page_size;
        let mut pages = Vec::with_capacity(total);
        let mut map_continues = false;
        for page in raw.chunks_exact(page_size).skip(1) {
            // An allocation map takes 8192 bytes. With 4096-byte pages its
            // second half has no header, so nothing there is a page type.
            if !std::mem::take(&mut map_continues) {
                map_continues = page_size == 4096 && allocation_map(page);
                pages.push(page);
            }
        }
        let mut newest: HashMap<u32, u16> = HashMap::new();
        for page in &pages {
            if word(page, PAGE_TYPE_AT) == PAGE_TYPE_DATA {
                let version = newest.entry(dword(page, 0)).or_default();
                *version = (*version).max(word(page, VERSION_AT));
            }
        }
        if newest.len() == 1 && newest.contains_key(&0) {
            return None;
        }

        let header = live_header(raw, page_size);
        // ponytail: past 65535 updates the 16-bit page versions could wrap and
        // no longer say which copy is newest, so such a file is refused. Read
        // the allocation map instead if one ever turns up.
        let mut invalid_pages = usize::from(dword(header, VERSION_AT) > u32::from(u16::MAX));
        let mut data_pages = 0;
        let mut bad_records = 0usize;
        let mut order = Vec::new();
        let mut fragments = HashMap::new();
        for page in pages {
            if word(page, PAGE_TYPE_AT) != PAGE_TYPE_DATA {
                invalid_pages += usize::from(!journal_metadata_page(page));
                continue;
            }
            let id = dword(page, 0);
            if newest[&id] != word(page, VERSION_AT) {
                continue;
            }
            let Some((slots, end)) = slot_offsets(page).filter(|_| id != 0) else {
                invalid_pages += 1;
                continue;
            };
            data_pages += 1;
            for (i, &(start, slot)) in slots.iter().enumerate() {
                let end = slots.get(i + 1).map_or(end, |next| next.0);
                let fragment = &page[start..end];
                if fragment.len() < FRAGMENT_PREFIX_LEN
                    || fragments.insert((id, slot), fragment).is_some()
                {
                    bad_records += 1;
                }
                order.push((id, slot));
            }
        }

        let continued: HashSet<_> = fragments
            .values()
            .filter_map(|f| next_fragment(f))
            .collect();
        let whole = if name == JOURNAL_HEADERS {
            HEADER_LEN
        } else {
            ROW_LEN
        };
        let mut records = Vec::new();
        for at in order {
            if continued.contains(&at) {
                continue;
            }
            let Some(head) = fragments.remove(&at) else {
                continue;
            };
            let mut next = next_fragment(head);
            let mut record = Cow::Borrowed(head);
            // Each fragment is taken once, so a pointer loop cannot run on.
            while let Some(part) = next.and_then(|at| fragments.remove(&at)) {
                record
                    .to_mut()
                    .extend_from_slice(&part[FRAGMENT_PREFIX_LEN..]);
                next = next_fragment(part);
            }
            match parse_record(&record, true) {
                Ok(record) if next.is_none() && !record.truncated && record.size() == whole => {
                    records.push(record);
                }
                _ => bad_records += 1,
            }
        }
        bad_records += fragments.len();
        let recorded = dword(header, RECORD_COUNT_AT) as usize;
        Some(Self {
            name: name.to_string(),
            page_size,
            pages: total,
            data_pages,
            skipped_pages: total - data_pages,
            bad_records: bad_records.max(recorded.abs_diff(records.len())),
            duplicate_records: 0,
            records,
            raw,
            invalid_pages,
        })
    }

    /// Bytes past the last record in each allocated record area, as a diagnostic
    /// for unknown layouts. Free space and slot words are not padding.
    pub fn trailing_padding(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for page in self.raw.chunks_exact(self.page_size) {
            let Some((slots, end)) = slot_offsets(page) else {
                continue;
            };
            if let Some(&(last, _)) = slots.last() {
                let record = &page[last..end];
                if let Some(used) = record_end(record) {
                    out.push(record.len() - used);
                }
            }
        }
        out
    }
}

/// Page kind sits at offset 4 of every page. `0x0056` marks a record data
/// page; index pages carry `0x8000 + n` and a slot count of `0xffff`, which is
/// why the journal tables looked empty while the walker read them as data.
const PAGE_TYPE_AT: usize = 4;
const PAGE_TYPE_DATA: u16 = 0x0056;
const PAGE_TYPE_FILE_HEADER: u16 = 0x0043;
/// The update count of a page or file-header copy; the highest one is current.
const VERSION_AT: usize = 6;
/// The file header's record count.
const RECORD_COUNT_AT: usize = 28;
/// A stored fragment starts with the page id and slot its record continues at,
/// or with six `ff` bytes when the record ends in it.
const FRAGMENT_PREFIX_LEN: usize = 6;

/// Where a fragment's record continues, as `(logical page id, slot)`.
fn next_fragment(fragment: &[u8]) -> Option<(u32, u16)> {
    (fragment[..FRAGMENT_PREFIX_LEN] != [0xff; FRAGMENT_PREFIX_LEN])
        .then(|| (dword(fragment, 0), word(fragment, 4)))
}

/// The current file header. Btrieve keeps two copies and rewrites them in turn,
/// so the count on page 0 can be one update behind.
fn live_header(raw: &[u8], page_size: usize) -> &[u8] {
    raw.chunks_exact(page_size)
        .filter(|page| {
            page.starts_with(&FILE_MAGIC) && word(page, PAGE_TYPE_AT) == PAGE_TYPE_FILE_HEADER
        })
        .max_by_key(|page| dword(page, VERSION_AT))
        .unwrap_or(raw)
}

/// An allocation map ("PP"), which lists where each logical page is stored.
fn allocation_map(page: &[u8]) -> bool {
    page[2..6] == [0, 0x50, 0x50, 0]
}

fn journal_metadata_page(page: &[u8]) -> bool {
    // File copies, allocation maps, directory and index pages from the VM.
    match word(page, PAGE_TYPE_AT) {
        PAGE_TYPE_FILE_HEADER => page.starts_with(&FILE_MAGIC),
        0x0000 => {
            // Reserved 4096-byte pages carry a 32-byte block at 3686 in the
            // empty and posted VM row tables; other zero pages are blank.
            page.iter().all(|&byte| byte == 0)
                || (page.len() == 4096
                    && page[..3686].iter().all(|&byte| byte == 0)
                    && page[3718..].iter().all(|&byte| byte == 0))
        }
        0x0050 => allocation_map(page) && word(page, 14) == 0,
        // The root page of a populated index names another page at offset 14,
        // where its other pages hold 0 or 0xffff. A page mistaken for one of
        // these cannot hide its records: the file's record count would not meet.
        0x0044 | 0x8000..=0x8015 => true,
        _ => false,
    }
}

/// Record starts in ascending order, each with its slot number, and the end of
/// the allocated record area. Slots are numbered from the end of the page.
fn slot_offsets(page: &[u8]) -> Option<(Vec<(usize, u16)>, usize)> {
    if word(page, PAGE_TYPE_AT) != PAGE_TYPE_DATA {
        return None;
    }
    // The VM's count includes deleted slots, but excludes the free-space
    // word directly before them. E.g. CHART page 13 has four starts (16,
    // 1093, 2174, 3260), then the record area ends at 4086, not 4088.
    let count = usize::from(word(page, 14));
    let table_at = page.len().checked_sub((count + 1) * 2)?;
    if table_at < PAGE_HEADER_LEN {
        return None;
    }
    let end = usize::from(word(page, table_at));
    if !(PAGE_HEADER_LEN..=table_at).contains(&end) {
        return None;
    }
    let mut slots = Vec::new();
    for (slot, &start) in (0u16..).zip(page[table_at + 2..].as_chunks::<2>().0.iter().rev()) {
        let start = u16::from_le_bytes(start);
        if start == FREE_SLOT {
            continue;
        }
        let start = usize::from(start);
        if !(PAGE_HEADER_LEN..end).contains(&start) {
            return None;
        }
        slots.push((start, slot));
    }
    slots.sort_unstable();
    if slots.windows(2).any(|pair| pair[0].0 == pair[1].0) {
        return None;
    }
    Some((slots, end))
}

/// A diagnostic can keep a page's readable records; restore checks the losses.
fn page_records(page: &[u8], journal: bool) -> Option<(Vec<Record>, usize)> {
    let (slots, end) = slot_offsets(page)?;
    let mut records = Vec::with_capacity(slots.len());
    let mut bad = 0;
    for (i, &(start, _)) in slots.iter().enumerate() {
        let end = slots.get(i + 1).map_or(end, |next| next.0);
        match parse_record(&page[start..end], journal) {
            Ok(record) => {
                if record.truncated {
                    bad += 1;
                }
                records.push(record);
            }
            Err(_) => bad += 1,
        }
    }
    Some((records, bad))
}

fn record_key(record: &[u8]) -> Result<&[u8], PtbError> {
    if record.len() < 8 {
        return Err(PtbError::BadPage("short record header"));
    }
    let key_len = usize::from(word(record, 6));
    record
        .get(8..8 + key_len)
        .ok_or(PtbError::BadPage("key runs past its record"))
}

fn parse_record(record: &[u8], journal: bool) -> Result<Record, PtbError> {
    let key = record_key(record)?;
    let mut rest = &record[8 + key.len()..];
    let mut fields = Vec::new();
    while rest.len() >= 5 {
        let Some((field, next)) = field_extent(rest) else {
            break;
        };
        fields.push(Field {
            tag: word(field, 0),
            flags: field[2],
            data: field[5..].to_vec(),
        });
        rest = next;
    }
    // A record whose last bytes are all alike ends in a run with no literal
    // after it, which is not a damaged entry.
    if let (true, &[low, high, fill]) = (journal, rest) {
        fields.push(Field {
            tag: u16::from_le_bytes([low, high]),
            flags: fill,
            data: Vec::new(),
        });
        rest = &[];
    }
    Ok(Record {
        number: word(record, 0),
        flags: word(record, 2),
        key_id: word(record, 4),
        key: key.to_vec(),
        fields,
        truncated: rest.len() >= 5 || (journal && rest.iter().any(|&byte| byte != 0)),
    })
}

fn field_extent(rest: &[u8]) -> Option<(&[u8], &[u8])> {
    rest.split_at_checked(5 + usize::from(word(rest, 3)))
}

fn record_end(record: &[u8]) -> Option<usize> {
    let mut rest = &record[8 + record_key(record).ok()?.len()..];
    while rest.len() >= 5 {
        rest = field_extent(rest)?.1;
    }
    Some(record.len() - rest.len())
}

/// One chart-of-accounts row, as far as the proven tag map allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupAccount {
    pub number: String,
    pub description: String,
    /// The reference's own account-type number, as its chart export prints it.
    pub kind: u16,
}

/// Entry codes proven for `CHART.DAT` by hexdump against the synthetic backup.
///
/// Page 13 offset 16 reads key `"1010"`, then `0e 00 | 00 | 0c 00 |
/// "Cash on Hand"` — code 14, no flags, 12 bytes. An account whose type is not
/// zero uses code 12 with the type as a leading u16: `0c 00 | 00 | 15 00 |
/// 01 00 | "Accounts Receivable"` is type 1. Both were checked against the
/// reference's own chart export, 47 of 53 rows matching exactly.
const CHART_NUMBER_TAG: u16 = 2;
const CHART_DESCRIPTION_ENTRY: u16 = 14;
const CHART_TYPED_ENTRY: u16 = 12;

/// The chart's number index: a page whose type word says it is keyed by the
/// account number, so its entries run in number order and each one carries the
/// id the ledger rows use.
const CHART_NUMBER_INDEX: u16 = 0x8000;
/// Where the entries start in an index page, and how far apart they sit.
const INDEX_HEADER_LEN: usize = 0x12;
const INDEX_ENTRY_LEN: usize = 24;
/// The id sits four bytes from the end of the entry's own payload.
const INDEX_ID_AT: usize = 16;
/// Every id in the fixture's chart reads as this plus the id: account 1010
/// carries 0x700 (id 1) and 3920 carries 0x732 (id 51).
const INDEX_ID_BIAS: u32 = 0x6ff;

const JOURNAL_HEADERS: &str = "JRNLHDR.DAT";
const JOURNAL_ROWS: &str = "JRNLROW.DAT";

/// Record lengths and field offsets of `JrnlHdr` and `JrnlRow`, as
/// `spec/schema.json` lists them.
const HEADER_LEN: usize = 6207;
const HEADER_REFERENCE_AT: usize = 82;
const HEADER_REFERENCE_LEN: usize = 21;
const ROW_LEN: usize = 461;
const ROW_TRANSACTION_AT: usize = 4;
const ROW_AMOUNT_AT: usize = 53;
const ROW_DESCRIPTION_AT: usize = 139;
const ROW_DESCRIPTION_LEN: usize = 161;

#[derive(Default)]
struct TransactionRows {
    lines: Vec<String>,
    rows: Vec<BackupRow>,
    unreadable_amount: bool,
}

impl Ptb {
    fn journal_table(&self, name: &'static str) -> Result<Option<Dat<'_>>, PtbError> {
        let Some(raw) = self.member(name) else {
            return Ok(None);
        };
        let bad = || PtbError::MalformedJournal(name);
        let dat = Dat::parse(name, raw).map_err(|_| bad())?;
        // The unposted VM backup has both tables, with zero records and only
        // metadata pages. Missing members are not an observed unposted shape.
        // Fewer records than the file counts means some went missing.
        let recorded = u64::from(dword(live_header(raw, dat.page_size), RECORD_COUNT_AT));
        if !raw.len().is_multiple_of(dat.page_size)
            || dat.pages < 2
            || raw[..4] != [0x46, 0x43, 0, 0]
            || word(raw, PAGE_TYPE_AT) == PAGE_TYPE_DATA
            || dat.invalid_pages != 0
            || dat.bad_records != 0
            || (dat.records.len() as u64) < recorded
            || (dat.records.is_empty()
                && !raw
                    .chunks_exact(dat.page_size)
                    .skip(1)
                    .any(|page| matches!(word(page, PAGE_TYPE_AT), 0x8000..=0x8015)))
        {
            return Err(bad());
        }
        Ok(Some(dat))
    }

    /// The whole backup, or an error saying why it cannot become a company.
    ///
    /// Fails closed: a chart that yields nothing, or journals that name
    /// transactions but carry no figure, are refused rather than imported with
    /// zeroes in place of the money. So is a header the file holds no row for,
    /// and a row posting to an account the chart did not yield.
    pub fn read_company(&self) -> Result<BackupCompany, PtbError> {
        let accounts = self.accounts()?;
        if accounts.is_empty() {
            return Err(PtbError::EmptyChart);
        }
        let journals = self.journals()?;
        if let Some(journal) = journals
            .iter()
            .find(|j| j.rows.is_empty() && !j.figure_absent)
        {
            return Err(PtbError::MissingAmounts(journal.reference.clone()));
        }
        // A document with no ledger line can be left out while the rest of the
        // file carries figures; a file where none of them does is a backup this
        // build cannot read at all, and says so.
        if !journals.is_empty() && journals.iter().all(|j| j.rows.is_empty()) {
            return Err(PtbError::NoFigures);
        }
        let known: HashSet<&str> = accounts.iter().map(|a| a.number.as_str()).collect();
        if let Some(number) = journals
            .iter()
            .flat_map(|j| &j.rows)
            .filter_map(|row| row.account.as_deref())
            .find(|number| !known.contains(number))
        {
            return Err(PtbError::UnknownAccount(number.to_string()));
        }
        let parties = self.parties()?;
        Ok(BackupCompany {
            accounts,
            journals,
            parties,
        })
    }

    /// General-ledger rows with their figures, from `JRNLROW.DAT`.
    ///
    /// Proven on a backup taken after one posting: the only new bytes in that
    /// file were the two rows of the journal, each entry `0x0010` reading
    /// `43 21 09 00 00 00 0f` and its credit twin ending `0d`, which is 4321.09
    /// either side. Summing every row this way reproduces the reference's own
    /// trial balance to the cent.
    ///
    /// Diagnostic view only: readable amounts, whether or not the complete
    /// journals can be restored. Account IDs absent from the chart stay unset,
    /// and a row of zero moves no money, so it is not a ledger line.
    pub fn journal_rows(&self) -> Result<Vec<BackupRow>, PtbError> {
        if self.member(JOURNAL_ROWS).is_none() {
            return Ok(Vec::new());
        }
        let dat = self.table(JOURNAL_ROWS)?;
        let by_id = self.row_account_numbers();
        Ok(dat
            .records
            .iter()
            .filter_map(|record| {
                let ids = row_ids(record)?;
                let amount = row_amount(record).filter(|&(cents, _)| cents != 0)?;
                Some(backup_row(
                    ids,
                    amount,
                    row_description(record).unwrap_or_default(),
                    &by_id,
                ))
            })
            .collect())
    }

    fn row_account_numbers(&self) -> BTreeMap<u16, String> {
        self.table("CHART.DAT")
            .map(|chart| chart.account_numbers())
            .unwrap_or_default()
    }

    /// Customers and vendors named by the backup's address records.
    ///
    /// Only records whose key starts with a known kind byte and whose name
    /// entry reads as text are returned, and a party appears once.
    pub fn parties(&self) -> Result<Vec<BackupParty>, PtbError> {
        let Ok(dat) = self.table("ADDRESS.DAT") else {
            return Ok(Vec::new());
        };
        let mut out: Vec<BackupParty> = Vec::new();
        for record in &dat.records {
            let Some(&kind) = record.key.first() else {
                continue;
            };
            let customer = match kind {
                CUSTOMER_KIND => true,
                VENDOR_KIND => false,
                _ => continue,
            };
            let entry = if customer {
                CUSTOMER_NAME_ENTRY
            } else {
                VENDOR_NAME_ENTRY
            };
            let Some(name) = record.field(entry).map(|f| trim_text(&f.data)) else {
                continue;
            };
            if !looks_like_text(&name) || name.len() < 2 {
                continue;
            }
            // A stale copy of an address record carries the reference's own
            // mangled name: two names overlapped in one fixed-width field, so
            // the first word appears twice ("Synthetic CSynthetic CustomeuStomer
            // One"). Such a copy is dropped, which leaves the intact one. The
            // ceiling is a real name that repeats its own first word, which the
            // reference's field width makes improbable.
            let first_word = name.split_whitespace().next().unwrap_or("");
            let repeated = !first_word.is_empty() && name[first_word.len()..].contains(first_word);
            if repeated {
                continue;
            }
            if !out.iter().any(|p| p.customer == customer && p.name == name) {
                out.push(BackupParty { name, customer });
            }
        }
        Ok(out)
    }

    /// Journal headers: date and reference, nothing invented.
    ///
    /// The date sits at byte 15 of the record and the reference at byte 82.
    /// Both are checked against the golden journal report in
    /// `spec/compat/expected.json`. A header the file holds no row for comes
    /// back with no lines and no rows; [`Ptb::read_company`] refuses it.
    pub fn journals(&self) -> Result<Vec<BackupJournal>, PtbError> {
        let headers = self.journal_table(JOURNAL_HEADERS)?;
        let rows = self.journal_table(JOURNAL_ROWS)?;
        self.join_journals(headers, rows, true)
    }

    /// Best-effort grouping for comparisons, not evidence a restore is safe.
    pub fn diagnostic_journals(&self) -> Vec<BackupJournal> {
        self.join_journals(
            self.table(JOURNAL_HEADERS).ok(),
            self.table(JOURNAL_ROWS).ok(),
            false,
        )
        .expect("diagnostic grouping cannot refuse")
    }

    fn join_journals(
        &self,
        headers: Option<Dat<'_>>,
        rows: Option<Dat<'_>>,
        strict: bool,
    ) -> Result<Vec<BackupJournal>, PtbError> {
        let headers_missing = headers.is_none();
        let rows_missing = rows.is_none();
        let mut grouped: HashMap<u32, TransactionRows> = HashMap::new();
        if let Some(rows) = rows.filter(|dat| !dat.records.is_empty()) {
            let by_id = self.row_account_numbers();
            for record in rows.records {
                let Some(ids) = row_ids(&record) else {
                    if strict {
                        return Err(PtbError::MalformedJournal(JOURNAL_ROWS));
                    }
                    continue;
                };
                let group = grouped.entry(ids.1).or_default();
                let line = row_description(&record);
                match row_amount(&record) {
                    // A row of zero is a note on the document, not a posting.
                    Some((0, _)) => {}
                    Some(amount) => group.rows.push(backup_row(
                        ids,
                        amount,
                        line.clone().unwrap_or_default(),
                        &by_id,
                    )),
                    // The VM's amountless rows are described subledger notes,
                    // not damaged amounts or general-ledger records.
                    None if record.size() == ROW_LEN
                        || record.field(ROW_AMOUNT_ENTRY).is_some()
                        || record.key.len() != SUBLEDGER_ROW_KEY_LEN
                        || !record.fields.iter().any(|field| {
                            field.tag == ROW_NOTE_ENTRY && field.data.as_slice() == [0x0f]
                        })
                        || line.is_none() =>
                    {
                        group.unreadable_amount = true;
                    }
                    None => {}
                }
                group.lines.extend(line);
            }
        }
        let mut journals = Vec::new();
        let mut owners = HashSet::new();
        for record in headers.into_iter().flat_map(|dat| dat.records) {
            let image = (record.size() == HEADER_LEN).then(|| record.window::<39>(0));
            let key = image.as_ref().map_or(record.key.as_slice(), |i| &i[..]);
            let date = key.get(15..19).and_then(packed_date);
            let (Some(date), Some(transaction)) = (date, header_transaction(key)) else {
                if strict {
                    return Err(PtbError::InvalidHeaderKey);
                }
                continue;
            };
            if !owners.insert(transaction) {
                if strict {
                    return Err(PtbError::AmbiguousHeader);
                }
                continue;
            }
            let reference = reference_of(&record).unwrap_or_default();
            let TransactionRows {
                lines,
                rows,
                unreadable_amount,
            } = grouped.remove(&transaction).unwrap_or_default();
            if strict && unreadable_amount && (!rows.is_empty() || lines.is_empty()) {
                return Err(PtbError::MissingAmounts(reference));
            }
            let figure_absent = rows.is_empty() && !lines.is_empty() && !unreadable_amount;
            journals.push(BackupJournal {
                date,
                reference,
                lines,
                rows,
                figure_absent,
            });
        }
        if strict {
            if !grouped.is_empty() {
                return Err(PtbError::OrphanJournalRows);
            }
            if headers_missing {
                return Err(PtbError::MissingJournal(JOURNAL_HEADERS));
            }
            if rows_missing {
                return Err(PtbError::MissingJournal(JOURNAL_ROWS));
            }
        }
        Ok(journals)
    }

    /// Accounts in the backup's chart, in record order.
    pub fn accounts(&self) -> Result<Vec<BackupAccount>, PtbError> {
        // A backup with no chart member holds no chart, which the caller
        // reports as an empty chart rather than a broken file.
        let Ok(dat) = self.table("CHART.DAT") else {
            return Ok(Vec::new());
        };
        Ok(dat
            .records
            .iter()
            .filter_map(|r| {
                // The number is the record key on this table; a tag-2 field
                // carries it only in the older files, so prefer whichever of
                // the two actually reads as an account number.
                let key = r.key_text().filter(|k| looks_like_account_number(k));
                let number = match key.or_else(|| r.text(CHART_NUMBER_TAG)) {
                    Some(n) => n,
                    None => return None,
                };
                let (kind, description) = chart_name(r)?;
                if !looks_like_account_number(&number) || !looks_like_text(&description) {
                    return None;
                }
                Some(BackupAccount {
                    number,
                    description,
                    kind,
                })
            })
            .collect())
    }
}

/// The transaction number a journal header belongs to.
///
/// A header key is: two bytes of page business, the length word, four bytes of
/// kind business, the header kind, the account's own number, the packed date,
/// a sixteen-byte guid, and then the transaction number. General journals write
/// it in one byte, documents write it in four (`0d 00 00 00` for the bill the
/// reference numbers 13), so it is read as a little-endian number of whatever
/// length is there rather than by a fixed width.
fn header_transaction(key: &[u8]) -> Option<u32> {
    const TAIL_AT: usize = 15 + 4 + 16;
    let tail = key.get(TAIL_AT..)?;
    if tail.is_empty() {
        return None;
    }
    let mut buf = [0u8; 4];
    let n = tail.len().min(4);
    buf[..n].copy_from_slice(&tail[..n]);
    let transaction = u32::from_le_bytes(buf);
    (1..999_999).contains(&transaction).then_some(transaction)
}

/// Name and type of a chart record. The type is a leading u16 in the typed
/// entry and zero when the entry carries the name alone.
fn chart_name(record: &Record) -> Option<(u16, String)> {
    let typed = record.field(CHART_TYPED_ENTRY).map(|f| &f.data);
    let plain = record.field(CHART_DESCRIPTION_ENTRY).map(|f| &f.data);
    match (typed, plain) {
        (Some(data), _) if data.len() >= 2 => {
            let kind = u16::from_le_bytes([data[0], data[1]]);
            Some((kind, trim_text(&data[2..])))
        }
        (_, Some(data)) => Some((0, trim_text(data))),
        _ => None,
    }
}

fn trim_text(data: &[u8]) -> String {
    // A text field runs to its first NUL and is space-padded after that; a
    // 31-character account name shares its entry with other bytes, so stopping
    // at the NUL is what keeps the tail out of the name.
    let end = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    String::from_utf8_lossy(&data[..end]).trim_end().to_string()
}

/// One journal header with the rows the file holds for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupJournal {
    /// The entry date, as `YYYY-MM-DD`.
    pub date: String,
    pub reference: String,
    /// Row descriptions in file order.
    pub lines: Vec<String>,
    /// The same rows with their account and figure, when the file carries them.
    /// A backup whose rows hold no amount leaves this empty rather than filled
    /// with zeroes.
    pub rows: Vec<BackupRow>,
    /// True when the transaction has no row record holding any amount at all,
    /// so the file itself carries no ledger line for it. A saved document looks
    /// like this; a figure the reader failed on does not.
    pub figure_absent: bool,
}

impl BackupJournal {
    /// Debit and credit totals in cents, from the rows that carry a figure.
    pub fn totals(&self) -> (i64, i64) {
        let mut debit = 0;
        let mut credit = 0;
        for row in &self.rows {
            if row.credit {
                credit += row.cents;
            } else {
                debit += row.cents;
            }
        }
        (debit, credit)
    }
}

/// One general-ledger journal row with its figure attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRow {
    /// The transaction number the row belongs to.
    pub transaction: u32,
    /// The id that selects the row's account, and the account it names when
    /// the chart's number index holds that id. A row whose id the chart does
    /// not list keeps `None` and stays unattached rather than guessed.
    pub account_id: u32,
    pub account: Option<String>,
    /// The amount in cents, always positive; [`Self::credit`] says the side.
    pub cents: i64,
    pub credit: bool,
    pub description: String,
}

// ponytail: the entry and key constants below read records that are not a whole
// `JrnlRow`, which the reference never writes; only hand-built tables hold
// them. An entry code there is really a run length, so it fits amounts from
// 100.00 to 9999.99 and transactions below 256 alone. Drop this reading once
// those tables are built at full length.
/// A general-ledger row's amount sits in entry `0x0010` as packed binary coded
/// decimal, two digits a byte, twelve digits, scaled by 10^8: the twelve-digit
/// integer divided by 10^6 is the amount in cents.
///
/// The side of the entry is a byte holding a nibble above nine, which no BCD
/// digit can: `0x0f` for a debit and `0x0d` for a credit. It is the last byte of
/// entry `0x0010` when that entry carries it, and otherwise the whole of entry
/// `0x0005` after the amount, optionally behind a ten-byte document link with
/// the same tag. The reference trims trailing zero bytes off shorter amounts
/// and writes the side on its own there.
const ROW_AMOUNT_ENTRY: u16 = 0x0010;
const ROW_SIDE_ENTRY: u16 = 0x0005;
const ROW_DOCUMENT_LINK_LEN: usize = 10;
const SIDE_DEBIT: u8 = 0x0f;
const SIDE_CREDIT: u8 = 0x0d;

/// A ledger row's key starts with the account byte and then the transaction
/// number. Nine-byte keys are general-ledger rows; five-byte keys are the
/// subledger rows of a purchase, a sale or a payment.
///
/// Both carry their figure in entry `0x0010`, proved by posting a bill of
/// 777.77 in the reference: the new five-byte row read `07 77 77 00 00 00 0d`
/// and its general-ledger twin `07 77 77 00 00 00 0f`. The twelve digits are
/// written left to right and trailing zero *bytes* are dropped, so a figure
/// arrives as one, four or six bytes: `50` is 5000.00, `0125` is 1250.00 and
/// `0125000000000f` is 1250.00 again with the side byte still on it. Reading a
/// short entry as a small number instead would put 50.00 where the reference
/// puts 5000.00, so `0x0010` is always padded on the right, never on the left.
const GL_ROW_KEY_LEN: usize = 9;
const SUBLEDGER_ROW_KEY_LEN: usize = 5;
const ROW_DESCRIPTION_ENTRY: u16 = 0x0b;
// All figureless subledger notes in the VM carry this entry; its posted
// subledger rows do not. A missing amount alone does not prove a note.
const ROW_NOTE_ENTRY: u16 = 0x16;

/// The account id and transaction number a row carries.
fn row_ids(record: &Record) -> Option<(u32, u32)> {
    let (account, transaction) = if record.size() == ROW_LEN {
        (
            u32::from_le_bytes(record.window(0)),
            u32::from_le_bytes(record.window(ROW_TRANSACTION_AT)),
        )
    } else if matches!(record.key.len(), GL_ROW_KEY_LEN | SUBLEDGER_ROW_KEY_LEN) {
        (
            u32::from(record.key[0]),
            u32::from_be_bytes(record.key[1..5].try_into().ok()?),
        )
    } else {
        return None;
    };
    (1..999_999)
        .contains(&transaction)
        .then_some((account, transaction))
}

fn row_description(record: &Record) -> Option<String> {
    if record.size() == ROW_LEN {
        let text = trim_text(&record.window::<ROW_DESCRIPTION_LEN>(ROW_DESCRIPTION_AT));
        return (!text.is_empty()).then_some(text);
    }
    // One-byte copies of entry 0x0b are filler, not descriptions.
    record
        .fields
        .iter()
        .filter(|f| f.tag == ROW_DESCRIPTION_ENTRY)
        .find_map(|f| f.data.get(3..))
        .map(trim_text)
        .filter(|text| looks_like_text(text))
}

fn backup_row(
    (account_id, transaction): (u32, u32),
    (cents, credit): (i64, bool),
    description: String,
    by_id: &BTreeMap<u16, String>,
) -> BackupRow {
    BackupRow {
        transaction,
        account_id,
        account: u16::try_from(account_id)
            .ok()
            .and_then(|id| by_id.get(&id))
            .cloned(),
        cents,
        credit,
        description,
    }
}

/// The side byte, if this byte cannot be a BCD digit.
fn side_byte(byte: u8) -> Option<bool> {
    match byte {
        SIDE_DEBIT => Some(false),
        SIDE_CREDIT => Some(true),
        _ => None,
    }
}

/// Packed decimal, two digits a byte; `None` when a nibble is not a digit.
fn bcd(bytes: impl IntoIterator<Item = u8>) -> Option<i64> {
    bytes.into_iter().try_fold(0, |value, byte| {
        let (high, low) = (byte >> 4, byte & 0x0f);
        (high <= 9 && low <= 9).then(|| 100 * value + i64::from(10 * high + low))
    })
}

/// A whole amount field: 23 packed digits, nine of them decimals, and the side
/// in the last nibble. A fraction of a cent is refused. So is ten thousand
/// million or more, which keeps every sum of a bounded file inside an `i64`.
fn packed_amount(field: [u8; 12]) -> Option<(i64, bool)> {
    let credit = side_byte(field[11])?;
    if field[..2] != [0; 2] || field[8..11] != [0; 3] {
        return None;
    }
    Some((bcd(field[2..8].iter().copied())?, credit))
}

/// Amount and side of one row, or `None` when the bytes are not the proven
/// shape. Refusing beats guessing: a wrong figure would be indistinguishable
/// from a right one downstream.
fn row_amount(record: &Record) -> Option<(i64, bool)> {
    if record.size() == ROW_LEN {
        return packed_amount(record.window(ROW_AMOUNT_AT));
    }
    if !matches!(record.key.len(), GL_ROW_KEY_LEN | SUBLEDGER_ROW_KEY_LEN) {
        return None;
    }
    let mut amounts = record
        .fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.tag == ROW_AMOUNT_ENTRY);
    let (index, field) = amounts.next()?;
    let amount = field.data.as_slice();
    if amounts.next().is_some() {
        return None;
    }
    if amount.is_empty() || amount.len() > 6 + 1 {
        return None;
    }
    let (digits, side) = match side_byte(*amount.last()?) {
        // A lone side byte means the amount is zero, which the reference does
        // not write as a figure; leave it to the caller's judgement.
        Some(_) if amount.len() == 1 => return None,
        Some(credit) => (&amount[..amount.len() - 1], credit),
        None => {
            // Skip only the known link shape. Later 0x0005 entries can carry
            // signs for unrelated figures, so do not look past other fields.
            let field = record.fields[index + 1..].iter().find(|field| {
                field.tag != ROW_SIDE_ENTRY || field.data.len() != ROW_DOCUMENT_LINK_LEN
            })?;
            match (field.tag, field.data.as_slice()) {
                (ROW_SIDE_ENTRY, &[byte]) => (amount, side_byte(byte)?),
                _ => return None,
            }
        }
    };
    if digits.len() > 6 {
        return None;
    }
    // The first six decimal digits are cents; any later digits must be zero.
    let cents = bcd((0..3).map(|i| digits.get(i).copied().unwrap_or(0)))?;
    if digits
        .get(3..)
        .is_some_and(|rest| rest.iter().any(|&b| b != 0))
    {
        return None;
    }
    Some((cents, side))
}

/// The document reference on a journal header, or `None` when it has none.
///
/// A whole header holds it at a fixed offset. In a hand-built one it follows a
/// length byte in one of [`REFERENCE_ENTRIES`], or the amount and side byte:
/// `07 77 77 00 00 00 0d` and then `PROBE777`.
fn reference_of(record: &Record) -> Option<String> {
    if record.size() == HEADER_LEN {
        return Some(trim_text(
            &record.window::<HEADER_REFERENCE_LEN>(HEADER_REFERENCE_AT),
        ));
    }
    let carried = REFERENCE_ENTRIES
        .iter()
        .filter_map(|&code| record.field(code).map(|f| &f.data))
        // Entry `0x0005` holds an amount and a side on the documents written
        // now, and read as text its last six bytes come out as "T2"; only the
        // length-prefixed form is a reference.
        .filter(|data| !is_money_entry(data))
        .filter_map(|data| data.get(1..));
    let with_amount = [ROW_AMOUNT_ENTRY, 0x0006]
        .iter()
        .filter_map(|&code| record.field(code).map(|f| &f.data))
        .filter_map(|data| data.get(7..));
    carried.chain(with_amount).find_map(|data| {
        let end = data
            .iter()
            .position(|b| !(0x20..0x7f).contains(b))
            .unwrap_or(data.len());
        let text = trim_text(&data[..end]);
        (looks_like_text(&text) && !text.is_empty()).then_some(text)
    })
}

/// Entry codes that carry a document reference. The value starts with a length
/// byte (`0x0f` in every fixture record) and then the text itself.
const REFERENCE_ENTRIES: [u16; 3] = [0x2d, 0x05, 0x0c];

/// A packed date: `(year << 16) | (month << 8) | day`.
fn packed_date(bytes: &[u8]) -> Option<String> {
    let b: [u8; 4] = bytes.get(..4)?.try_into().ok()?;
    let raw = u32::from_le_bytes(b);
    let (year, month, day) = (raw >> 16, (raw >> 8) & 0xff, raw & 0xff);
    let max_day = match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return None,
    };
    if !(1900..=2200).contains(&year) || !(1..=max_day).contains(&day) {
        return None;
    }
    Some(format!("{year:04}-{month:02}-{day:02}"))
}

/// One party from a backup, as its address record states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupParty {
    pub name: String,
    pub customer: bool,
}

/// Party names live in `ADDRESS.DAT`, one record per address, keyed by a kind
/// byte (`0x01` vendor, `0x02` customer). A vendor's name is entry `0x0e`, a
/// customer's `0x20`; the fixture's stale copies carry the reference's own
/// over-long concatenation, which the caller sees as the name it was given.
const VENDOR_NAME_ENTRY: u16 = 0x0e;
const CUSTOMER_NAME_ENTRY: u16 = 0x20;
const VENDOR_KIND: u8 = 0x01;
const CUSTOMER_KIND: u8 = 0x02;

/// A money entry: the only amount encoding the fixture proves is plain ASCII,
/// as the receipt header's `"1000.00"`. Nothing else is treated as money.
/// Whether an entry is a whole row or header amount: six digits and a side.
fn is_money_entry(data: &[u8]) -> bool {
    data.len() == 7 && side_byte(data[6]).is_some()
}

/// What a backup proved it holds, before anything is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupCompany {
    pub accounts: Vec<BackupAccount>,
    pub journals: Vec<BackupJournal>,
    pub parties: Vec<BackupParty>,
}

impl BackupCompany {
    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty() && self.journals.is_empty()
    }
}

/// A chart account number: digits, dashes and dots only, at least two digits.
fn looks_like_account_number(s: &str) -> bool {
    let digits = s.chars().filter(char::is_ascii_digit).count();
    digits >= 2
        && s.len() <= 20
        && s.chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '.' || c == ' ')
}

/// Printable text, so a binary blob is never reported as a description.
fn looks_like_text(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && s.chars()
            .all(|c| c.is_ascii_graphic() || c == ' ' || !c.is_ascii())
}

/// Summary of one table, for the inspect report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSummary {
    pub name: String,
    pub page_size: usize,
    pub pages: usize,
    pub data_pages: usize,
    pub duplicates: usize,
    pub records: usize,
    pub skipped_pages: usize,
    pub bad_records: usize,
}

impl Ptb {
    /// Counts only: no field value ever leaves this summary.
    pub fn summary(&self) -> Vec<TableSummary> {
        self.tables()
            .into_iter()
            .filter_map(|name| {
                let dat = self.table(name).ok()?;
                Some(TableSummary {
                    name: dat.name,
                    page_size: dat.page_size,
                    pages: dat.pages,
                    data_pages: dat.data_pages,
                    duplicates: dat.duplicate_records,
                    records: dat.records.len(),
                    skipped_pages: dat.skipped_pages,
                    bad_records: dat.bad_records,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal `.DAT` builder: page 0 is the file header (as in the real
    /// files), the records go on page 1.
    fn synthetic_dat(page_size: usize, records: &[Vec<(u16, &[u8])>]) -> Vec<u8> {
        let mut file = vec![0u8; page_size * 2];
        file[0..2].copy_from_slice(&FILE_MAGIC);
        file[PAGE_SIZE_AT] = (page_size & 0xff) as u8;
        file[PAGE_SIZE_AT + 1] = (page_size >> 8) as u8;
        let base = page_size;
        file[base + PAGE_TYPE_AT..base + PAGE_TYPE_AT + 2]
            .copy_from_slice(&PAGE_TYPE_DATA.to_le_bytes());
        file[base + 8..base + 14].copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        let count = records.len();
        let table_at = base + page_size - count * 2;
        let mut at = base + PAGE_HEADER_LEN;
        for (i, fields) in records.iter().enumerate() {
            let offset = at - base;
            let slot = base + page_size - (i + 1) * 2;
            file[slot] = (offset & 0xff) as u8;
            file[slot + 1] = (offset >> 8) as u8;
            let number = (i + 1) as u16;
            file[at..at + 2].copy_from_slice(&number.to_le_bytes());
            file[at + 2..at + 4].copy_from_slice(&0u16.to_le_bytes());
            file[at + 4..at + 6].copy_from_slice(&0u16.to_le_bytes());
            file[at + 6..at + 8].copy_from_slice(&0u16.to_le_bytes());
            at += 8;
            for (tag, data) in fields {
                file[at..at + 2].copy_from_slice(&tag.to_le_bytes());
                file[at + 2] = 0;
                file[at + 3..at + 5].copy_from_slice(&(data.len() as u16).to_le_bytes());
                file[at + 5..at + 5 + data.len()].copy_from_slice(data);
                at += 5 + data.len();
            }
        }
        file[base + 14..base + 16].copy_from_slice(&(count as u16).to_le_bytes());
        file[table_at - 2..table_at].copy_from_slice(&((at - base) as u16).to_le_bytes());
        file
    }

    #[test]
    fn a_page_of_records_decodes_with_its_fields() {
        let dat = synthetic_dat(
            512,
            &[
                vec![(2, b"1000".as_slice()), (10, b"Cash".as_slice())],
                vec![(2, b"1100".as_slice()), (10, b"Bank".as_slice())],
            ],
        );
        let table = Dat::parse("CHART.DAT", &dat).unwrap();
        assert_eq!(table.page_size, 512);
        assert_eq!(table.records.len(), 2);
        assert_eq!(table.records[0].text(2).unwrap(), "1000");
        assert_eq!(table.records[1].text(10).unwrap(), "Bank");
        assert_eq!(table.records[0].number, 1);
    }

    #[test]
    fn the_page_size_comes_from_the_file_header() {
        // 3072 and 1536 are real: the fixture's customer file and company file
        // use them, and neither is a power of two.
        for size in [1024usize, 1536, 2048, 3072, 4096] {
            let dat = synthetic_dat(size, &[vec![(2, b"x".as_slice())]]);
            let table = Dat::parse("CHART.DAT", &dat).unwrap();
            assert_eq!(table.page_size, size);
        }
    }

    #[test]
    fn a_bad_magic_is_refused() {
        let mut dat = synthetic_dat(512, &[vec![(2, b"x".as_slice())]]);
        dat[0] = 0;
        assert!(matches!(
            Dat::parse("CHART.DAT", &dat),
            Err(PtbError::BadFile(_))
        ));
    }

    #[test]
    fn an_impossible_page_size_is_refused() {
        let mut dat = synthetic_dat(512, &[vec![(2, b"x".as_slice())]]);
        dat[PAGE_SIZE_AT] = 0x34;
        dat[PAGE_SIZE_AT + 1] = 0x12; // 0x1234, not a power of two
        assert!(matches!(
            Dat::parse("CHART.DAT", &dat),
            Err(PtbError::UnknownPageSize(_))
        ));
    }

    #[test]
    fn a_field_running_past_its_record_is_marked_not_guessed() {
        let mut dat = synthetic_dat(512, &[vec![(2, b"abcd".as_slice())]]);
        let at = 512 + PAGE_HEADER_LEN + 8 + 3; // the field's length word
        dat[at] = 0xff;
        dat[at + 1] = 0xff;
        // The fields before the broken entry are kept, the record is marked
        // truncated, and the page still counts as read so one bad record
        // cannot hide its neighbours. Nothing past the break is guessed at.
        let table = Dat::parse("CHART.DAT", &dat).unwrap();
        assert_eq!(table.records.len(), 1);
        assert!(table.records[0].truncated);
        assert!(table.records[0].fields.is_empty());
        assert_eq!(table.bad_records, 1);
        assert_eq!(table.data_pages, 1);
    }

    /// One record whose account number sits in the key, exactly as the
    /// synthetic backup writes it (`CHART.DAT` page 13 offset 16).
    fn dat_with_key(key: &[u8], fields: &[(u16, &[u8])]) -> Vec<u8> {
        let page_size = 512;
        let mut file = vec![0u8; page_size * 2];
        file[0..2].copy_from_slice(&FILE_MAGIC);
        file[PAGE_SIZE_AT] = (page_size & 0xff) as u8;
        file[PAGE_SIZE_AT + 1] = (page_size >> 8) as u8;
        let base = page_size;
        file[base + PAGE_TYPE_AT..base + PAGE_TYPE_AT + 2]
            .copy_from_slice(&PAGE_TYPE_DATA.to_le_bytes());
        file[base + 8..base + 14].copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        let at = base + PAGE_HEADER_LEN;
        file[base + page_size - 2..base + page_size].copy_from_slice(&16u16.to_le_bytes());
        file[base + 14..base + 16].copy_from_slice(&1u16.to_le_bytes());
        file[at..at + 2].copy_from_slice(&22u16.to_le_bytes());
        file[at + 2..at + 4].copy_from_slice(&0u16.to_le_bytes());
        file[at + 4..at + 6].copy_from_slice(&1u16.to_le_bytes());
        file[at + 6..at + 8].copy_from_slice(&(key.len() as u16).to_le_bytes());
        let mut p = at + 8;
        file[p..p + key.len()].copy_from_slice(key);
        p += key.len();
        for (tag, data) in fields {
            file[p..p + 2].copy_from_slice(&tag.to_le_bytes());
            file[p + 2] = 0;
            file[p + 3..p + 5].copy_from_slice(&(data.len() as u16).to_le_bytes());
            file[p + 5..p + 5 + data.len()].copy_from_slice(data);
            p += 5 + data.len();
        }
        file[base + page_size - 4..base + page_size - 2]
            .copy_from_slice(&((p - base) as u16).to_le_bytes());
        file
    }

    #[test]
    fn an_account_number_may_live_in_the_record_key() {
        let dat = dat_with_key(b"1010", &[(CHART_DESCRIPTION_ENTRY, b"Cash on Hand")]);
        let parsed = Dat::parse("CHART.DAT", &dat).expect("parses");
        assert_eq!(parsed.records.len(), 1);
        assert_eq!(parsed.records[0].key_text().as_deref(), Some("1010"));
        assert_eq!(
            parsed.records[0].text(CHART_DESCRIPTION_ENTRY).as_deref(),
            Some("Cash on Hand")
        );
    }

    #[test]
    fn a_page_without_a_slot_table_is_skipped_not_guessed() {
        let mut dat = synthetic_dat(512, &[vec![(2, b"x".as_slice())]]);
        dat.extend_from_slice(&[0; 512]);
        dat[1028..1030].copy_from_slice(&PAGE_TYPE_DATA.to_le_bytes());
        let table = Dat::parse("CHART.DAT", &dat).unwrap();
        assert_eq!(table.records.len(), 1);
        assert_eq!(
            table.skipped_pages, 2,
            "skip both the header and broken page"
        );
    }

    #[test]
    fn headers_and_keys_cannot_cross_the_next_record_or_the_full_slot_table() {
        let dat = synthetic_dat(512, &[vec![], vec![(2, b"survives")]]);
        for short_header in [true, false] {
            let mut file = dat.clone();
            if short_header {
                // Move record 2 four bytes earlier, leaving record 1's start
                // unchanged. Move the free-space boundary with record 2.
                file[1018..1020].copy_from_slice(&41u16.to_le_bytes());
                file[1020..1022].copy_from_slice(&20u16.to_le_bytes());
                file.copy_within(536..557, 532);
            } else {
                file[534..536].copy_from_slice(&1u16.to_le_bytes());
            }
            let parsed = Dat::parse("CHART.DAT", &file).unwrap();
            assert_eq!(parsed.bad_records, 1);
            assert_eq!(parsed.records.len(), 1);
            assert_eq!(parsed.records[0].text(2).as_deref(), Some("survives"));
        }

        // The last record is shorter than its fixed header or its key. Both
        // would fit if the free-space word and deleted slot were record bytes.
        for start in [499u16, 497] {
            let mut file = synthetic_dat(512, &[vec![]]);
            file[526..528].copy_from_slice(&2u16.to_le_bytes());
            file[1018..1020].copy_from_slice(&506u16.to_le_bytes());
            file[1020..1022].copy_from_slice(&FREE_SLOT.to_le_bytes());
            file[1022..1024].copy_from_slice(&start.to_le_bytes());
            let key_len_at = 512 + usize::from(start) + 6;
            file[key_len_at] = 2;
            let parsed = Dat::parse("CHART.DAT", &file).unwrap();
            assert_eq!(parsed.bad_records, 1);
            assert!(parsed.records.is_empty());
            assert!(parsed.trailing_padding().is_empty());
        }
    }

    #[test]
    fn the_free_space_word_bounds_padding_and_deleted_slots() {
        let mut file = synthetic_dat(512, &[vec![(2, b"cash")]]);
        file[526..528].copy_from_slice(&2u16.to_le_bytes());
        file[1018..1020].copy_from_slice(&35u16.to_le_bytes());
        file[1020..1022].copy_from_slice(&FREE_SLOT.to_le_bytes());
        file[554..559].copy_from_slice(&[16, 0, 0, 9, 0]); // garbage in free space
        let parsed = Dat::parse("CHART.DAT", &file).unwrap();
        assert_eq!(parsed.records[0].fields.len(), 1);
        assert_eq!(parsed.trailing_padding(), [2]);
    }

    fn ptb_with_journals(headers: Option<Vec<u8>>, rows: Option<Vec<u8>>) -> Ptb {
        let chart = dat_with_key(b"1010", &[(CHART_DESCRIPTION_ENTRY, b"Cash")]);
        let mut members = BTreeMap::from([("CHART.DAT".into(), chart)]);
        if let Some(headers) = headers {
            members.insert(JOURNAL_HEADERS.into(), headers);
        }
        if let Some(rows) = rows {
            members.insert(JOURNAL_ROWS.into(), rows);
        }
        Ptb { members }
    }

    fn keyed_header(transaction: u8) -> [u8; 36] {
        let mut key = [0; 36];
        key[15..19].copy_from_slice(&[5, 12, 0xea, 7]);
        key[35] = transaction;
        key
    }

    fn ledger_row(transaction: u8) -> Vec<u8> {
        dat_with_key(
            &[1, 0, 0, 0, transaction],
            &[(ROW_AMOUNT_ENTRY, &[5, 0x0f])],
        )
    }

    #[test]
    fn present_malformed_journals_cannot_be_mistaken_for_empty_tables() {
        let broken = b"not a table".to_vec();
        assert!(matches!(
            ptb_with_journals(Some(broken.clone()), None).read_company(),
            Err(PtbError::MalformedJournal(JOURNAL_HEADERS))
        ));
        assert!(matches!(
            ptb_with_journals(Some(broken.clone()), Some(ledger_row(1))).read_company(),
            Err(PtbError::MalformedJournal(JOURNAL_HEADERS))
        ));
        let header = dat_with_key(&keyed_header(1), &[]);
        assert!(matches!(
            ptb_with_journals(Some(header.clone()), Some(broken)).read_company(),
            Err(PtbError::MalformedJournal(JOURNAL_ROWS))
        ));
        assert!(matches!(
            ptb_with_journals(Some(header.clone()), None).read_company(),
            Err(PtbError::MissingJournal(JOURNAL_ROWS))
        ));
        let mut rows = ledger_row(1);
        rows.extend_from_slice(&[0; 512]);
        rows[1028..1030].copy_from_slice(&0x0057u16.to_le_bytes()); // unknown page
        assert!(matches!(
            ptb_with_journals(Some(header), Some(rows)).read_company(),
            Err(PtbError::MalformedJournal(JOURNAL_ROWS))
        ));
    }

    #[test]
    fn journals_require_an_unambiguous_owner_for_every_row() {
        assert!(matches!(
            ptb_with_journals(None, Some(ledger_row(1))).read_company(),
            Err(PtbError::OrphanJournalRows)
        ));
        let valid = keyed_header(1);
        let zero = keyed_header(0);
        let mut invalid_date = valid;
        invalid_date[15..17].copy_from_slice(&[31, 2]);
        for key in [&valid[..35], &zero, &invalid_date] {
            let header = dat_with_key(key, &[]);
            assert!(matches!(
                ptb_with_journals(Some(header), Some(ledger_row(1))).read_company(),
                Err(PtbError::InvalidHeaderKey)
            ));
        }
        let mut headers = dat_with_key(&keyed_header(2), &[]);
        assert!(matches!(
            ptb_with_journals(Some(headers.clone()), Some(ledger_row(1))).read_company(),
            Err(PtbError::OrphanJournalRows)
        ));
        let mut same_id = keyed_header(2);
        same_id[19] = 1;
        headers.extend_from_slice(&dat_with_key(&same_id, &[])[512..]);
        assert!(matches!(
            ptb_with_journals(Some(headers), Some(ledger_row(2))).read_company(),
            Err(PtbError::AmbiguousHeader)
        ));
    }

    #[test]
    fn an_unreadable_amount_cannot_hide_beside_a_readable_one() {
        let header = dat_with_key(&keyed_header(1), &[]);
        let mut rows = ledger_row(1);
        let broken = dat_with_key(&[2, 0, 0, 0, 1], &[(ROW_AMOUNT_ENTRY, &[0x4f, 0x0d])]);
        rows.extend_from_slice(&broken[512..]);
        let backup = ptb_with_journals(Some(header), Some(rows));
        let rows = backup.journal_rows().unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].cents, 50_000);
        assert!(matches!(
            backup.read_company(),
            Err(PtbError::MissingAmounts(_))
        ));
    }

    #[test]
    fn identical_figures_with_distinct_keys_are_not_stale_copies() {
        let headers = dat_with_key(&keyed_header(1), &[]);
        let mut rows = dat_with_key(
            &[1, 0, 0, 0, 1, 0, 0, 0, 1],
            &[(ROW_AMOUNT_ENTRY, &[5, 0x0f])],
        );
        rows.extend_from_within(512..1024); // stale copy of the first key
        let second = dat_with_key(
            &[1, 0, 0, 0, 1, 0, 0, 0, 2],
            &[(ROW_AMOUNT_ENTRY, &[5, 0x0f])],
        );
        rows.extend_from_slice(&second[512..]);
        let credit = dat_with_key(&[2, 0, 0, 0, 1], &[(ROW_AMOUNT_ENTRY, &[0x10, 0x0d])]);
        rows.extend_from_slice(&credit[512..]);
        let company = ptb_with_journals(Some(headers), Some(rows))
            .read_company()
            .unwrap();
        assert_eq!(company.journals[0].totals(), (100_000, 100_000));
    }

    #[test]
    fn unposted_tables_have_zero_records_and_known_metadata() {
        let mut empty = vec![0; 1024];
        empty[..2].copy_from_slice(&FILE_MAGIC);
        empty[42..44].copy_from_slice(&512u16.to_le_bytes());
        empty[516..518].copy_from_slice(&0x8000u16.to_le_bytes());
        let company = ptb_with_journals(Some(empty.clone()), Some(empty.clone()))
            .read_company()
            .unwrap();
        assert_eq!(company.accounts[0].number, "1010");
        assert!(company.journals.is_empty());
        empty[28] = 1;
        assert!(matches!(
            ptb_with_journals(Some(empty.clone()), Some(empty)).read_company(),
            Err(PtbError::MalformedJournal(JOURNAL_HEADERS))
        ));
        assert!(matches!(
            ptb_with_journals(None, None).read_company(),
            Err(PtbError::MissingJournal(JOURNAL_HEADERS))
        ));
    }

    fn zip_entries(entries: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write as _;
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, data) in entries {
            zip.start_file(*name, options).unwrap();
            zip.write_all(data).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn central_entry(zip: &[u8], index: usize) -> usize {
        let mut at = dword(zip, zip.len() - 6) as usize;
        for _ in 0..index {
            at += 46
                + [28, 30, 32]
                    .into_iter()
                    .map(|n| usize::from(word(zip, at + n)))
                    .sum::<usize>();
        }
        at
    }

    #[test]
    fn declared_and_actual_archive_bytes_are_bounded() {
        let zip = zip_entries(&[("a", b"12345"), ("b", b"67890")]);
        let read =
            |bytes, member, total| Ptb::read_archive(std::io::Cursor::new(bytes), member, total);
        let exact = read(zip.clone(), 5, 10).unwrap();
        assert_eq!(exact.member("b"), Some(b"67890".as_slice()));
        assert!(matches!(
            read(zip.clone(), 4, 10),
            Err(PtbError::ArchiveLimit("per-member decompression"))
        ));
        assert!(matches!(
            read(zip.clone(), 5, 9),
            Err(PtbError::ArchiveLimit("total decompression"))
        ));

        // Only the size declared by the directory is reduced; the valid
        // deflate stream yields one byte more than the limit either way.
        let mut short = zip;
        let at = central_entry(&short, 1) + 24;
        short[at..at + 4].copy_from_slice(&4u32.to_le_bytes());
        assert!(matches!(
            read(short, 5, 9),
            Err(PtbError::ArchiveLimit("total decompression"))
        ));
        let mut short = zip_entries(&[("a", b"12345")]);
        let at = central_entry(&short, 0) + 24;
        short[at..at + 4].copy_from_slice(&4u32.to_le_bytes());
        assert!(matches!(
            read(short, 4, 10),
            Err(PtbError::ArchiveLimit("per-member decompression"))
        ));
    }

    #[test]
    fn zip_directory_limits_are_checked_before_it_is_indexed() {
        let mut zip = zip_entries(&[("a", b"x")]);
        let footer = zip.len() - 22;
        zip[footer + 8..footer + 10].copy_from_slice(&(MAX_MEMBERS + 1).to_le_bytes());
        assert!(matches!(
            Ptb::read_archive(std::io::Cursor::new(zip.clone()), 5, 5),
            Err(PtbError::ArchiveLimit("archive member count"))
        ));
        zip[footer + 8..footer + 10].copy_from_slice(&1u16.to_le_bytes());
        zip[footer + 12..footer + 16]
            .copy_from_slice(&((MAX_DIRECTORY_BYTES + 1) as u32).to_le_bytes());
        assert!(matches!(
            Ptb::read_archive(std::io::Cursor::new(zip), 5, 5),
            Err(PtbError::ArchiveLimit("ZIP directory size"))
        ));
    }

    #[test]
    fn an_entry_at_the_limit_still_checks_crc_and_duplicate_names_are_refused() {
        let mut zip = zip_entries(&[("a", b"12345"), ("b", b"67890")]);
        let second = central_entry(&zip, 1);
        let local = dword(&zip, second + 42) as usize;
        for duplicate in *b"aA" {
            zip[second + 46] = duplicate;
            zip[local + 30] = duplicate;
            assert!(matches!(
                Ptb::read_archive(std::io::Cursor::new(&zip), 5, 10),
                Err(PtbError::DuplicateMember)
            ));
        }

        let mut zip = zip_entries(&[("a", b"12345")]);
        let crc = central_entry(&zip, 0) + 16;
        zip[crc] ^= 1;
        assert!(matches!(
            Ptb::read_archive(std::io::Cursor::new(zip), 5, 5),
            Err(PtbError::Io(_))
        ));
    }

    #[test]
    fn integers_decode_at_their_own_width() {
        let dat = synthetic_dat(
            512,
            &[vec![
                (5, 300i16.to_le_bytes().as_slice()),
                (6, (-4200i32).to_le_bytes().as_slice()),
            ]],
        );
        let table = Dat::parse("CHART.DAT", &dat).unwrap();
        assert_eq!(table.records[0].int(5), Some(300));
        assert_eq!(table.records[0].int(6), Some(-4200));
    }

    /// The rows of the two journals this project posted in the reference, byte
    /// for byte, so the amount rule is checked against the file and not
    /// against itself. `43 21 09 00 00 00 0f` is 4321.09 on the debit side and
    /// its twin ends `0d` on the credit side; `50` with a separate `0f` is
    /// 5000.00, the shape the reference writes once an amount's tail is zeros.
    #[test]
    fn a_gl_row_carries_its_amount_as_packed_decimal() {
        let key = [0x01u8, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x00, 0x00, 0x01];
        let cases: [(&[u8], &[u8], i64, bool); 3] = [
            (
                &[0x43, 0x21, 0x09, 0x00, 0x00, 0x00, 0x0f],
                &[],
                432_109,
                false,
            ),
            (
                &[0x43, 0x21, 0x09, 0x00, 0x00, 0x00, 0x0d],
                &[],
                432_109,
                true,
            ),
            (&[0x50], &[0x0f], 500_000, false),
        ];
        for (amount, side, cents, credit) in cases {
            let mut fields = vec![(ROW_AMOUNT_ENTRY, amount)];
            if !side.is_empty() {
                fields.push((ROW_SIDE_ENTRY, side));
            }
            let dat = dat_with_key(&key, &fields);
            let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
            assert_eq!(
                row_amount(&table.records[0]),
                Some((cents, credit)),
                "amount {amount:02x?} side {side:02x?}"
            );
        }
    }

    #[test]
    fn an_amount_whose_shape_is_not_proven_is_refused() {
        let key = [0x01u8, 0x00, 0x00, 0x00, 0x0b, 0x00, 0x00, 0x00, 0x01];
        // A digit byte that is not BCD.
        let dat = dat_with_key(&key, &[(ROW_AMOUNT_ENTRY, &[0x4f, 0x00])]);
        let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
        assert_eq!(row_amount(&table.records[0]), None);

        // A side byte that is neither debit nor credit.
        let dat = dat_with_key(&key, &[(ROW_AMOUNT_ENTRY, &[0x43, 0x21, 0x09, 0x07])]);
        let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
        assert_eq!(row_amount(&table.records[0]), None);
    }

    #[test]
    fn a_subledger_row_carries_its_amount_the_same_way() {
        // A bill of 777.77 posted in the reference wrote this five-byte row: the
        // account byte 9, transaction 13, then the amount and the credit side.
        let dat = dat_with_key(
            &[0x09u8, 0x00, 0x00, 0x00, 0x0d],
            &[(
                ROW_AMOUNT_ENTRY,
                &[0x07, 0x77, 0x77, 0x00, 0x00, 0x00, 0x0d],
            )],
        );
        let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
        assert_eq!(row_amount(&table.records[0]), Some((77_777, true)));
    }

    #[test]
    fn a_trimmed_row_is_padded_on_the_right_not_the_left() {
        // The fixture's older bill row holds `05` for 500.00: the reference
        // dropped the trailing zero bytes, so the digits that are left lead.
        let dat = dat_with_key(
            &[0x09u8, 0x00, 0x00, 0x00, 0x04],
            &[(ROW_AMOUNT_ENTRY, &[0x05]), (ROW_SIDE_ENTRY, &[0x0d])],
        );
        let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
        assert_eq!(row_amount(&table.records[0]), Some((50_000, true)));
    }

    #[test]
    fn the_side_is_found_behind_the_document_link() {
        // A fixture payment wrote the invoice link in one 0x0005 entry and the
        // side in the next, so only the short entry is the side.
        for (tag, expected) in [(ROW_SIDE_ENTRY, Some((50_000, false))), (0x06, None)] {
            let dat = dat_with_key(
                &[0x09, 0, 0, 0, 0x08, 0, 0, 0, 0x01],
                &[
                    (ROW_AMOUNT_ENTRY, &[0x05]),
                    (tag, &[0x02, 0, 0, 0, 0x07, 0x0c, 0xea, 0x07, 0, 0x01]),
                    (ROW_SIDE_ENTRY, &[0x0f]),
                ],
            );
            let table = Dat::parse(JOURNAL_ROWS, &dat).unwrap();
            assert_eq!(row_amount(&table.records[0]), expected);
        }
    }

    #[test]
    fn a_trimmed_invoice_amount_uses_its_own_sign_not_later_entries() {
        let key = [0x15, 0, 0, 0, 5, 0, 0, 0, 1];
        // A later sign cannot substitute when the adjacent tag is damaged.
        for (tag, expected) in [(ROW_SIDE_ENTRY, Some((100_000, true))), (0x06, None)] {
            let dat = dat_with_key(
                &key,
                &[
                    (ROW_AMOUNT_ENTRY, &[0x10]),
                    (tag, &[0x0d]),
                    (0x06, &[0; 6]),
                    (ROW_SIDE_ENTRY, &[0x10]),
                    (ROW_SIDE_ENTRY, &[0x0f]),
                    (ROW_SIDE_ENTRY, &[0x10]),
                    (ROW_SIDE_ENTRY, &[0x0f]),
                ],
            );
            let table = Dat::parse(JOURNAL_ROWS, &dat).unwrap();
            assert_eq!(row_amount(&table.records[0]), expected);
        }
    }

    /// One number-keyed index page, built byte for byte the way the fixture
    /// writes it: the digits, twelve bytes of the page's own business, then the
    /// word that reads as `0x6ff + id`, then four `ff` bytes.
    fn chart_index(entries: &[(&str, u16)]) -> Vec<u8> {
        let page_size = 512;
        let mut file = vec![0u8; page_size * 2];
        file[0..2].copy_from_slice(&FILE_MAGIC);
        file[PAGE_SIZE_AT] = (page_size & 0xff) as u8;
        file[PAGE_SIZE_AT + 1] = (page_size >> 8) as u8;
        let base = page_size;
        file[base + PAGE_TYPE_AT..base + PAGE_TYPE_AT + 2]
            .copy_from_slice(&CHART_NUMBER_INDEX.to_le_bytes());
        let mut at = base + INDEX_HEADER_LEN;
        for (number, id) in entries {
            file[at..at + number.len()].copy_from_slice(number.as_bytes());
            let word = INDEX_ID_BIAS + u32::from(*id);
            file[at + INDEX_ID_AT..at + INDEX_ID_AT + 4].copy_from_slice(&word.to_le_bytes());
            file[at + INDEX_ENTRY_LEN - 4..at + INDEX_ENTRY_LEN].copy_from_slice(&[0xff; 4]);
            at += INDEX_ENTRY_LEN;
        }
        file
    }

    #[test]
    fn the_chart_index_yields_the_id_each_account_carries() {
        let dat = chart_index(&[("1010", 1), ("1100", 3), ("3920", 51)]);
        let table = Dat::parse("CHART.DAT", &dat).expect("parses");
        let ids = table.account_ids();
        assert_eq!(ids.get("1010"), Some(&1));
        assert_eq!(ids.get("1100"), Some(&3));
        assert_eq!(ids.get("3920"), Some(&51));
    }

    #[test]
    fn a_number_the_index_lists_twice_keeps_both_ids() {
        // Building the number-to-id map collapses a repeated number and costs
        // every row on the id it dropped its account; the id-to-number map
        // keeps both.
        let dat = chart_index(&[("1010", 1), ("1010", 2), ("1100", 3)]);
        let table = Dat::parse("CHART.DAT", &dat).expect("parses");
        assert_eq!(table.account_ids().len(), 2);
        let numbers = table.account_numbers();
        assert_eq!(numbers.get(&1).map(String::as_str), Some("1010"));
        assert_eq!(numbers.get(&2).map(String::as_str), Some("1010"));
        assert_eq!(numbers.get(&3).map(String::as_str), Some("1100"));
    }

    #[test]
    fn a_longer_account_number_is_not_cut_to_another_account() {
        let index = chart_index(&[("1010", 1), ("1010-01", 2), ("10105", 3)]);
        let numbers = Dat::parse("CHART.DAT", &index).unwrap().account_numbers();
        assert_eq!(numbers.get(&1).map(String::as_str), Some("1010"));
        assert_eq!(numbers.get(&2).map(String::as_str), Some("1010-01"));
        assert_eq!(numbers.get(&3).map(String::as_str), Some("10105"));

        // The readable chart holds 1010 alone, so a row on 1010-01 has no home.
        let mut chart = dat_with_key(b"1010", &[(CHART_DESCRIPTION_ENTRY, b"Cash")]);
        chart.extend_from_slice(&index[512..]);
        let mut backup = genuine_backup(
            &[header_image(300, "GJ1")],
            &[
                row_image(300, 0, 1, 5_000, SIDE_DEBIT),
                row_image(300, 1, 2, 5_000, SIDE_CREDIT),
            ],
        );
        backup.members.insert("CHART.DAT".into(), chart);
        assert!(matches!(
            backup.read_company(),
            Err(PtbError::UnknownAccount(number)) if number == "1010-01"
        ));
    }

    /// A record as the file stores it: literal bytes, then a run of zeros, in
    /// turn. An image that ends in zeros ends in a run with no literal.
    fn packed(image: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut rest = image;
        loop {
            let literal = rest
                .windows(4)
                .position(|part| part == [0; 4])
                .unwrap_or(rest.len());
            out.extend_from_slice(&(literal as u16).to_le_bytes());
            out.extend_from_slice(&rest[..literal]);
            rest = &rest[literal..];
            if rest.is_empty() {
                return out;
            }
            let run = rest.iter().take_while(|&&byte| byte == 0).count();
            out.extend_from_slice(&(run as u16).to_le_bytes());
            out.push(0);
            rest = &rest[run..];
            if rest.is_empty() {
                return out;
            }
        }
    }

    /// One stored fragment: where the record continues, then its bytes.
    fn fragment(next: Option<(u32, u16)>, payload: &[u8]) -> Vec<u8> {
        let mut out = vec![0xff; FRAGMENT_PREFIX_LEN];
        if let Some((page, slot)) = next {
            out[..4].copy_from_slice(&page.to_le_bytes());
            out[4..].copy_from_slice(&slot.to_le_bytes());
        }
        out.extend_from_slice(payload);
        out
    }

    fn header_image(transaction: u32, reference: &str) -> Vec<u8> {
        let mut image = vec![0; HEADER_LEN];
        image[15..19].copy_from_slice(&[5, 12, 0xea, 7]);
        image[19..35].fill(0xaa);
        image[35..39].copy_from_slice(&transaction.to_le_bytes());
        image[82..82 + reference.len()].copy_from_slice(reference.as_bytes());
        image
    }

    fn row_image(transaction: u32, row: u16, account: u32, cents: i64, side: u8) -> Vec<u8> {
        let mut image = vec![0; ROW_LEN];
        image[..4].copy_from_slice(&account.to_le_bytes());
        image[4..8].copy_from_slice(&transaction.to_le_bytes());
        image[8..10].copy_from_slice(&row.to_le_bytes());
        let digits = format!("{cents:016}");
        for (byte, pair) in image[53..61].iter_mut().zip(digits.as_bytes().chunks(2)) {
            *byte = 16 * (pair[0] - b'0') + (pair[1] - b'0');
        }
        image[64] = side;
        image[139..143].copy_from_slice(b"Line");
        image[312..328].fill(0xbb);
        image[ROW_LEN - 1] = 1;
        image
    }

    fn page_of(kind: u16) -> Vec<u8> {
        let mut page = vec![0; 4096];
        page[4..6].copy_from_slice(&kind.to_le_bytes());
        page
    }

    fn data_page(id: u32, version: u16, fragments: &[Vec<u8>]) -> Vec<u8> {
        let mut page = page_of(PAGE_TYPE_DATA);
        page[..4].copy_from_slice(&id.to_le_bytes());
        page[6..8].copy_from_slice(&version.to_le_bytes());
        page[14..16].copy_from_slice(&(fragments.len() as u16).to_le_bytes());
        let mut at = PAGE_HEADER_LEN;
        let mut entry = page.len();
        for fragment in fragments {
            entry -= 2;
            page[entry..entry + 2].copy_from_slice(&(at as u16).to_le_bytes());
            page[at..at + fragment.len()].copy_from_slice(fragment);
            at += fragment.len();
        }
        page[entry - 2..entry].copy_from_slice(&(at as u16).to_le_bytes());
        page
    }

    /// Where [`genuine_table`] puts the first page passed to it.
    const DATA_AT: usize = 8 * 4096;

    /// A populated table with the page kinds the reference writes around its
    /// records: two file headers, the older one with an older count, an
    /// allocation map whose second half has no header, a fixed-part page, and
    /// an index whose root names another page at offset 14.
    fn genuine_table(recorded: u32, data: &[Vec<u8>]) -> Vec<u8> {
        let mut older = page_of(PAGE_TYPE_FILE_HEADER);
        older[..2].copy_from_slice(&FILE_MAGIC);
        older[6] = 1;
        older[28] = 99;
        older[42..44].copy_from_slice(&4096u16.to_le_bytes());
        let mut current = older.clone();
        current[6] = 2;
        current[28..32].copy_from_slice(&recorded.to_le_bytes());
        let mut map = page_of(0x0050);
        map[0] = 1;
        map[3] = 0x50;
        // The first entry names physical page 0x56, which is no page type.
        let mut map_rest = page_of(PAGE_TYPE_DATA);
        map_rest[2..4].copy_from_slice(&0x8008u16.to_le_bytes());
        let mut fixed = page_of(0x0044);
        fixed[14..16].copy_from_slice(&0x0101u16.to_le_bytes());
        let mut index = page_of(0x8003);
        index[14..16].copy_from_slice(&FREE_SLOT.to_le_bytes());
        let mut root = page_of(0x8003);
        root[14..16].copy_from_slice(&0x02abu16.to_le_bytes());
        let mut file = [older, current, map, map_rest, fixed, index, root].concat();
        file.extend_from_slice(&[0; 4096]);
        assert_eq!(file.len(), DATA_AT);
        file.extend(data.concat());
        file
    }

    fn genuine_backup(headers: &[Vec<u8>], rows: &[Vec<u8>]) -> Ptb {
        let table = |images: &[Vec<u8>]| {
            let whole: Vec<_> = images
                .iter()
                .map(|image| fragment(None, &packed(image)))
                .collect();
            genuine_table(images.len() as u32, &[data_page(24, 1, &whole)])
        };
        ptb_with_journals(Some(table(headers)), Some(table(rows)))
    }

    /// Row pages in which one record is split over two pages, partway through a
    /// run, and an older copy of the first page still holds another figure.
    fn split_rows() -> Vec<Vec<u8>> {
        let whole = |image: &[u8]| fragment(None, &packed(image));
        let split = packed(&row_image(44, 1, 2, 1_234_567, SIDE_CREDIT));
        let (head, tail) = split.split_at(split.len() - 5);
        vec![
            data_page(18, 3, &[whole(&row_image(300, 0, 1, 99_900, SIDE_DEBIT))]),
            data_page(
                18,
                4,
                &[
                    whole(&row_image(300, 0, 1, 5_000, SIDE_DEBIT)),
                    whole(&row_image(300, 1, 2, 5_000, SIDE_CREDIT)),
                    whole(&row_image(300, 2, 2, 0, SIDE_DEBIT)),
                    fragment(Some((19, 1)), head),
                ],
            ),
            data_page(
                19,
                1,
                &[
                    whole(&row_image(44, 0, 1, 1_234_567, SIDE_DEBIT)),
                    fragment(None, tail),
                ],
            ),
        ]
    }

    fn split_backup(rows: Vec<u8>) -> Ptb {
        let mut backup = genuine_backup(&[header_image(300, "GJ1"), header_image(44, "GJ2")], &[]);
        backup.members.insert(JOURNAL_ROWS.into(), rows);
        backup
    }

    #[test]
    fn a_populated_table_reads_past_its_index_roots_maps_and_split_records() {
        let backup = split_backup(genuine_table(5, &split_rows()));
        let rows = backup.table(JOURNAL_ROWS).unwrap();
        assert_eq!((rows.records.len(), rows.bad_records), (5, 0));
        // 300 and 44 share their low byte, and neither 50.00 nor 12345.67 has
        // its first digits where an amount of hundreds has them.
        let company = backup.read_company().unwrap();
        let read: Vec<_> = company
            .journals
            .iter()
            .map(|j| (j.reference.as_str(), j.date.as_str(), j.totals()))
            .collect();
        assert_eq!(
            read,
            [
                ("GJ1", "2026-12-05", (5_000, 5_000)),
                ("GJ2", "2026-12-05", (1_234_567, 1_234_567)),
            ]
        );
        // The row of zero stays a line of its document, not a posting.
        assert_eq!(company.journals[0].lines.len(), 3);
        assert_eq!(company.journals[0].rows.len(), 2);
        assert_eq!(backup.journal_rows().unwrap().len(), 4);
    }

    #[test]
    fn a_populated_table_that_lost_anything_is_refused() {
        let refused = |rows: Vec<u8>| {
            assert!(matches!(
                split_backup(rows).journals(),
                Err(PtbError::MalformedJournal(JOURNAL_ROWS))
            ));
        };
        let pages = split_rows();
        // A page gone, and with it the end of the split record.
        refused(genuine_table(5, &pages[..2]));
        // Only the end of the split record left behind.
        refused(genuine_table(1, &pages[2..]));
        // Every page there, but the file counts one record more or one fewer.
        refused(genuine_table(6, &pages));
        refused(genuine_table(4, &pages));
        // A data page passing for an index page, and a page of no known kind.
        for kind in [0x8003u16, 0x0057] {
            let mut rows = genuine_table(5, &pages);
            let at = DATA_AT + 2 * 4096 + PAGE_TYPE_AT;
            rows[at..at + 2].copy_from_slice(&kind.to_le_bytes());
            refused(rows);
        }
        // Two current copies of one page.
        let mut rows = genuine_table(5, &pages);
        rows[DATA_AT + VERSION_AT] = 4;
        refused(rows);
        // A record that continues at itself.
        let looped = fragment(Some((18, 0)), &packed(&row_image(300, 0, 1, 1, SIDE_DEBIT)));
        refused(genuine_table(1, &[data_page(18, 1, &[looped])]));
    }

    #[test]
    fn a_whole_row_with_a_damaged_amount_is_refused() {
        // A nibble that is no digit, a fraction of a cent, no side.
        for (at, byte) in [(58, 0x4f), (61, 0x01), (64, 0)] {
            let mut broken = row_image(300, 0, 1, 50_000, SIDE_DEBIT);
            broken[at] = byte;
            let backup = genuine_backup(
                &[header_image(300, "GJ1")],
                &[broken, row_image(300, 1, 2, 50_000, SIDE_CREDIT)],
            );
            assert_eq!(backup.journal_rows().unwrap().len(), 1);
            assert!(matches!(
                backup.journals(),
                Err(PtbError::MissingAmounts(_))
            ));
        }
    }

    #[test]
    fn a_header_without_rows_is_read_but_never_restored() {
        let backup = genuine_backup(
            &[header_image(300, "GJ1"), header_image(301, "GJ2")],
            &[
                row_image(300, 0, 1, 5_000, SIDE_DEBIT),
                row_image(300, 1, 2, 5_000, SIDE_CREDIT),
            ],
        );
        let journals = backup.journals().unwrap();
        assert_eq!(journals.len(), 2);
        assert!(journals[1].rows.is_empty() && !journals[1].figure_absent);
        assert!(matches!(
            backup.read_company(),
            Err(PtbError::MissingAmounts(reference)) if reference == "GJ2"
        ));
    }

    #[test]
    fn an_index_entry_that_is_not_a_number_and_an_id_is_left_out() {
        let mut dat = chart_index(&[("1010", 1), ("1100", 3)]);
        // A word far outside the id range stops the walk instead of inventing
        // an id for the entry after it.
        let at = 512 + INDEX_HEADER_LEN + INDEX_ENTRY_LEN + INDEX_ID_AT;
        dat[at] = 0x00;
        dat[at + 1] = 0x00;
        let table = Dat::parse("CHART.DAT", &dat).expect("parses");
        let ids = table.account_ids();
        assert_eq!(ids.get("1010"), Some(&1));
        assert_eq!(ids.get("1100"), None);
    }
}
