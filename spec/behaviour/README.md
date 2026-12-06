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

## Messages

`messages.json` holds the 692 user-facing messages the reference carries, split
by severity: 361 errors, 34 warnings, 115 information, 182 questions. Each keeps
the resource id it came from and passes through `spec/rebrand.json`, so a
message never names the old vendor. The status is `help-derived`: the wording is
extracted, but which control raises which message is only proven where a capture
shows it.

Regenerate with `python3 tools/spec/messages.py`.

## Observed behaviour

`observed.json` holds what the reference's own screens prove: the defaults a
field starts with, the message a bad entry raises, and what saving does to the
ledger. Each entry names the capture. Nothing is written from memory; a window
that was never opened stays a gap.

## Coverage

`python3 tools/spec/coverage.py` scores every matrix row on the six things the
Phase 2 contract names — screenshot, tab order, defaults, validation wording,
keyboard behaviour, posting effect — and writes `coverage.json` with the gaps
listed by id. Gaps stay gaps until a capture proves them.

## Reachability

`reachability.json` splits the 733 dialog templates into 125 a user can open and
608 that only a running window raises (prompts, wizard pages, pickers). The test
is whether the template's title words appear in a captured menu item, a hub tile
or a captured window title. An internal template still has a tab order and a
keyboard ring from its own resources; its defaults, error wording and posting
effect belong to the window that raises it, so they are marked not applicable
there rather than filled with guesses.

Regenerate with `python3 tools/spec/reachability.py`.
