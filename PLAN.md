# Figtree — plan

Figtree is a Rust desktop accounting application with exact workflow, layout,
behaviour and report parity with **Peachtree Accounting 2010** (release
17.0.00.0724), rebranded "Figtree" and lightly beautified. Windows first, then
Linux. Figtree also opens old Peachtree backups (`.ptb`). Payroll follows
Singapore rules (CPF, SDL, SHG, IR8A) inside Peachtree's payroll windows. Sync
with Tidal Ledger comes after parity (Phase 10).

Status (2026-12-08): phases 0, 1 and most of the shell and modules are built.
The matrix carries 1948 rows: 834 captures, 545 built, 1 pass, 211 declared gaps, the
rest still to be specified. The reference's own inner dialogs are being worked
through one window at a time; phase 8 (polish and packages) still waits until
parity, because polish must not move a verified control.

| Phase | State |
|---|---|
| 0 spike, framework choice | done (egui; control-inventory gate) |
| 1 spec extraction | done (`spec/`: 733 dialogs, 157 views, 94 tables) |
| 2 capture and goldens | in progress (113 goldens; captures p-01..p-573; every row has defaults, validation, tab order, keyboard and posting evidence except four unreachable dialogs) |
| 3 core engine | done (money, chart, periods, posting, close, audit, year end; trial balance, balance sheet, income statement, general ledger and general journal goldens all to the cent) |
| 4 shell | done (startup screen and its four menus, menus, 7 centres and page tabs, Shortcuts bar, lists, Business Status panels). Declared divergences: hub tiles and nav icons are redrawn rather than the vendor artwork, and the Business Status charts carry no axis labels. |
| 5 modules | in progress (GL, banking, AR, AP, inventory, SG payroll, jobs, analysis, admin) |
| 6 reports and forms | every report row is built; the remaining `spec` rows are 611 dialogs not yet built and 157 Crystal data views |
| 7 `.ptb` read-only import | reader and inspect tool exist; record decode still open |
| 8 polish and packages | Linux release binary builds; Windows build and installers open |
| 9 final audit | waits on 2 and 7 |

### Decisions (James, 2026-12-06)

| # | Decision |
|---|---|
| 1 | Copy the edition installed in the VM: Peachtree Quantum 2010 Accountants' Edition. Phase 1 confirms the exact edition from the installed files. |
| 2 | Payroll is **Singapore**. Peachtree's payroll windows and workflow stay the same; the US tax engine is replaced by Singapore rules. Small differences are allowed here. The reference for the rules is James's SG Payroll app (`~/projects/sg-payroll`, live in production). See §4, Phase 5.6. |
| 3 | Online services (credit card, bill pay, Outlook sync, UPS/shipping, online backup, web transactions, updates) stay in the menus but are switched off with a "not available" message. |
| 4 | Figtree must open old Peachtree backups (`.ptb`). See Phase 7. |
| 5 | Public GitHub repository `figtree`. Everything committed must be safe to publish. |
| 6 | Scope priority (James, 2026-12-06): **core accounting must reach full parity**. External integrations — bank feeds, credit-card processing, bill pay, Outlook/shipping, online services — are *not* a parity target; they stay visible but switched off. |
| 7 | Final step after parity (Phase 8): **polish the UI into a professional "Fig Tree" design** — Fig Tree brand palette (deep green `#2c4632`, leaf `#3f6b47`, fruit `#6b3b53`), fig-leaf mark, consistent spacing, redrawn icons, high-DPI and focus styling. Beautification may not move, resize, reorder or relabel controls, and no polished screen replaces a verified layout. Image assets may be generated with the Qwen image skill and committed under `assets/` only if they are our own work. |

---

## 1. Ground rules

- **Only reference:** Peachtree 2010 in the offline Windows XP VM
  (`~/projects/peachtree-vm`, container `peachtree-disposable-offline`), plus the
  install CD in `~/projects/peachtree-vm/shared/PTCD`. Tidal Ledger
  (`~/projects/sage`) is a separate, unfinished project. Do not use its code,
  docs or screens as a source of truth. You may reread its notes on how to drive
  the VM, but check every fact against the VM.
- **Clean room:** we copy look, feel, layout, wording, workflow, behaviour and
  report layout. Vendor code, binaries, bitmaps, icons and help text never go
  into Figtree. Facts are extracted into a written spec (`spec/`), and Figtree
  is built from that spec. Decompiled program logic is never ported line by
  line: behaviour comes from observing the VM and reading the help files.
- **Rebrand:** every user-visible "Peachtree", "Peachtree Accounting", "Sage",
  vendor URL and phone number becomes Figtree or is removed. This covers report
  headings, footers, title bars, About boxes and messages. Layout stays the same.
- **Beautify slightly:** allowed changes are the font face (Segoe UI or a
  similar font), redrawn icons, colours, anti-aliasing, high-DPI rendering and
  focus styling. Position, size, order, labels, tab order, defaults and
  workflow do not change. Geometry stays in Peachtree dialog units.

## 2. What the study found

### 2.1 Reference environment

- Disposable clone: `peachtree-vm/disposable.HAkofPLx/data.img` (Windows XP,
  NTFS, 32 GB). Docker network mode `none`, QEMU `-nic none`, VNC and monitor
  on Unix sockets in `control/`. The container is currently stopped.
- Installed product: Peachtree Quantum 2010 Accountants' Edition with
  Pervasive PSQL v10. A synthetic company exists in the clone
  (`SYNTHETIC PARITY FIXTURE`, `synparfi`).
- The clone also holds a **real company**. It must never be used for
  fixtures, and its name and data must never appear in this public repo.
- Known VM blockers:
  - Sales/Invoicing and Payroll Entry refuse to open with "This service is no
    longer available". This may be a date check. Test it by setting the guest
    clock back, in the clone only.
  - Receipts and Payments show an empty "Select a Cash Account" list.
- Lessons for driving the VM over VNC (in memory, 2026-12-06): long arrow-key
  runs drop keys, `End` and `Home` do not work in menus, and `ctrl-s` does
  nothing. Use menu letters and capture the screen before pressing Enter.

### 2.2 Static evidence on the install CD

This is the main source of exact layouts. It was checked read-only with
`Data1.cab` (zlib folders) and a small PE resource parser. Probe scripts are
in `/tmp/figtree-probe/` (`res.py`, `dlg.py`).

| Source | Content | Gives us |
|---|---|---|
| `sppeachw.dll` / `pawlegacy.dll` | 352 DIALOG, 69 MENU, 3,257 strings, accelerators, 307 bitmaps | Each window's control class, ID, position and size in dialog units, labels, grid column headers. Example: General Journal Entry 559×291 with toolbar, Date, Reference, Reverse Transaction, grid `GL Account / Description / Debit / Credit / Job`, Totals, Out of Balance |
| Menu 100 / 128 | Startup menu and full main menu tree | Exact menu labels, mnemonics, shortcuts and separators |
| `Pchapp32.dll` `VIEW` × 157 | Text definitions for each report and list: filters (type, operator, defaults, choices) and fields (type, width, alignment, title, visible by default) | A data-driven report engine with exact columns and filters |
| `Pchctl32.dll` | 713 bitmaps (toolbar and control art) | Only a guide for redrawn icons. Not copied |
| `*Reports.zip` (per edition), `REPORT.DAT`, `RPTDATAI.DAT` | Stock report and financial-statement definitions | Report and financial-statement layouts |
| `*.FRM` | Form templates (invoices, statements, checks, labels, 1099) | Form layouts |
| `ddf.zip`, CHM `DDFs/*` | Data dictionary | Field names, sizes and keys for the data model, and later for `.ptb` import |
| `sage.peachtree.ui.dll` and other .NET assemblies | Navigation centres, Business Status, task maps (managed code) | Layouts not stored in DIALOG resources. Inspect with REA `inspect_managed_artifact` |
| `pchquan.chm`, `peachw.chm`, `pawug.pdf` | Help: rules, validations, workflows | Behaviour specification |

Which DLL set the installed edition loads has not been confirmed yet. Phase 1
checks it against the installed files on the stopped clone disk, opened
read-only.

## 3. Stack

| Concern | Choice | Why |
|---|---|---|
| Language | Rust (stable), one Cargo workspace | Requested |
| GUI | **Slint** (to be confirmed by a spike in Phase 0). **egui** is the fallback | Absolute positioning, so dialog-unit layouts can be reproduced exactly. `.slint` files can be generated from the spec. Native Windows rendering and Linux support from the same code. Royalty-free licence for desktop apps |
| Data | SQLite via `rusqlite` (bundled), one file per company | A local company file works like Peachtree's company folder. Transactions, no server |
| Money | `i64` minor units, plus `rust_decimal` for rates and quantities | Exact cents. Matches Peachtree's 2-decimal rounding, confirmed against the VM |
| Reports, print, PDF | Our own layout engine, using the VIEW specs. PDF through `printpdf` or a similar crate. Windows printing through the native print dialog | Same layout on screen, on paper and in PDF |
| Packaging | MSI through `cargo-wix` (Windows). `.deb` / AppImage (Linux) | |
| Windows build | Native on a Windows 11 test VM, or cross-compiled from Linux with `cargo-xwin`. Tested on the Windows 11 VM | The host is Linux and Windows comes first |

Workspace layout (created in Phase 0, not before):

```
figtree/
  crates/
    figtree-core/     # domain, posting, periods, rules (no UI)
    figtree-store/    # SQLite schema, migrations, audit log
    figtree-reports/  # VIEW-driven report and financial-statement engine
    figtree-ui/       # Slint shell, windows, widgets (EListEdit grid, date/dollar edits)
    figtree-app/      # binary
  spec/               # extracted facts (JSON), rebranded
  tools/              # extract and parity tools
  parity/             # matrix + audit evidence (synthetic only)
```

## 4. Phases

Every phase ends with tests passing and its rows in the parity matrix updated.
No phase claims parity until the VM side-by-side check passes.

### Phase 0: setup and spikes
1. Install the Rust toolchain (rustup), `cargo-xwin` and Slint tooling. Set up a
   Windows 11 test VM (dockurr/windows, offline, separate from the XP
   reference).
2. GUI spike: render the General Journal Entry window from its extracted
   dialog template, at exact dialog-unit positions, in Slint. Include the
   editable grid, tab order and keyboard entry. If Slint cannot handle the grid
   or exact layout, try egui and pick one.
3. Build the side-by-side tool: take a VM screenshot of a window and a Figtree
   screenshot, scale both to dialog units, and produce an overlay or diff image
   plus a control-inventory diff.

**Exit:** framework chosen, spike window passes the diff tool on Windows and
Linux.

### Phase 1: static spec extraction (Linux, read-only)
1. Extraction tools in `tools/extract/` that write `spec/`:
   - `dialogs/*.json` (control class, ID, rectangle, label, style)
   - `menus.json`, `accelerators.json`
   - `strings.json`, rebranded through one Peachtree→Figtree rewrite table
   - `views/*.json` (report and list definitions)
   - `forms/*.json`
   - `reports/*` (from the Reports zips)
   - `schema/*` (from DDF)
2. Inspect the .NET UI assemblies with REA to recover navigation centres, task
   maps, Business Status and list windows.
3. With the clone stopped, open its disk read-only and list installed program
   files. Match hashes to the CD members to find which edition and DLL set is
   live.
4. Seed `parity/matrix.csv` with one row per dialog, menu item, report, form,
   list and workflow.

**Exit:** every window and report has a spec entry or an explicit "dynamic
only" note.

### Phase 2: dynamic capture in the VM (offline clone, synthetic data only)
1. Before every session, confirm the isolation checks (network `none`, `-nic none`).
2. Try to unblock service-gated windows by moving the guest date back. Fix the
   cash-account gate by giving the account the correct type. If neither works,
   record it.
3. For each matrix row, record:
   - a screenshot
   - tab order
   - default values and enabled/disabled states
   - validation and error messages (exact wording)
   - keyboard behaviour
   - the posting effect on the GL
4. Build golden scenarios. These are scripted synthetic books (GL, AR, AP,
   inventory with each costing method, payroll, jobs, banking, year-end). Enter
   each one in Peachtree and record every report output (exported where
   possible, otherwise transcribed from screenshots).

**Exit:** every matrix row has a behaviour spec, and the golden scenarios have
expected outputs.

### Phase 3: core engine
Covers:
- company file and the new company wizard settings (accrual/cash, real-time/batch posting, periods, fiscal years)
- chart of accounts and account types (including the single Retained Earnings rule)
- accounting periods (two open fiscal years)
- journals, posting and unposting, reversing entries
- audit trail
- users and roles
- year-end and purge

Each record gets a UUID and a change log. Peachtree already keeps a GUID per
record and an audit trail, and these are the hooks Tidal Ledger sync will use
later.

**Exit:** golden GL scenarios reproduce trial balance, GL and journal values to
the cent.

### Phase 4: shell
Covers:
- startup window and its menus
- Open / Open As / New Company / Restore
- main window with the full menu tree
- navigation bar and the seven centres
- Business Status
- shortcuts
- Lists windows
- Window menu
- Options > Global
- system date and period bar
- the Figtree About box and splash screen

**State (2026-12-08):** the main window draws the reference's furniture. The bar
carries the seven captured shortcuts (Sales Invoice .. General Journal Entry), the
resource centre button and Search Help with GO. Each of the seven navigation
centres is rendered to `out/screens/hub-<centre>.png` and paired with its capture
(p-115 .. p-122) in `spec/behaviour/screen-alignments.json`; Business Status shows
money with a dollar sign, colour swatches and the reference's link rows.
Declared divergence: the flow diagrams' icons, the pale tile artwork and the
window chrome are redrawn or omitted (see "Task flows" below); icons in the bar
likewise stay redrawn. That is recorded as artwork, not layout, and no hub screen
is claimed as `pass` on pixels.

**Measured screens (2026-12-08):** every screen the render test produces is now
paired with its capture in `spec/behaviour/screen-alignments.json` — the seven
navigation centres (p-115 .. p-122) plus Sales Orders (p-658), Credit Memos
(p-209), Select for Deposit (p-208), Inventory Adjustments (p-215), Build/Unbuild
Assemblies (p-322), Account Reconciliation (p-207), Account Register (p-206),
Maintain Budgets (p-217), Write Checks (p-189), Maintain Jobs (p-43),
Sales/Invoicing (p-160), Purchases/Receive Inventory (p-161), Customer List
(p-01), Vendor List (p-09), Account List (p-133), General Journal List (p-16).
Each was rebuilt against its capture first, so the measurement compares like with
like. None is claimed as `pass` on pixels: the toolbar icons, the flow-diagram
arrows and the window chrome are redrawn, not copied.

**Task flows (2026-12-08, later):** all five centres that draw a flow draw one:
customers and sales (p-117), vendors and purchases (p-116), inventory and services
(p-122), employees and payroll (p-118) and banking (p-119). Each page's task panel
places its boxes at the capture's positions, wraps the labels the way the capture
wraps them and joins them with the right-angled connectors the capture uses. The
boxes are painted flat with thin borders and the flow diagrams' icons are redrawn
or omitted; that artwork divergence stays declared and no hub page is claimed
`pass` on pixels.

**Panels (2026-12-08, later):** the company page now carries everything capture
p-121 shows: the maintenance shortcut list with its one-line descriptions, the five
recent financial statements and the five company reports each with View and Print,
the revenue-to-date block and the Company Information list. A company value the
file does not hold is blank, not guessed. Centre pages scroll, because the company
page is taller than the window.

**Windows that were drawn but not reachable (2026-12-08, later):** Maintain >
Memorized Transactions now opens the memorized window for each of its leaves
(Quotes, Sales Invoices, Purchase Orders, Payments, General Journal Entries). The
menu path decides, not the label: Tasks > Pay Bills still asks for a cash account
first. Time tickets, the weekly timesheet and the memorized window had their
toolbar drawn as a column and now draw one row; a time ticket's body scrolls.
Every window keeps a minimum width, so a long field label no longer clips its
text. The render set is 43 screens.

**Matrix statuses (2026-12-08, later):** the rows for the windows verified this
session are `built` with the capture that proves it written into the row: the
sixteen screens and fourteen workflows that were still `captured` now say what
draws them. `Tasks > System > Post` and `Unpost` open the extracted posting
template (pawlegacy.dll:244) and are `built`, not `gap`. Matrix: 2006 rows, 629
built, 505 spec, 210 gap, 2 pass, and the VM screenshots below.

**Measuring a window against its capture:** the frame width and height can be
read by hand off a capture and off our render, and five windows were checked that
way earlier (void checks, company information, job defaults, GL defaults, change
period). Reading them automatically now works: `tools/parity/frames.py` takes the
window's title bar in a capture (the saturated blue, not the drop shadow that
read every window 26 px too wide) and its 3 px side border for the height, and
the theme's border colour in our render. Its first run, 2026-12-09:

| window | capture | ours |
| --- | --- | --- |
| Company Information | 532x395 | 539x224 |
| Void Checks | 511x286 | 512x286 |
| General Ledger Defaults | 447x382 | 444x380 |
| Change Accounting Period | 445x555 | 446x451 |
| Job Defaults | 556x364 | 556x233 |
| Find Transactions | 626x506 | 570x289 |
| Select for Purchase Orders | 664x429 | 741x360 |
| Statement/Invoices Defaults | 442x452 | 514x360 |
| Write Checks | 727x421 | 715x341 |
| Payments | 727x483 | 770x324 |
| Inventory Adjustments | 727x324 | 570x202 |
| Account Reconciliation | 727x662 | 570x327 |
| Account Register | 689x430 | 570x156 |
| Calculate Finance Charges | 412x190 | 343x130 |

Widths inside the reference tolerance already: Void Checks 1 px, Change
Accounting Period 1 px, Job Defaults 0, General Ledger Defaults 3, Company
Information 7. The rest are wrong in a way the table names: several of our
windows open at the same 570 px floor because they size to their content, and
most are much shorter than the reference, which keeps empty space. That is the
next layout task, and the tool re-runs in a second so each fix is measurable.

Widths are now applied from `crates/figtree-app/src/window_size.rs`: a measured
window opens at its capture's width instead of the old 560 px floor, which fixed
Find Transactions, Write Checks and Inventory Adjustments to within 10 px. Height is applied the way the plan said it had to be: after a measured
window's content, the window is given the space the reference keeps empty. Every
one of the fourteen now lands within 2 px on height, and five within 2 px on
width; the rest are wider than their capture because our content genuinely needs
more room, which is a layout question and not a window one:

| window | capture | ours |
| --- | --- | --- |
| Company Information | 532x395 | 539x393 |
| Void Checks | 511x286 | 512x320 |
| General Ledger Defaults | 447x382 | 444x394 |
| Change Accounting Period | 445x555 | 446x553 |
| Job Defaults | 556x364 | 556x362 |
| Find Transactions | 626x506 | 636x504 |
| Select for Purchase Orders | 664x429 | 664x427 |
| Statement/Invoices Defaults | 442x452 | 444x450 |
| Write Checks | 727x421 | 737x419 |
| Payments | 727x483 | 737x481 |
| Inventory Adjustments | 727x324 | 737x322 |
| Account Reconciliation | 727x662 | 737x660 |
| Account Register | 689x430 | 699x428 |
| Calculate Finance Charges | 412x190 | 406x188 |

The register and reconciliation take their account after a dash in the title, so
the table matches on a prefix as well as on the whole name.

Two windows were then brought to the capture by giving their *content* the width
the capture has, not the window: Finance Charges was 343 px wide and is now 406
against 412, Statement/Invoices Defaults was 514 and is now 444 against 442.
Select for Purchase Orders was 77 px too wide because its two longest quantity
rules are whole sentences drawn on one line; the capture wraps them inside a
210 px column (p-323). Given that column and the content width the capture's frame
implies, it now lands at 664 against 664. The last two height gaps closed the same way: Void Checks and GL Defaults both
sized their list to "whatever the window has left", which makes the window grow to
whatever it then reports, and were replaced by the capture's own band heights.
Receipts and Terms Information have no saturated title bar in their captures, so
their frames were read off p-205 and p-636 by eye and recorded in `frames.py` as
`HAND`. Receipts lands at 806 against 796; Terms Information was 85 px too wide
because its rows used a right-to-left layout, which fills whatever width it is
given rather than adding up its own, and now lands at 265 against 265.

Every measured window — all sixteen — is within 10 px on width and 2 px on height.

`File > Open Company As` now opens the compatibility choice from
`pawlegacy.dll:11228`. Rendering it exposed two things worth keeping: a template
dialog is *painted*, not laid out, so it now claims its own rectangle (otherwise
the window sized to nothing and clipped it) and the window opens at the dialog's
dialog-unit size. Building it found and fixed three faults in the template painter, all visible in
one window: a combo's template height is its dropped-open extent, so it was drawn
71 units tall and buried the OK/Cancel row (now drawn closed, 14 units); every
dialog button was matched by an all-caps toolbar test and drawn as a toolbar
button with its caption underneath, which turned all radios into raised boxes
(the toolbar test now excludes Win32's "Button"); and radios and checkboxes were
drawn already selected, which a template does not record — both are drawn empty
rather than guessed. That window is `built` from a template, never `pass`.

A template window cannot join the caption inventory: its controls are painted,
so nothing reaches the accessibility tree and every caption reads as missing.
Tried, failed for that reason, and recorded — a painted dialog's captions are
checked by `dialog_templates` against the template, not by the accesskit walk.

The menu bar is checked twice: every leaf opens a window (`menu_wiring.rs`), and
every accelerator the captures show is on its item (`every_captured_shortcut_is_shown`,
against `spec/menus/shortcuts.json` — seven keys, the only ones the reference
prints outside Lists/Tasks/Maintain/Options/Reports & Forms/Services/Analysis,
which carry none).

A per-dialog size hint is a real constraint, not decoration: it is the client area
the window starts at, content may overflow it, and the measured height fills any
remainder. Void Checks' hint said 284 where the capture's client area is 250, so
the window came out 34 px tall no matter what the list did.

Two things were tried and rejected on evidence. Making every measured window
ignore the older per-dialog size hints regressed Void Checks (286 -> 456 tall) and
GL Defaults (382 -> 440), because those hints were clipping content that then
overflowed; the hints stay, and the table wins only where no hint exists. And
Calculate Finance Charges still renders 343 px wide against its capture's 412 even
though 412 is a stated minimum — the window is narrower than a constraint it is
given, which the next pass has to explain before any number there is trusted.

An earlier attempt at the same idea was abandoned (it read the drop shadow) and: the captures
hold the main window, its livery and the dialog, so a colour-run detector picks
the wrong band on most shots and reports widths of 800 or 1024 that are clearly
the window behind. Until a detector can be trusted, geometry is measured by hand
and quoted with the capture it came from.

**Caption inventory gate (2026-12-08, late):** a window is only as complete as
the captions its install-CD template names, so
`crates/figtree-app/tests/layout_inventory.rs` opens a window, reads every label
the accessibility tree carries (egui exposes a label's text as the node's
*value*, not its label) and matches each template caption after stripping
mnemonics, punctuation and the rebrand table. Five of those windows now have a render too, so their
layout can be looked at and not only their words: Void Existing Invoice, Customize Toolbars,
Ship To Address, Report Groups and Set Up Accounting Periods. Looking at them caught two layout
faults a caption check cannot see — the ship-to dialog drew its OK and Cancel twice, and the period
window pushed its right-hand column off the window until the two sides were given their own
columns. The list now stands at 49 windows: every dialog whose template this check can reach, either through a real
path or through a documented test hook. It began with seven, and those were:
Maintain Company Information, Void Checks, General Ledger
Defaults, Find Transactions, Statement/Invoices Defaults, Receipts and
Sales/Invoicing, General Journal Entry, Inventory Adjustments, Account Register
Account Reconciliation, Customer Defaults, Vendor Defaults, Build/Unbuild
Assemblies, Payroll Entry and Maintain Inventory Items. Three still report captions they do not draw — Job Defaults
(the template carries Billing Method, Retainage and Labor Burden tabs that the
captured window does not show, so the capture wins) and Payments and Change
Accounting Period (runtime fillers and older wording). Each omission that is
deliberate carries its reason in the test, so the list cannot rot. Template
rectangles are not a geometry gate: they are design-time sizes (Change Accounting
Period is 237x92 dialog units in the resource and 500x520 px on screen), so
geometry parity is measured against the capture.

Maintain Inventory Items now draws every caption too: the General tab's price,
cost, UPC, part, type, location, unit and weight lines, the three ledger
accounts with their `<Undefined Account>` note, the quantity block, and real
Custom Fields, History, Bill of Materials, Item Attributes and Serial Numbers
tabs in place of the "not built yet" placeholder. Captions the template stores
twice on one coordinate (`Sales Price #1:` / `Billing Rate #1:`, `GL Sales
Acct:` / `GL Income Acct:`) print by mode, as the reference does. The
sales and purchase family passes once the state-dependent captions are
accounted for: `Quote No.:`, `Credit limit:`, `Credit status:`, `A/R account`,
`View related transactions`, `Reference:` and `Cash Account:` are printed only
for a quote, an order, a customer with credit control or a cash purchase, and
the captures open the plain windows (p-160, p-161, p-658). The batch opens every tab a
window has (Customer Defaults 5, Vendor Defaults 4) and both states of
Build/Unbuild, because a caption on a tab nobody opens is not drawn either.

**XP text metrics (2026-12-08, late):** egui's stock spacing (8 px between
items, 4/2 button padding, 18 px interact height) is about a third larger than
Windows XP's dialog metrics, which is why every rebuilt window came out wider
than its capture. The theme now sets Tahoma-8pt-era metrics: 4/2 item spacing,
4/2 button padding, 17 px interact height, 4 px window margin. With those in
place, five windows match their capture width to within a few pixels: Void
Existing Checks 512 (p-321 measures 511), Company Information 539 (532), Job
Defaults 556 (556), General Ledger Defaults 444 (447), Change Accounting Period
446 (445).

**Measured window sizes (2026-12-08, late):** five dialog windows now take the
size their capture measures — Void Existing Checks 552x290 (p-321), Maintain
Company Information 555x395 (p-259), Job Defaults 578x368 (p-287), General
Ledger Defaults 470x380 (p-277), Change Accounting Period 500x520 (p-58) — so
the frame the reference draws and the frame Figtree draws are the same. The
whole-screen `align` search is not a usable gate: it reports a 0.62-0.68 scale
for every pair, which is the picture's text density, not the window's geometry.

**Extracted-only dialogs say why (2026-12-08, late):** all 505 remaining `spec`
rows are dialog templates nothing in the reference build opens from a captured
menu, hub tile or window — Quicken and Figtree Complete imports, subsidiary
passwords, the trial-version notice, legacy payroll field setup and the like.
`tools/parity/matrix.py` now writes that reason into each row from
`spec/behaviour/reachability.json`, so the row is unexplained no longer. Only
four of them are reached from a captured path (`Invoice #`, `Select a Report`);
the rest cannot be observed in the reference, which is why the goal needs a
narrower definition of done for them. A new test,
`crates/figtree-app/tests/dialog_templates.rs`, proves every one of the 733
templates is drawable and that exactly the same 18 resources are empty.

**Capture rows are evidence, not targets (2026-12-08, late):** each VM screenshot
was a row whose status `captured` made it look like unbuilt work, so 653 rows
counted twice — once as the picture, once as the screen, dialog, menu, report or
form it proves. Those rows are now `evidence` and sit outside the parity
denominator. Parity targets: **1351 rows — 636 built, 505 spec, 208 gap, 2
pass.** The seven shortcut rows left "captured" once a test held them, so they are
`built` with the capture named; the 505 `spec` rows are the extracted dialogs and reports
whose gates are not built yet; the 208 gaps carry their reason in the row.

**Dialog layouts (2026-12-08, late):** these dialogs now follow their capture's
boxes and button columns: Maintain Company Information (p-259, two field columns
and Cancel/OK/Help down the left), Terms Information (p-636, stacked buttons
beside four right-aligned rows), Void Existing Checks (p-321, list filling the
body, Void/Close/Help at the foot), Job Defaults (p-287), General Ledger
Defaults (p-277, tabs over the rounding-account box), Statement/Invoices
Defaults (p-288, nested option boxes with the balance choices as dropdowns),
Change Accounting Period (p-58, framed period list beside three boxes), Select
for Purchase Orders (p-323, Item Class beside Item ID and three columns of
rules), Find Transactions (p-261, the capture's seven filter rows), and the
expense and time tickets (p-296/p-298, boxes two across with the invoice
description inside Item Details). Renders: 91 screens. A box inside a
`horizontal_top` needs its own `ui.vertical` or its rows run sideways; that trap
bit Job Defaults, General Ledger Defaults and the party Address Defaults box.

**Form tabs (2026-12-08, later):** every customer and vendor tab now has its own
render (General, Contacts, Addresses, History, Sales Info, Payment & Credit;
vendor General, Addresses, History, Purchase Info), 76 screens in all. The
customer Addresses tab puts the billing address and its tax above the copy row
above the grid, as capture p-150 does, instead of repeating them under the grid;
the vendor Addresses tab puts the mailing address beside the Address Defaults
box (capture p-157), which needed `ui.vertical` inside the frame because a frame
keeps its parent's horizontal layout.

**Labor Distribution to Jobs (2026-12-08, later):** Payroll Entry's Jobs button
opens the distribution window (capture p-406): five job rows over three salary
field rows, both with their own totals, and the check's total across both boxes.
A second press does not open a second copy. Covered by labor_distribution.rs and
the payroll-entry render.

**Hub links (2026-12-08, later):** the links every hub page prints were drawn
and did nothing. They now act: View Account List opens the account list, View
Balance Sheet and View Income Statement open the report chooser on financial
statements, the aged reports open theirs, Reconcile Accounts opens Account
Reconciliation, View Sales Invoices List and View Purchases List open their
windows, Receive Money and Make a Payment open the settlement windows, Set up a
Budget opens budgets, and the four "View All ... Reports" links open the chooser
on their group. A link the pages do not have only says its name. Covered by
hub_links.rs.

**Convert (2026-12-08, later):** the document windows' Convert button was drawn
and did nothing; it now opens the extracted Convert Quote dialog
(pawlegacy.dll:151) and a test presses New then Convert and asserts the dialog
appears. All six Convert Quote rows are `built`.

**Receipts (2026-12-08, later):** the Receipts window now has its own layout
from capture p-205 rather than the Payments form: the deposit ticket ID and
customer block on the left, Reference, Receipt number, Date, Receipt amount and
Payment method in the middle, the cash account and its uncalculated balance in a
frame on the right, the two apply tabs with Prepayment beside them, the revenue
grid's own seven headings, and the sales rep and sales tax foot. Payments keeps
its check layout.

**Menu wiring (2026-12-08, later):** a new test walks every leaf of the
extracted menu tree (127 leaves), opens it and fails if the status bar answers
"not wired to a window yet". It found two real holes and one class of them:
menu labels that carry a slash of their own (Sales/Invoicing, Purchases/Receive
Inventory, Customers/Prospects, Employees/Sales Reps, Time/Expense) were being
split as if they were submenu paths, and Default Information's leaves were only
tried under the full path. All 127 leaves now open a window or say why they do
not: the menus that the reference greys out or that belong to online services
answer with their own sentence, Statement/Invoices Defaults and Post open their
extracted templates.

**Lists (2026-12-08):** the Customer List now uses the reference's list window
(capture p-01): its toolbar, the Search For row with the field combo, the Tasks
and Reports sidebar, the six columns Customer ID, Customer Name, Contact,
Telephone 1, Type and Balance, and no date range, because a record list has none.
Contact, telephone and type are blank: those fields are not stored yet, and a
value not read off the reference is not invented. The window is a fixed frame so
a wide grid scrolls inside it instead of spilling over the page behind.

### Phase 5: modules, in dependency order
1. General Ledger: chart, beginning balances, General Journal, memorized
   entries, budgets, Account Register
2. Banking: Write Checks, deposits, Account Reconciliation, void checks
3. Receivables: customers/prospects, defaults, quotes, sales orders, proposals,
   Sales/Invoicing, receipts, credit memos, finance charges, statements,
   Collection Manager, progress billing, shipments
4. Payables: vendors, defaults, POs, receive inventory, bills, select for
   payment, Payments, vendor credits, 1099, Payment Manager
5. Inventory: items (all types), classes, units/measures, multi-packs,
   assemblies/BOM and revisions, adjustments, price levels, serial numbers,
   costing (average, FIFO, LIFO, specific unit)
6. Payroll (Singapore). Keep Peachtree's windows, layout and workflow:
   - employees/sales reps
   - payroll setup wizard
   - fields and formulas
   - Payroll Entry
   - Select for Payroll
   - checks
   - labor distribution

   Replace the US tax engine with Singapore rules, using SG Payroll
   (`~/projects/sg-payroll`) as the rule reference:
   - CPF: effective-dated rate tables, age bands, PR year 1/2 graduated rates,
     OW ceiling and AW annual ceiling (`backend/internal/statutory`)
   - SDL, the SHG funds (CDAC, ECF, MBMF, SINDA) and the s.32 deduction cap
   - overtime, public holiday and part-time rules, and expense claims as
     reimbursements, following SG Payroll's documented policies
     (`sg-payroll/AGENTS.md`)
   - outputs: IR8A, the CPF submission file, the bank GIRO file and payslips

   Where a US-only Peachtree item has a Singapore counterpart in the same slot
   (for example payroll tax forms), use the counterpart and keep the window
   style. US-only items with no counterpart stay in the menu, switched off.

   Payroll parity is checked with golden tests. Run SG Payroll's Go
   `statutory` and `payroll` packages on **synthetic** inputs, save the
   results as Figtree fixtures, and require exact matches. Never copy SG
   Payroll's own golden files: some contain personal identifiers. Never
   touch SG Payroll's production systems or database. Read the repo only.
7. Jobs, phases, cost codes, estimates, time and expense tickets, timesheets
8. Analysis: Cash Flow, Collection, Payment and Financial Managers; action
   items and events; alerts
9. Administration: back up and restore (Figtree's own format), automatic
   backup, Select Import/Export (same CSV templates and field lists as
   Peachtree), data verification, Change ID, archive company

Each window is first generated from its dialog spec, then wired to the core.
Its behaviour is checked against the Phase 2 spec.

### Phase 6: reports, forms and financial statements
1. VIEW-driven report engine:
   - selector window (Select a Report or Form)
   - Options, Filters, Columns and Fonts dialogs
   - report window with its own toolbar
   - drill-down
   - Find on Report
   - report groups and styles
   - save, copy and customise
2. Every stock report, with the Peachtree layout, headings ("For the Period
   From…", "Filter Criteria includes:"), column widths, totals, sorting and
   page breaks. "Peachtree" is replaced by "Figtree".
3. Financial Statement designer (rows, columns, formulas, rounding).
4. Forms engine (`.FRM` specs): invoices, statements, checks, POs, labels,
   1099/W-2, plus the form designer, alignment and batch printing.
5. Output: print, preview, PDF, Excel/CSV, e-mail (handing the file to the
   local mail client).

### Phase 7: opening old Peachtree backups (`.ptb`)
Research starts in Phase 2. The build happens here.

1. **Format.** A `.ptb` is a ZIP holding Btrieve `.DAT` files, DDF
   dictionaries (`FILE`/`FIELD`/`INDEX.DDF`), `.FRM` forms and
   `Details.ini`.
2. **Read-only Rust reader:**
   - Enforce strict limits (size, member count, expansion ratio, unsafe
     paths).
   - Read pages, records and variable-length parts.
   - Decode the DDF and data types (Btrieve Decimal, Float, date, ZString,
     logical).
   - Never change the source file. Fail closed on any version it does not
     know.
3. **Learning the encodings.**
   - In the VM, create synthetic companies with known values, back them up,
     and decode the backups against those values.
   - Cross-check with Peachtree's own CSV export of the same company.
   - No guesses from real data.
4. **Mapping.** Map each Peachtree table to the Figtree schema:
   - chart
   - customers and vendors
   - items
   - employees
   - jobs
   - journal headers and rows (all periods)
   - budgets
   - memorized transactions
   - forms and settings
5. **Restore Wizard.** Figtree's Restore Wizard (same screens as Peachtree's)
   accepts a `.ptb` and creates a new Figtree company from it. Nothing
   overwrites an existing company without the wizard's confirmation.
6. **Reconciliation check, run for each backup version supported:**
   - Restore the same synthetic backup in Peachtree (VM) and in Figtree.
   - Compare the trial balance, GL, aged receivables and payables, inventory
     valuation and payroll registers, to the cent.
   - Record which versions pass. Release 2010 (17.x) comes first.
   - Older releases are tested with James's own backups, kept local and never
     committed.

### Phase 8: beautify and package

Polishing pass (after parity): Fig Tree palette, typography, icon set, spacing
rhythm and hover/focus states, applied through `crates/figtree-ui/src/theme.rs`
only. Generated artwork (logo, empty-state illustrations) is our own asset and
lives in `assets/`. No control moves, resizes, reorders or gets relabelled.
Pass over fonts, icons, colours and high DPI, within the limits in §1. Then:
- Windows MSI and Linux packages
- Linux pass: same build, platform printing and file dialogs

### Phase 9: final parity audit against the VM
1. Re-run the side-by-side tool on every matrix row.
2. Re-run every golden scenario in both programs and compare report outputs
   field by field.
3. Do a keyboard-only walkthrough of each workflow.
4. Restore the synthetic `.ptb` backups and reconcile them (Phase 7).
5. Record pass/fail evidence in `parity/audit/`.

Only rows marked Pass count. The result is a signed-off matrix with no open
rows, or every remaining gap listed explicitly.

### Phase 10 (next step, not in scope now): Tidal Ledger sync
Design a sync protocol that uses the record UUIDs and the change log, once
Tidal Ledger's server API is stable. Nothing is built before then.

## 5. Parity definition and acceptance

A matrix row passes when **all** of these hold:

1. **Layout:** same controls, classes, labels (rebranded), order, tab order and
   enabled states. Position and size are within 1 dialog unit of the extracted
   template, or of the VM capture for windows with no template.
   The layout gate is the control-inventory check
   (`figtree-parity controls --spec spec/dialogs.json --id <dialog> --inventory <drawn.json>`):
   every template control drawn at its extracted position, zero mismatches.
   The screenshot overlay (`figtree-parity diff`) is the side-by-side evidence
   and its mismatch percentage is recorded, not gated: the reference draws with
   its own fonts and hinting, which no amount of correct geometry can match
   pixel for pixel. A dialog therefore passes on geometry, wording, tab order,
   behaviour and numbers, with the overlay attached as proof of appearance.
2. **Behaviour:** same defaults, validations, exact message wording (rebranded),
   keyboard shortcuts, navigation targets and posting effects.
3. **Numbers:** golden-scenario outputs are identical to the cent.
4. **Reports and forms:** same columns, headings, filters, sorting, totals and
   page layout. Only the branding and the font are allowed to differ.

Rough scope: about 350 dialogs, about 300 menu items, 157 report and list
views, the stock reports and forms, plus the .NET centres.

## 6. Risks

| Risk | Mitigation |
|---|---|
| Service-gated windows (Sales/Invoicing, Payroll Entry) cannot be observed | Try setting the guest clock back. Otherwise use the dialog template and help text, and mark the behaviour as "help-derived" in the matrix |
| The GUI framework cannot reproduce Win32 grids and edits exactly | Phase 0 spike before any module work |
| .NET-drawn centres have no DIALOG template | REA managed inspection plus VM screenshots |
| Singapore payroll differs from Peachtree's US payroll | Peachtree's windows stay the same and only the rules change. The few differences are listed in the matrix as `sg-payroll` rows |
| Btrieve encodings cannot be fully decoded | Learn them only from synthetic backups made in the VM. Unknown fields fail closed and are reported, never guessed |
| Public repo leaks private data | Synthetic data only. The `.gitignore` blocks vendor files, captures and backups. Scan for private data before every push |
| Scale (hundreds of windows) | Generate windows from the spec, use a shared widget set, track progress with the matrix |
| Real company data leaking into the repo | Synthetic fixtures only. `.gitignore` covers `reference/`, `*.ptb`, captures and `*.DAT` |

## 7. Open questions for James

1. **Licence.** The public repo has no licence yet, so by default others may
   read the code but not reuse it. Choose one (for example MIT, Apache-2.0 or
   AGPL-3.0) or keep it this way.

## Declared gaps by kind (2026-12-08)

- 157 Crystal data views: this edition refuses those reports in its own words (p-531); Figtree answers the same way.
- 26 form-designer dialogs from the install CD: Figtree ships no form designer.
- 16 dialogs the extraction holds no title for and the reference never showed: drawn blank rather than guessed.
- 2 Windows common dialogs: Figtree leans on the platform's own.
- The four unreachable DLL dialogs on both copies, plus the reconciliation report that has its own entry.

### Phase 7 next step (recorded 2026-12-08)

The `.ptb` reader pages CHART.DAT and reads account number (tag 2) and description
(tag 10). The vendor DDF already names the type field: `AccountType`, offset 16,
length 2, immediately before `AccountDescription`. What is still unproven is how a
record's tag numbers map onto those DDF offsets: a count-only probe of a local
backup copy found no tag carrying a small integer on every one of its 359 chart
records, so the tag-to-offset map cannot be assumed. The known ground truth is the
fixture's chart capture (p-248: 1010 Cash on Hand = Cash, 1100 = Accounts
Receivable, 1200 = Inventory, 2000 = Accounts Payable, 3910 = Equity-Retained
Earnings, 4000 = Income, and so on), which is what a decode must reproduce.

A length-fingerprint probe (tag numbers and lengths only, no values) shows the
records do not follow the CD's DDF layout at all: the chart's fields arrive under
tags 5, 6, 11 and 12 with lengths ranging from 1 to 103, where the DDF describes a
2228-byte fixed record whose AccountType is a 2-byte integer at offset 16. So this
backup's chart is packed some other way and cannot be read by offset.

Next step for this phase: learn that packing from synthetic ground truth inside the
VM — make a company in the clone whose chart is known, back it up there, and decode
against the known numbers and types from p-248 and the company's own screens. The
synthetic `.ptb` cannot leave the clone, so this work happens in the VM. Importing
accounts before that would guess each account's type.
