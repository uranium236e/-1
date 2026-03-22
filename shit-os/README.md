# ShitOS

A bare-metal x86_64 UEFI operating system with a basic CLI, written in Rust.

## Features

- UEFI bootloader with ELF parsing
- Custom kernel with GDT, IDT, PIC, and keyboard interrupt handling
- VGA text mode output (80x25)
- Interactive CLI with commands: `help`, `echo`, `clear`, `version`, `uname`, `color`, `halt`, `reboot`
- Bootable ISO for Ventoy

## Requirements

- Rust nightly
- Targets: `rustup target add x86_64-unknown-uefi`
- Components: `rustup component add rust-src llvm-tools-preview`
- Build tools: `xorriso`, `mtools`
- QEMU (for testing): `qemu-system-x86`, `edk2-ovmf`

## Build

```bash
cd shit-os
rustup override set nightly
rustup target add x86_64-unknown-uefi
rustup component add rust-src llvm-tools-preview

# On Arch
sudo pacman -S xorriso mtools qemu-system-x86 edk2-ovmf

chmod +x build.sh
./build.sh
```

## Run

### QEMU with serial console (recommended for testing)
```bash
qemu-system-x86_64 \
  -bios /usr/share/edk2/x64/OVMF.4m.fd \
  -cdrom shit-os.iso \
  -m 256M \
  -serial stdio
```

The CLI will appear in your terminal via serial output. Type commands there.

### Ventoy (real hardware)

Copy `shit-os.iso` to your Ventoy USB drive. Boot from Ventoy and select ShitOS.

On real hardware with legacy VGA support, the CLI should appear on screen.

## CLI Commands

| Command        | Description              |
|----------------|--------------------------|
| `help`         | List commands            |
| `echo <text>`  | Print text               |
| `clear`        | Clear screen             |
| `version`      | Show OS version          |
| `uname`        | System info              |
| `color <fg> <bg>` | Set VGA colors (0-15) |
| `halt`         | Halt the CPU             |
| `reboot`       | Reboot via keyboard controller |

## Architecture

```
UEFI Firmware
    └── Bootloader (uefi-rs)
        - Loads kernel.bin from ESP
        - Parses ELF64 and loads PT_LOAD segments
        - Jumps to kernel entry point
            └── Kernel
                - Initializes GDT, IDT, PIC
                - Sets up keyboard interrupt handler
                - Runs interactive CLI
```

## Notes

- VGA text mode output works on real hardware but may not display in QEMU with OVMF (use `-serial stdio`)
- The kernel is fully interrupt-driven — keyboard input triggers ISRs that feed the shell
- No memory allocator yet — everything is static
