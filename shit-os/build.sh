#!/bin/bash
set -e

GREEN='\033[0;32m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo -e "${BOLD}${CYAN}==> ShitOS ISO Builder${NC}"

for tool in xorriso mformat mcopy mmd dd; do
    if ! command -v "$tool" &>/dev/null; then
        echo "Missing: $tool  ->  sudo apt install xorriso mtools"
        exit 1
    fi
done

echo -e "${GREEN}==> Building bootloader...${NC}"
(cd "$SCRIPT_DIR/bootloader" && \
    cargo +nightly build --release \
        --target x86_64-unknown-uefi \
        -Z build-std=core,compiler_builtins,alloc \
        -Z build-std-features=compiler-builtins-mem)

echo -e "${GREEN}==> Building kernel...${NC}"
(cd "$SCRIPT_DIR/kernel" && \
    cargo +nightly build --release \
        --target "$SCRIPT_DIR/kernel/x86_64-shit_os.json" \
        -Z build-std=core,compiler_builtins,alloc \
        -Z build-std-features=compiler-builtins-mem \
        -Z unstable-options \
        -Z json-target-spec)

echo -e "${GREEN}==> Assembling ISO layout...${NC}"
rm -rf "$SCRIPT_DIR/isoroot"
mkdir -p "$SCRIPT_DIR/isoroot/EFI/BOOT"

cp "$SCRIPT_DIR/target/x86_64-unknown-uefi/release/bootloader.efi" \
   "$SCRIPT_DIR/isoroot/EFI/BOOT/BOOTX64.EFI"

# Copy kernel ELF — bootloader parses it
cp "$SCRIPT_DIR/target/x86_64-shit_os/release/kernel" \
   "$SCRIPT_DIR/isoroot/kernel.bin"

echo -e "${GREEN}==> Creating EFI system partition image...${NC}"
ESP="$SCRIPT_DIR/isoroot/efi.img"
dd if=/dev/zero of="$ESP" bs=512 count=93750 2>/dev/null
mformat -i "$ESP" -F ::
mmd    -i "$ESP" ::/EFI
mmd    -i "$ESP" ::/EFI/BOOT
mcopy  -i "$ESP" "$SCRIPT_DIR/isoroot/EFI/BOOT/BOOTX64.EFI" ::/EFI/BOOT/BOOTX64.EFI
mcopy  -i "$ESP" "$SCRIPT_DIR/isoroot/kernel.bin"            ::/kernel.bin

echo -e "${GREEN}==> Building ISO...${NC}"
xorriso -as mkisofs \
    -o "$SCRIPT_DIR/shit-os.iso" \
    -R -J \
    -volid "SHITOS" \
    -appid "ShitOS v0.1.0" \
    -publisher "ShitOS Project" \
    -no-emul-boot \
    -eltorito-platform efi \
    -eltorito-boot efi.img \
    -append_partition 2 0xef "$SCRIPT_DIR/isoroot/efi.img" \
    --protective-msdos-label \
    "$SCRIPT_DIR/isoroot"

rm -f "$SCRIPT_DIR/isoroot/efi.img"

echo ""
echo -e "${BOLD}${GREEN}==> Done! shit-os.iso is ready.${NC}"
echo "  Test: qemu-system-x86_64 -bios /usr/share/ovmf/OVMF.fd -cdrom shit-os.iso -m 256M"
echo "  Ventoy: copy shit-os.iso to your Ventoy USB."
