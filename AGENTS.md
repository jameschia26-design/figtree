# Figtree — agent rules

Rust desktop accounting app with exact parity with **Peachtree Accounting 2010**
(17.0.00.0724, Quantum Accountants' Edition as installed in the VM), rebranded
**Figtree**. Windows first, Linux second. The full plan is in `PLAN.md`; read it
before starting work.

**This repo is public** (`github.com/jameschia26-design/figtree`). Commit only
what is safe to publish.

## Reference: the only source of truth
- The reference is **Peachtree 2010 in the offline XP VM**
  (`~/projects/peachtree-vm`, container `peachtree-disposable-offline`) and its
  install CD (`~/projects/peachtree-vm/shared/PTCD`).
- **Tidal Ledger (`~/projects/sage`) is NOT a reference.** It is a separate,
  unfinished project. Do not copy its code, screens or parity docs, and do not
  trust them. Reading its VM-driving notes is fine; check every fact against
  the VM yourself. Never edit that repo.
- Sync with Tidal Ledger is Phase 10 (later). Until then: give every record a
  UUID and write a change log. Build no sync code.
- **Payroll is Singapore.** Keep Peachtree's payroll windows and workflow, and
  take the rules (CPF, SDL, SHG, deduction cap, OT/PH, IR8A, GIRO) from SG
  Payroll (`~/projects/sg-payroll`, live in production).
  - Read that repo only. Never touch its production API, database or deploys,
    and never read its `.env`.
  - Do not copy its golden files: some hold personal identifiers. Make
    synthetic goldens by running its Go packages on made-up inputs.
- **Online services** stay in the menus, switched off with a "not available"
  message.
- **Old Peachtree backups (`.ptb`)** must open in Figtree, through the Restore
  Wizard and read-only.
  - Read `PEACHTREEDECODE.md` before writing any Btrieve or `.ptb` reader. It
    records the page format, RLE fragment encoding, proven record offsets,
    BCD decimal encoding and dedupe keys. Cross-check every offset against a
    synthetic backup you make in the VM before relying on it.
  - The document also states what is **not** solved: CHART records split across
    fragments have an unknown 6-byte prefix. Do not emit CHART period balances
    from split records; derive period movements from `JRNLROW` and state that
    opening balances are not imported.
  - Learn and verify the Btrieve encodings from synthetic backups made in the
    VM. The reference document came from a real backup supplied by the owner;
    it contains no company data, but it is evidence, not a test fixture.
  - Fail closed on anything unknown.
  - Real backups are for local tests only and are never committed.

## Clean room (MUST)
- Copy look, layout, wording, workflow, behaviour and report layouts.
- Never ship vendor binaries, bitmaps, icons, fonts, help text or decompiled
  code. Extract facts into `spec/` (JSON), then build from the spec. Behaviour
  comes from observing the VM and reading the help, not from porting
  disassembly.
- Rebrand everything the user sees: "Peachtree", "Peachtree Accounting",
  "Sage" become "Figtree". Remove vendor URLs and phone numbers. This includes
  report headers, footers and every message. All rewrites go through one table:
  `spec/rebrand.json`.
- "Beautify slightly" means font, redrawn icons, colour, anti-aliasing, high
  DPI and focus styling only. Never change position, size, order, labels, tab
  order, defaults or workflow.

## VM safety (MUST)
- Before every VM session, check that `docker inspect` shows network mode
  `none` with no published ports, and that QEMU runs with `-nic none`. If
  either check fails, stop.
- Never add network access, never run Windows Update or Peachtree Update, and
  never force a shutdown while Pervasive has open connections.
- Work only in the disposable clone. Never touch the original backup
  `shared/*.ptb`.
- Use only the synthetic company. The clone also holds a real company: never
  open it to make fixtures, and never put its name, figures or screenshots in
  this repo, logs or chat.
- Mount the clone disk on the host read-only, and only while the container is
  stopped.
- VNC input: use menu letters, not long arrow-key runs. Capture the screen
  before pressing Enter. `ctrl-s` does nothing; save is File > Save.

## Evidence and parity
- Every window, menu, report and form has a row in `parity/matrix.csv`. The
  source column must name the dialog ID, VIEW name, CHM topic or capture
  file.
- Status words: `spec` (extracted), `built`, `pass` (VM side-by-side plus
  behaviour plus golden numbers), `gap` (with the reason).
- Only `pass` counts as parity. Never claim parity without a VM comparison.
- Mark anything taken from help text or templates but not observed in the VM
  as `help-derived`.
- Pass tolerances are in `PLAN.md` §5: geometry within 1 dialog unit, numbers
  exact to the cent, and messages word for word apart from the rebrand.
- Golden scenarios and fixtures are synthetic only.

## Code
- One Cargo workspace (`crates/figtree-*`), laid out as in `PLAN.md` §3.
- Money is stored as `i64` cents and rates as `rust_decimal`. Never use floats
  for amounts.
- SQLite with one file per company. Every write runs in a transaction and adds
  an audit row.
- Generate UI layout from `spec/dialogs`. Do not place controls by hand when a
  template exists.
- Before a commit, `cargo fmt`, `cargo clippy -D warnings` and `cargo test`
  must pass.
- Raw extraction output (`reference/`), captures, `*.ptb`, `*.DAT` and vendor
  files are gitignored and never committed.

## Workflow rules (inherited, MUST)
- No `git push`, deploy, or production or config change without James's
  explicit go-ahead for that exact action. Before any push to this public
  repo, scan the diff for private data: real company names, people, NRIC/FIN
  numbers, `.ptb`/`.DAT` files, captures and secrets. Local commits are fine once work is
  approved.
- Subagents run through Pi; the Google Antigravity CLI (`agy`, via the `agy` pi
  tool) is also allowed as James approved it. Pass these rules on to every
  delegated agent, including `agy` tasks.
- End every task with a short plain-language summary with no jargon.
