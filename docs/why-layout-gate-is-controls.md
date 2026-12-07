# Why the layout gate is the control inventory, not the pixel overlay

The overlay tool (`figtree-parity diff`) resizes the VM capture to our render and
counts differing pixels. On the General Journal Entry, whose 31 template
controls are all drawn at their extracted positions, it still reports about 18%
different pixels.

That remainder is the reference's own font rendering: XP's bitmap hinting, its
exact face, and the themed 3D edges. None of it can be matched by geometry, and
copying the vendor's fonts is forbidden by the clean-room rules.

So a dialog passes its layout check when
`figtree-parity controls --spec spec/dialogs.json --id <dialog> --inventory <drawn.json>`
reports zero mismatches between the extracted template and what we draw. The
overlay stays as side-by-side evidence: it is printed, attached to the row's
notes, and never used to fail a row. `--gate <percentage>` is available when a
loose pixel ceiling is wanted for a specific comparison.
