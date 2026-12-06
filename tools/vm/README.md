# Windows build/test VM

The Windows 11 image is the `figtree-win11` docker volume, installed once by
dockurr/windows. It exists only to build and run Figtree on Windows; it holds
no company data and no reference material.

## Start it from the installed disk

    docker run -d --name figtree-win11 --device=/dev/kvm --cap-add NET_ADMIN \
      -p 5900:5900 -p 3389:3389 \
      -v figtree-win11:/storage -v /tmp/figtree-share:/shared \
      --entrypoint sh dockurr/windows /shared/tools/vm/win11-qemu.sh

`/tmp/figtree-share` is a copy of this repo without `target/`, `reference/`
and `.git`; the guest sees it as `\\host.lan\Data` and as a drive.

## Build in the guest

Run `bootstrap-win.cmd` from the share (Win+R, `\\host.lan\Data\bootstrap-win.cmd`).
It installs the Rust toolchain if needed, builds the renderer, writes
`build.log` and `out/gj_windows.png` back to the share.

## Reinstalling

If the disk is wiped, delete the volume and start the stock container
(`docker run ... dockurr/windows` with `VERSION=11`) and let the unattended
install finish. Do not interrupt it, and do not remove the ISO from the volume
while it runs: that starts the installer again and reformats the disk.
