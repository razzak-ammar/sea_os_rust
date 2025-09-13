#!/bin/bash

set -e

BUILD_MODE=debug
TARGET=x86_64-unknown-uefi
EFI_NAME=bootloader.efi
EFI_PATH=target/$TARGET/$BUILD_MODE/$EFI_NAME
BOOTX64=iso/EFI/BOOT/BOOTX64.EFI

#Build
echo "Building $EFI_NAME"
cargo +nightly build -Z build-std=core,compiler_builtins --target $TARGET

#Copy and rename
echo "Copying EFI binary to ISO directory..."
mkdir -p iso/EFI/BOOT
cp "$EFI_PATH" "$BOOTX64"

#run in qemu
echo "Booting QEMU..."
qemu-system-x86_64 \
  -machine q35,accel=tcg \
  -m 512M \
  -bios ./firmware/OVMF_CODE.fd \
  -drive format=raw,file=fat:rw:iso