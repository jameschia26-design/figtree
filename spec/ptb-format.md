# `.ptb` backup container — proven facts

Read-only importer notes. Every line here was checked against a backup opened
outside the repository; no company content is recorded, only structure.

| Fact | Evidence |
| --- | --- |
| A `.ptb` is a plain ZIP of `*.DAT` (Btrieve), `*.DDF`, `*.FRM`, `*.rpt`, `*.cac` | 527 members opened with a ZIP reader, every CRC check passing |
| No encryption and no inner compression | member entropy 0.0–0.39 bits/byte; records appear as stored |
| Every `.DAT` begins `46 43` (`FC`) | first two bytes of each data file |
| The page size is a little-endian word at file offset 42, per file | 1536, 2048, 3072, 4096, 8192 all appear; each divides the file length exactly |
| Data pages carry a record count at page offset 14 and a slot table of `u16` offsets at the page end | 85 of 116 pages in one file check out; the rest are header or index pages |
| Slot value `0xffff` marks a free slot | free slots appear in every table's tail |
| A record starts `<number u16><flags u16><key id u16><key length u16><key bytes>` | every slot whose key length stays inside the page parses |
| Data fields follow `<tag u16><flags u8><length u16><bytes>` | the pattern `08 00 00 11 00` + 16-byte GUID occurs throughout |
| Page 0 is the file header page, not a data page | its slot table never validates |
| Index pages use a different header layout | count is not at offset 14 on those pages |

## Dictionary members

| Fact | Evidence |
| --- | --- |
| Every DDF member is deflated inside the ZIP, and there is no encryption | member method 8, flag bits 0 |
| `FILE.DDF` is a name table: a 20-character file name at record offset 4 and a `u32` file id at offset 24, on a 28-byte stride | consecutive rows for a run of tables read cleanly, ids increasing by one |
| `ATTRIB.DDF` holds no field names at all | a printable-run scan over 2.9 MB finds one 5-character run |
| `FIELD.DDF` holds dictionary and index rows (`Xf$`/`Xe$` column names, index segment names) but no per-table column list for most tables | `AccountDescription` appears 7 times, `GLAcntType` never |
| The field list therefore comes from the install CD's own DDFs, already extracted into `spec/schema.json` (94 tables, 8398 fields with offsets) | `Chart` gives `AccountID` at 0, `AccountType` at 16, `AccountDescription` at 18 length 31 |

## Open

The chart-of-accounts text fields are not yet located by tag: most payloads in
`CHART.DAT` are binary, and only a handful decode as ASCII. The next step is to
read `ATTRIB.DDF` / `FILE.DDF` from the backup and decode records by the field
offsets the schema gives, rather than by tag. Until that lands the importer
opens a backup read-only, lists its tables with page sizes and record counts,
and reports anything it cannot prove as unread rather than guessing.

The backup's own record encoding is not yet matched to those offsets: walking a
`CHART.DAT` record as `<tag u16><flags u8><length u16>` reaches only 17 distinct
tags, and reading the schema offsets straight off the record start decodes no
field. The next step is a synthetic backup made in the fixture company, whose
few accounts are known, so the encoding can be solved against known text.

That synthetic backup was made: File > Back Up Company in the fixture company
wrote `fixture.ptb` (about 6.95 MB) into the fixture's company folder. Getting
the file back to the host is what blocks the next step, because the guest has no
network by rule, a hot-plugged USB disk enumerates but never receives a drive
letter, and the Pervasive service refuses to release the shutdown.
