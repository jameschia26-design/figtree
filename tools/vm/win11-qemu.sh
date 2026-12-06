#!/bin/sh
# Run the Windows 11 build/test VM from the installed disk only (no ISO).
# Same disk and firmware dockurr installed; only RDP is forwarded to the host.
set -e
exec qemu-system-x86_64 \
  -name figtree-win11 -machine q35,accel=kvm -cpu host -smp 6 -m 6144 \
  -drive if=pflash,format=raw,readonly=on,file=/storage/windows.rom \
  -drive if=pflash,format=raw,file=/storage/windows.vars \
  -boot order=c -device virtio-vga -vnc :0 \
  -device qemu-xhci,id=xhci -device usb-tablet -device usb-kbd \
  -device virtio-scsi-pci,id=s1 \
  -drive file=/storage/data.img,if=none,id=d1,format=raw,cache=none,aio=native \
  -device scsi-hd,drive=d1,bus=s1.0,bootindex=1 \
  -drive file=fat:32:rw:/shared,format=raw,if=none,id=share \
  -device usb-storage,drive=share \
  -netdev user,id=n0,hostfwd=tcp::3389-:3389 -device virtio-net-pci,netdev=n0 \
  -device virtio-rng-pci -rtc base=localtime \
  -global ICH9-LPC.disable_s3=1 -global ICH9-LPC.disable_s4=1
