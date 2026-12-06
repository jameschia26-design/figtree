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

## Gotchas found the hard way

- Delete `setup.img` from the volume and dockurr will regenerate it on the next
  start, so the installer runs again and wipes `data.img`. Never restart the
  container during or after install unless you accept a reinstall.
- `-drive file=fat:32:rw:/shared` (vvfat) aborts with
  `check_directory_consistency: Assertion 'mapping->mode & MODE_DIRECTORY'` on
  a repo-sized tree. Do not use it.
- The docker SMB share (`\\host.lan\Data`) fails from Windows 11 with
  "Windows cannot access ..." because insecure guest logons are disabled by
  default; enable them or move files with a FAT image instead.
- A FAT image hotplugged through the QEMU monitor works:
  `drive_add 0 if=none,file=/storage/usb.img,format=raw,id=usbdrv` then
  `device_add usb-storage,drive=usbdrv,id=usbfig,bus=xhci.0` (the file must
  exist inside the container, e.g. copied into the `/storage` volume with
  `docker cp`).
- The guest needs the MSVC linker for `cargo build`; `x86_64-pc-windows-gnu`
  has no MinGW toolchain in a stock Windows install. `tools/vm/setup-build.cmd`
  installs VS Build Tools, then Rust (msvc host), then builds.
