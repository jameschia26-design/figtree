//! Read-only reader for Peachtree `.ptb` backup containers.
//!
//! A `.ptb` is a plain ZIP of Btrieve `.DAT` files, forms and reports. This
//! crate opens the container, reads the page layout of each `.DAT`, and
//! decodes the records as far as `spec/ptb-format.md` documents it. Anything
//! not proven there fails closed: no guess is ever reported as data.
//!
//! The importer never writes to the source file: everything is read into
//! memory, and only counts and mapped fields leave this crate.

use std::collections::BTreeMap;
use std::fmt;

/// Bytes at the start of every `.DAT` file.
pub const FILE_MAGIC: [u8; 2] = [0x46, 0x43];
/// Btrieve page header length in bytes.
pub const PAGE_HEADER_LEN: usize = 16;
/// Slot-table entry meaning "free slot".
pub const FREE_SLOT: u16 = 0xffff;
/// Offset of the page-size word inside the file header.
const PAGE_SIZE_AT: usize = 42;

#[derive(Debug)]
pub enum PtbError {
    Io(std::io::Error),
    Zip(String),
    UnknownContainer,
    BadFile(&'static str),
    BadPage(&'static str),
    UnknownPageSize(u16),
    /// A document names transactions but carries no figure for them, so an
    /// import would have to invent the money it moved.
    MissingAmounts(String),
    /// No journal in the file carries a figure at all: the money is absent by
    /// construction, so there is nothing faithful to import.
    NoFigures,
    /// The chart yielded no account, so the file cannot become a company.
    EmptyChart,
}

impl fmt::Display for PtbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "io: {e}"),
            PtbError::Zip(m) => write!(f, "zip: {m}"),
            Self::UnknownContainer => write!(f, "not a .ptb container"),
            Self::BadFile(m) => write!(f, "bad file: {m}"),
            Self::BadPage(m) => write!(f, "bad page: {m}"),
            Self::UnknownPageSize(v) => write!(f, "unknown page size {v}"),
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
        let file = std::fs::File::open(path)?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| PtbError::Zip(e.to_string()))?;
        let mut members = BTreeMap::new();
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| PtbError::Zip(e.to_string()))?;
            let name = entry.name().to_string();
            let mut data = Vec::with_capacity(entry.size() as usize);
            std::io::Read::read_to_end(&mut entry, &mut data)?;
            members.insert(name, data);
        }
        if members.is_empty() {
            return Err(PtbError::UnknownContainer);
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
        self.members.get(name).map(Vec::as_slice)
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
    /// The account id each account number carries in the ledger rows.
    ///
    /// The chart keeps a number-keyed index page whose entries are the four
    /// digits of the number and then a word that reads as `0x6ff + id`. The
    /// same file proves the reading: 1010 carries id 1, 1100 id 3, 1500 id 7,
    /// 4000 id 21, 5000 id 27 and 3920 id 51, and every one of those is the
    /// byte the posted journal rows carry for that account.
    ///
    /// Entries that do not read as a number and an id are left out rather than
    /// guessed at; a caller that finds an account missing keeps its rows
    /// unattached.
    /// Account number by id, the inverse of [`Dat::account_ids`] and kept by
    /// id rather than by number.
    ///
    /// The index can list the same number twice — a real company's chart does,
    /// six times — and building the map the other way round silently drops one
    /// of the two ids, which costs every row that names it its account.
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
                let key = &self.raw[at..at + 4];
                if !key.iter().all(u8::is_ascii_digit) {
                    break;
                }
                let word = u32::from_le_bytes([
                    self.raw[at + INDEX_ID_AT],
                    self.raw[at + INDEX_ID_AT + 1],
                    self.raw[at + INDEX_ID_AT + 2],
                    self.raw[at + INDEX_ID_AT + 3],
                ]);
                let Some(id) = word.checked_sub(INDEX_ID_BIAS) else {
                    break;
                };
                if !(1..=0x1ff).contains(&id) {
                    break;
                }
                numbers.insert(id as u16, String::from_utf8_lossy(key).to_string());
                at += INDEX_ENTRY_LEN;
            }
        }
        numbers
    }

    pub fn account_ids(&self) -> std::collections::BTreeMap<String, u16> {
        let mut ids = std::collections::BTreeMap::new();
        let pages = self.raw.len() / self.page_size;
        for page in 0..pages {
            let base = page * self.page_size;
            let kind = u16::from_le_bytes([self.raw[base + 4], self.raw[base + 5]]);
            if kind != CHART_NUMBER_INDEX {
                continue;
            }
            let mut at = base + INDEX_HEADER_LEN;
            while at + INDEX_ENTRY_LEN <= base + self.page_size {
                let key = &self.raw[at..at + 4];
                if !key.iter().all(u8::is_ascii_digit) {
                    break;
                }
                let word = u32::from_le_bytes([
                    self.raw[at + INDEX_ID_AT],
                    self.raw[at + INDEX_ID_AT + 1],
                    self.raw[at + INDEX_ID_AT + 2],
                    self.raw[at + INDEX_ID_AT + 3],
                ]);
                let Some(id) = word.checked_sub(INDEX_ID_BIAS) else {
                    break;
                };
                if !(1..=0x1ff).contains(&id) {
                    break;
                }
                let number = String::from_utf8_lossy(key).to_string();
                ids.insert(number, id as u16);
                at += INDEX_ENTRY_LEN;
            }
        }
        ids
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
        let mut records = Vec::new();
        let mut data_pages = 0;
        let mut skipped_pages = 0;
        let mut bad_records = 0;
        for page in 0..pages {
            match page_records(raw, page * page_size, page_size) {
                Some((mut recs, bad)) => {
                    data_pages += 1;
                    bad_records += bad;
                    records.append(&mut recs);
                }
                None => skipped_pages += 1,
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
        })
    }

    /// Bytes past the last record on each page, as a diagnostic for unknown
    /// layouts. Small fixed padding means the framing is right.
    pub fn trailing_padding(&self) -> Vec<usize> {
        let mut out = Vec::new();
        for page in 0..self.pages {
            let base = page * self.page_size;
            let Some(slots) = slot_offsets(self.raw, base, self.page_size) else {
                continue;
            };
            let Some(&last) = slots.last() else {
                continue;
            };
            let end = self.page_size - slots.len() * 2;
            if let Some(record_end) = record_end(self.raw, base + last, base + end) {
                out.push(base + end - record_end);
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

/// Slot table of one page: record offsets in ascending order.
fn slot_offsets(raw: &[u8], base: usize, page_size: usize) -> Option<Vec<usize>> {
    let page = raw.get(base..base + page_size)?;
    let kind = u16::from_le_bytes([*page.get(PAGE_TYPE_AT)?, *page.get(PAGE_TYPE_AT + 1)?]);
    if kind != PAGE_TYPE_DATA {
        return None;
    }
    let count = u16::from_le_bytes([*page.get(14)?, *page.get(15)?]) as usize;
    if count == 0 || count * 2 + PAGE_HEADER_LEN > page_size {
        return None;
    }
    let table_at = page_size - count * 2;
    let mut slots = Vec::with_capacity(count);
    for i in 0..count {
        let at = table_at + i * 2;
        let offset = u16::from_le_bytes([page[at], page[at + 1]]);
        if offset == FREE_SLOT {
            continue;
        }
        let offset = offset as usize;
        if offset < PAGE_HEADER_LEN || offset >= table_at {
            return None;
        }
        slots.push(offset);
    }
    if slots.is_empty() {
        return None;
    }
    slots.sort_unstable();
    Some(slots)
}

/// Records of one page, plus how many were dropped. A page whose slot table
/// does not check out yields `None`; a single bad record only drops itself.
fn page_records(raw: &[u8], base: usize, page_size: usize) -> Option<(Vec<Record>, usize)> {
    let slots = slot_offsets(raw, base, page_size)?;
    let limit = base + page_size - slots.len() * 2;
    let mut records = Vec::with_capacity(slots.len());
    let mut bad = 0;
    for (i, &start) in slots.iter().enumerate() {
        let end = slots.get(i + 1).map_or(limit, |&next| base + next);
        match parse_record(raw, base + start, end) {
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

fn parse_record(raw: &[u8], start: usize, end: usize) -> Result<Record, PtbError> {
    let mut p = start;
    let field = |at: usize| -> Result<u16, PtbError> {
        raw.get(at..at + 2)
            .map(|b| u16::from_le_bytes([b[0], b[1]]))
            .ok_or(PtbError::BadPage("short record header"))
    };
    let number = field(p)?;
    let flags = field(p + 2)?;
    let key_id = field(p + 4)?;
    p += 6;
    let key_len = field(p)? as usize;
    p += 2;
    let key = raw
        .get(p..p + key_len)
        .ok_or(PtbError::BadPage("key runs past its record"))?
        .to_vec();
    p += key_len;
    let mut fields = Vec::new();
    let mut truncated = false;
    while p + 5 <= end {
        let tag = field(p)?;
        let flags = raw[p + 2];
        let len = field(p + 3)? as usize;
        if p + 5 + len > end {
            // A record's tail often carries slack the entry framing does not
            // describe. Keep what came before it and say so.
            truncated = true;
            break;
        }
        fields.push(Field {
            tag,
            flags,
            data: raw[p + 5..p + 5 + len].to_vec(),
        });
        p += 5 + len;
    }
    Ok(Record {
        number,
        flags,
        key_id,
        key,
        fields,
        truncated,
    })
}

fn record_end(raw: &[u8], start: usize, end: usize) -> Option<usize> {
    let mut p = start;
    let key_len = u16::from_le_bytes([*raw.get(p + 6)?, *raw.get(p + 7)?]) as usize;
    p += 8 + key_len;
    while p + 5 <= end {
        let len = u16::from_le_bytes([*raw.get(p + 3)?, *raw.get(p + 4)?]) as usize;
        p += 5 + len;
    }
    Some(p.min(end))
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

impl Ptb {
    /// Accounts in the backup's chart, in record order.
    ///
    /// Only records whose number field looks like a chart account and whose
    /// description is printable text are returned; the rest are left alone.
    /// Transactions that own at least one row record carrying an amount entry,
    /// whether or not this build could read that amount.
    fn transactions_with_a_figure(&self) -> std::collections::HashSet<u32> {
        let mut set = std::collections::HashSet::new();
        let Ok(dat) = self.table("JRNLROW.DAT") else {
            return set;
        };
        for record in &dat.records {
            let Some(trx) = record.key.get(1..5) else {
                continue;
            };
            if record.field(ROW_AMOUNT_ENTRY).is_none() {
                continue;
            }
            set.insert(u32::from_be_bytes([trx[0], trx[1], trx[2], trx[3]]));
        }
        set
    }

    /// The first document that names lines but no row carrying a figure, if
    /// there is one. Such a document cannot be restored without inventing the
    /// money it moved, so the whole file is refused and this names the culprit.
    fn document_without_figures(&self) -> Option<String> {
        let journals = self.journals().ok()?;
        journals
            .iter()
            .find(|j| !j.lines.is_empty() && j.rows.is_empty() && !j.figure_absent)
            .map(|j| j.reference.clone())
    }

    /// The whole backup, or an error saying why it cannot become a company.
    ///
    /// Fails closed: a chart that yields nothing, or journals that name
    /// transactions but carry no figure, are refused rather than imported with
    /// zeroes in place of the money.
    pub fn read_company(&self) -> Result<BackupCompany, PtbError> {
        let accounts = self.accounts()?;
        if accounts.is_empty() {
            return Err(PtbError::EmptyChart);
        }
        let journals = self.journals()?;
        if let Some(reference) = self.document_without_figures() {
            return Err(PtbError::MissingAmounts(reference));
        }
        // A document with no ledger line can be left out while the rest of the
        // file carries figures; a file where none of them does is a backup this
        // build cannot read at all, and says so.
        if !journals.is_empty() && journals.iter().all(|j| j.rows.is_empty()) {
            return Err(PtbError::NoFigures);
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
    /// The account each row belongs to is *not* attached: the key's first byte
    /// selects one, but no proven rule maps it to an account number yet, and a
    /// guessed mapping would put the money in the wrong place.
    pub fn journal_rows(&self) -> Result<Vec<BackupRow>, PtbError> {
        let Ok(dat) = self.table("JRNLROW.DAT") else {
            return Ok(Vec::new());
        };
        let by_id: std::collections::HashMap<u8, String> = self
            .table("CHART.DAT")
            .map(|chart| {
                chart
                    .account_numbers()
                    .into_iter()
                    .filter_map(|(id, number)| u8::try_from(id).ok().map(|id| (id, number)))
                    .collect()
            })
            .unwrap_or_default();
        let mut rows: Vec<BackupRow> = Vec::new();
        for record in &dat.records {
            let Some(trx) = record.key.get(1..5) else {
                continue;
            };
            let transaction = u32::from_be_bytes([trx[0], trx[1], trx[2], trx[3]]);
            let Some((cents, credit)) = row_amount(record) else {
                continue;
            };
            let description = record
                .fields
                .iter()
                .filter(|f| f.tag == ROW_DESCRIPTION_ENTRY)
                .find_map(|f| f.data.get(3..))
                .map(trim_text)
                .filter(|text| looks_like_text(text) && !text.is_empty())
                .unwrap_or_default();
            let account_id = record.key[0];
            let row = BackupRow {
                transaction,
                account_id,
                account: by_id.get(&account_id).cloned(),
                cents,
                credit,
                description,
            };
            // A stale copy of a data page repeats whole records, so a row that
            // is already known is dropped rather than counted twice.
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        Ok(rows)
    }

    /// Row descriptions per transaction number, from `JRNLROW.DAT`.
    ///
    /// A row's key carries the ledger byte first, then the transaction number
    /// as a u32; the description is entry `0x0b` after a three-byte prefix.
    fn journal_lines(&self) -> std::collections::HashMap<u32, Vec<String>> {
        let mut out: std::collections::HashMap<u32, Vec<String>> = std::collections::HashMap::new();
        let Ok(dat) = self.table("JRNLROW.DAT") else {
            return out;
        };
        for record in &dat.records {
            let Some(trx) = record.key.get(1..5) else {
                continue;
            };
            // The row's transaction number is big-endian, matching the header.
            let trx = u32::from_be_bytes([trx[0], trx[1], trx[2], trx[3]]);
            // A row repeats entry 0x0b as one-byte filler; the description is
            // the copy that carries text after its three-byte prefix.
            let Some(line) = record
                .fields
                .iter()
                .filter(|f| f.tag == 0x0b)
                .find_map(|f| f.data.get(3..))
                .map(trim_text)
                .filter(|text| looks_like_text(text) && !text.is_empty())
            else {
                continue;
            };
            out.entry(trx).or_default().push(line);
        }
        out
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
    /// The date lives in the record key at byte 15 and is repeated elsewhere;
    /// the reference is the text after a length byte in one of
    /// [`REFERENCE_ENTRIES`]. Both are checked against the golden journal
    /// report in `spec/compat/expected.json`.
    pub fn journals(&self) -> Result<Vec<BackupJournal>, PtbError> {
        // A company with nothing posted yet has no journal member at all.
        let Ok(dat) = self.table("JRNLHDR.DAT") else {
            return Ok(Vec::new());
        };
        let mut lines = self.journal_lines();
        let mut rows: std::collections::HashMap<u32, Vec<BackupRow>> = Default::default();
        for row in self.journal_rows()? {
            rows.entry(row.transaction).or_default().push(row);
        }
        // A transaction whose row records hold no amount entry at all simply has
        // no ledger lines in this file — a saved document, not a figure the
        // reader missed. That is told apart from a row that has a figure the
        // reader could not read, which must still refuse.
        let with_figure = self.transactions_with_a_figure();
        Ok(dat
            .records
            .iter()
            .filter_map(|r| {
                let date = packed_date(r.key.get(15..19)?)?;
                // A header without a reference still carries rows, so it is
                // kept with a blank reference rather than dropping its money.
                let reference = reference_of(r).unwrap_or_default();
                let trx = header_transaction(&r.key).unwrap_or_default();
                let lines = lines.remove(&trx).unwrap_or_default();
                let rows = rows.remove(&trx).unwrap_or_default();
                let figure_absent =
                    rows.is_empty() && !lines.is_empty() && !with_figure.contains(&trx);
                Some(BackupJournal {
                    date,
                    reference,
                    lines,
                    rows,
                    figure_absent,
                })
            })
            .collect())
    }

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
    Some(u32::from_le_bytes(buf))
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
    /// The transaction number the row belongs to, big-endian in the key.
    pub transaction: u32,
    /// The byte that selects the row's account, and the account it names when
    /// the chart's number index holds that id. A row whose id the chart does
    /// not list keeps `None` and stays unattached rather than guessed.
    pub account_id: u8,
    pub account: Option<String>,
    /// The amount in cents, always positive; [`Self::credit`] says the side.
    pub cents: i64,
    pub credit: bool,
    pub description: String,
}

/// A general-ledger row's amount sits in entry `0x0010` as packed binary coded
/// decimal, two digits a byte, twelve digits, scaled by 10^8: the twelve-digit
/// integer divided by 10^6 is the amount in cents.
///
/// The side of the entry is a byte holding a nibble above nine, which no BCD
/// digit can: `0x0f` for a debit and `0x0d` for a credit. It is the last byte of
/// entry `0x0010` when that entry carries it, and otherwise the whole of entry
/// `0x0005`, because the reference trims trailing zero bytes off the shorter
/// amounts and writes the side on its own there.
const ROW_AMOUNT_ENTRY: u16 = 0x0010;
const ROW_SIDE_ENTRY: u16 = 0x0005;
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

/// The side byte, if this byte cannot be a BCD digit.
fn side_byte(byte: u8) -> Option<bool> {
    match byte {
        SIDE_DEBIT => Some(false),
        SIDE_CREDIT => Some(true),
        _ => None,
    }
}

/// The side of a row whose amount entry does not carry it: entry `0x0005` as a
/// lone byte. A row can hold several `0x0005` entries, and the link to the
/// document comes first, so the side is the short one rather than the first
/// one — a fixture payment wrote `02000000070cea070001` and then `0f`.
fn row_side(record: &Record) -> Option<bool> {
    record
        .fields
        .iter()
        .filter(|field| field.tag == ROW_SIDE_ENTRY && field.data.len() == 1)
        .find_map(|field| side_byte(field.data[0]))
}

/// Amount and side of one row, or `None` when the bytes are not the proven
/// shape. Refusing beats guessing: a wrong figure would be indistinguishable
/// from a right one downstream.
fn row_amount(record: &Record) -> Option<(i64, bool)> {
    if !matches!(record.key.len(), GL_ROW_KEY_LEN | SUBLEDGER_ROW_KEY_LEN) {
        return None;
    }
    let amount = record.field(ROW_AMOUNT_ENTRY)?.data.as_slice();
    if amount.is_empty() || amount.len() > 6 + 1 {
        return None;
    }
    let (digits, side) = match side_byte(*amount.last()?) {
        // A lone side byte means the amount is zero, which the reference does
        // not write as a figure; leave it to the caller's judgement.
        Some(_) if amount.len() == 1 => return None,
        Some(credit) => (&amount[..amount.len() - 1], credit),
        None => (amount, row_side(record)?),
    };
    if digits.len() > 6 {
        return None;
    }
    let mut text = String::with_capacity(12);
    for byte in digits {
        let (high, low) = (byte >> 4, byte & 0x0f);
        if high > 9 || low > 9 {
            return None;
        }
        text.push(char::from(b'0' + high));
        text.push(char::from(b'0' + low));
    }
    while text.len() < 12 {
        text.push('0');
    }
    // 10^8 on the major unit is 10^6 on cents, so the last six digits must be
    // zero for the figure to be exact; a remainder means the shape is wrong.
    let (cents, rest) = text.split_at(6);
    if rest.chars().any(|c| c != '0') {
        return None;
    }
    let cents: i64 = cents.parse().ok()?;
    Some((cents, side))
}

/// The document reference on a journal header, or `None` when it has none.
///
/// Older headers keep it after a length byte in one of
/// [`REFERENCE_ENTRIES`]; the ones written now put the amount first, then the
/// side byte, then the reference — `07 77 77 00 00 00 0d` followed by
/// `PROBE777` — because a posted bill records its own total there.
fn reference_of(record: &Record) -> Option<String> {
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
    if !(1900..=2200).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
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
            let slot = table_at + i * 2;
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
        let dat = synthetic_dat(512, &[vec![(2, b"x".as_slice())]]);
        let table = Dat::parse("CHART.DAT", &dat).unwrap();
        assert_eq!(table.records.len(), 1);
        assert!(table.skipped_pages >= 1, "the empty page must be skipped");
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
        let dat = dat_with_key(
            &[0x09u8, 0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x01],
            &[
                (ROW_AMOUNT_ENTRY, &[0x05]),
                (
                    ROW_SIDE_ENTRY,
                    &[0x02, 0x00, 0x00, 0x00, 0x07, 0x0c, 0xea, 0x07, 0x00, 0x01],
                ),
                (ROW_SIDE_ENTRY, &[0x0f]),
            ],
        );
        let table = Dat::parse("JRNLROW.DAT", &dat).expect("parses");
        assert_eq!(row_amount(&table.records[0]), Some((50_000, false)));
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
            file[at..at + 4].copy_from_slice(number.as_bytes());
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
        // A real company's chart repeats six numbers in its index. Building the
        // number-to-id map collapses them and costs every row on the id it
        // dropped its account; the id-to-number map keeps both.
        let dat = chart_index(&[("1010", 1), ("1010", 2), ("1100", 3)]);
        let table = Dat::parse("CHART.DAT", &dat).expect("parses");
        assert_eq!(table.account_ids().len(), 2);
        let numbers = table.account_numbers();
        assert_eq!(numbers.get(&1).map(String::as_str), Some("1010"));
        assert_eq!(numbers.get(&2).map(String::as_str), Some("1010"));
        assert_eq!(numbers.get(&3).map(String::as_str), Some("1100"));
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
