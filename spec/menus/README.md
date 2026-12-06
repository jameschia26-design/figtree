# Menu transcriptions

`app.json` holds menu trees transcribed from the synthetic-fixture captures in
`~/projects/peachtree-vm/captures/p-*.png`. No vendor files or images are
copied here.

| Menu | Source | Status |
|---|---|---|
| Tasks | `p-27-tasks-menu-clean.png` | transcribed; submenus not captured |
| File, Edit, Lists, Maintain, Analysis, Options, Reports & Forms, Services, Window, Help | not captured yet | `captured: false` |

Submenus marked `captured: false` still need their own capture; the raw
resource extraction in `spec/menus.json` is incomplete because the reference
MENU resources are not byte-exact MENUITEMTEMPLATEs.
