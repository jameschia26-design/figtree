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

## Open

The chart-of-accounts text fields are not yet located by tag: most payloads in
`CHART.DAT` are binary, and only a handful decode as ASCII. The next step is to
read `ATTRIB.DDF` / `FILE.DDF` from the backup and decode records by the field
offsets the schema gives, rather than by tag. Until that lands the importer
opens a backup read-only, lists its tables with page sizes and record counts,
and reports anything it cannot prove as unread rather than guessing.
