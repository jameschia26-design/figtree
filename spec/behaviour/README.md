# Behaviour specs

One entry per dialog: the tab order (from the template's control order), the
control inventory, and what is still a gap.

| Field | Meaning |
| --- | --- |
| `tab_order` | Controls in the order Win32 created them, which is the tab ring. Disabled controls are left out. |
| `defaults` | Gap until a VM capture shows the value a field starts with. |
| `validation` | Gap until a capture shows which message a bad entry raises. Wording itself is in `spec/strings.json`. |
| `posting` | Gap until a posted transaction is compared against the reference's reports. |
| `source` | Where the facts came from. |

Regenerate with `python3 tools/spec/behaviour.py`.

Status words follow `AGENTS.md`: `spec` (extracted), `built`, `pass`, `gap`.
