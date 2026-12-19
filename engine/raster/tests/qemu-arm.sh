#!/bin/sh
# Run from a Linux checkout with the Rust ARMv7 target, arm-linux-gnueabihf-gcc
# and Podman (or CONTAINER_ENGINE=docker). Only QEMU needs the container.
set -eu
engine=${CONTAINER_ENGINE:-podman}
image=localhost/pocket-raster-qemu-arm:ubuntu22.04

if [ "${1:-}" = --run ]; then
    mode=$2
    binary=$3
    shift 3
    # Pass only the executable. No host mount or SELinux relabeling required.
    exec "$engine" run --rm --network=none -i "$image" sh -ec '
        cat > /tmp/test
        chmod +x /tmp/test
        mode=$1
        name=$2
        shift 2
        case $mode in
            neon) cpus="cortex-a7 cortex-a15" ;;
            portable) cpus="cortex-a9,neon=off" ;;
        esac
        for cpu in $cpus; do
            echo "QEMU $cpu ($mode)"
            run() { qemu-arm -cpu "$cpu" -L /usr/arm-linux-gnueabihf /tmp/test "$@"; }
            # A successful portable-only run must not mask a missing NEON build.
            case $name in
                pocket_raster-*)
                    selected=portable
                    run --list > /tmp/tests
                    if grep -q "::armv7a_neon::tests::" /tmp/tests; then selected=neon; fi
                    if [ "$selected" != "$mode" ]; then
                        echo "Expected $mode kernels, found $selected" >&2
                        exit 1
                    fi ;;
            esac
            run "$@"
        done
    ' sh "$mode" "${binary##*/}" "$@" < "$binary"
fi

cd "$(dirname "$0")/../../.."
if ! "$engine" image inspect "$image" >/dev/null 2>&1; then
    "$engine" build -t "$image" - <<'EOF'
FROM docker.io/library/ubuntu:22.04
RUN apt-get update && DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends qemu-user libc6-armhf-cross libgcc-s1-armhf-cross && rm -rf /var/lib/apt/lists/*
EOF
fi

# Keep the feature enabled for both builds to exercise Cargo feature unification.
# Only the first executable may assume NEON instructions are available.
unset CARGO_ENCODED_RUSTFLAGS
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER="${CC_armv7_unknown_linux_gnueabihf:-arm-linux-gnueabihf-gcc}"
for mode in neon portable; do
    case $mode in
        neon) export RUSTFLAGS='-C target-feature=+neon' ;;
        portable) export RUSTFLAGS='' ;;
    esac
    export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="sh $PWD/engine/raster/tests/qemu-arm.sh --run $mode"
    cargo test --locked --release --target armv7-unknown-linux-gnueabihf \
        -p pocket-raster --features armv7a-neon --lib --tests "$@"
done
