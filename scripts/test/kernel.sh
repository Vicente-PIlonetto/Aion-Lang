#!/bin/sh
# Builds the kernels of examples/kernel and starts them in QEMU, which must be installed.
# Isimud names the compiler, and QEMU_X86_64 and QEMU_AARCH64 the emulators.
set -eu
cd "$(dirname "$0")/../.."
isimud=${Isimud:-target/debug/isimud}
folder=$(mktemp -d)
trap 'rm -r "$folder"' EXIT

# Starts a kernel with the command given after the processor, and compares what it writes.
check() {
    processor=$1
    line=$2
    shift 2
    "$isimud" build "examples/kernel/$processor/kernel.imud" --target "$processor-none" \
        -o "$folder/$processor.elf"
    status=0
    timeout 60 "$@" -kernel "$folder/$processor.elf" -display none -serial stdio -no-reboot \
        > "$folder/$processor.out" < /dev/null || status=$?
    cat > "$folder/wanted" <<END
Hello from Isimud
1 to 10 is 55
1 to 100 is 5050
1 to 1000 is 500500
46 bytes of text
10
100
1000
panic: index out of range at examples/kernel/$processor/kernel.imud:$line
END
    if [ "$status" != 0 ] || ! diff "$folder/wanted" "$folder/$processor.out"; then
        echo "the kernel for $processor failed with status $status" >&2
        exit 1
    fi
    echo "the kernel for $processor works"
}

check x86_64 102:29 "${QEMU_X86_64:-qemu-system-x86_64}" -accel tcg
check aarch64 74:29 "${QEMU_AARCH64:-qemu-system-aarch64}" -M virt -cpu cortex-a53
