#!/usr/bin/env sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ROOT"

usage() {
    cat <<'EOF'
Usage: ./build.sh [release|debug] [--target TRIPLE] [--universal] [--termux] [cargo args...]

Examples:
  ./build.sh
  ./build.sh debug
  ./build.sh --target aarch64-unknown-linux-gnu
  ./build.sh --universal          # macOS universal2 (arm64 + x86_64)
  ./build.sh --termux             # Termux/Android arm64, CLI-only (без GPUI)
EOF
}

PROFILE="release"
TARGET="${TARGET:-${CARGO_BUILD_TARGET:-}}"
UNIVERSAL=0
TERMUX=0

while [ $# -gt 0 ]; do
    case "$1" in
        release|--release)
            PROFILE="release"
            shift
            ;;
        debug|--debug)
            PROFILE="debug"
            shift
            ;;
        --target)
            if [ $# -lt 2 ]; then
                echo "[ERROR] Missing value for --target" >&2
                exit 2
            fi
            TARGET="$2"
            shift 2
            ;;
        --target=*)
            TARGET="${1#*=}"
            shift
            ;;
        universal|--universal)
            UNIVERSAL=1
            shift
            ;;
        termux|--termux)
            TERMUX=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            break
            ;;
        *)
            break
            ;;
    esac
done

if ! command -v cargo >/dev/null 2>&1; then
    echo "[ERROR] cargo was not found in PATH. Install Rust from https://rustup.rs" >&2
    exit 1
fi

OS_NAME=$(uname -s 2>/dev/null || echo unknown)
ARCH_RAW=$(uname -m 2>/dev/null || echo unknown)
case "$OS_NAME" in
    MINGW*|MSYS*|CYGWIN*) EXE_SUFFIX=".exe" ;;
    *) EXE_SUFFIX="" ;;
esac

case "$ARCH_RAW" in
    x86_64|amd64|AMD64) HOST_ARCH="x64" ;;
    aarch64|arm64|ARM64) HOST_ARCH="arm64" ;;
    *) HOST_ARCH="$ARCH_RAW" ;;
esac

arch_from_target() {
    case "$1" in
        *aarch64*|*arm64*) echo "arm64" ;;
        *x86_64*|*amd64*) echo "x64" ;;
        *) echo "$HOST_ARCH" ;;
    esac
}

if [ "$UNIVERSAL" -eq 1 ]; then
    if [ "$OS_NAME" != "Darwin" ]; then
        echo "[ERROR] --universal is only supported on macOS" >&2
        exit 2
    fi
    if [ -n "$TARGET" ]; then
        echo "[ERROR] --universal cannot be combined with --target" >&2
        exit 2
    fi
fi

if [ "$TERMUX" -eq 1 ]; then
    if [ "$UNIVERSAL" -eq 1 ]; then
        echo "[ERROR] --termux cannot be combined with --universal" >&2
        exit 2
    fi
    # CLI-only сборка: GPUI не собирается под Android, отключаем фичу `gui`.
    set -- "$@" --no-default-features
    # На самом Termux (host = aarch64-linux-android) собираем нативно,
    # иначе кросс-собираем под Android (нужен установленный NDK с clang).
    if [ -z "$TARGET" ]; then
        host_triple=$(rustc -Vv 2>/dev/null | sed -n 's/^host: //p')
        case "$host_triple" in
            aarch64-linux-android) ;;
            *) TARGET="aarch64-linux-android" ;;
        esac
    fi
fi

if [ "$PROFILE" = "debug" ]; then
    PROFILE_DIR="debug"
    PROFILE_FLAG=""
else
    PROFILE_DIR="release"
    PROFILE_FLAG="--release"
fi

build_for() {
    triple="$1"
    shift
    if [ -n "$triple" ]; then
        if [ -n "$PROFILE_FLAG" ]; then
            cargo build --release --target "$triple" "$@"
        else
            cargo build --target "$triple" "$@"
        fi
    else
        if [ -n "$PROFILE_FLAG" ]; then
            cargo build --release "$@"
        else
            cargo build "$@"
        fi
    fi
}

mkdir -p dist

if [ "$UNIVERSAL" -eq 1 ]; then
    echo "[build] profile: $PROFILE_DIR"
    echo "[build] macOS universal2 (arm64 + x86_64)"
    build_for "aarch64-apple-darwin" "$@"
    build_for "x86_64-apple-darwin" "$@"
    OUTPUT="dist/Open_AG_Patcher_macOS"
    lipo -create \
        "target/aarch64-apple-darwin/$PROFILE_DIR/open-ag-patcher" \
        "target/x86_64-apple-darwin/$PROFILE_DIR/open-ag-patcher" \
        -output "$OUTPUT"
    lipo "$OUTPUT" -verify_arch x86_64 arm64
    chmod +x "$OUTPUT"
else
    echo "[build] profile: $PROFILE_DIR"
    if [ -n "$TARGET" ]; then
        echo "[build] target:  $TARGET"
        build_for "$TARGET" "$@"
        ARTIFACT="target/$TARGET/$PROFILE_DIR/open-ag-patcher$EXE_SUFFIX"
    else
        build_for "" "$@"
        ARTIFACT="target/$PROFILE_DIR/open-ag-patcher$EXE_SUFFIX"
    fi
    if [ ! -f "$ARTIFACT" ]; then
        echo "[ERROR] Build artifact not found: $ARTIFACT" >&2
        exit 1
    fi
    ARCH_NAME=$(arch_from_target "$TARGET")
    if [ "$TERMUX" -eq 1 ]; then
        OUTPUT="dist/Open_AG_Patcher_Termux_$ARCH_NAME"
    else
        case "$OS_NAME" in
            Darwin) OUTPUT="dist/Open_AG_Patcher_macOS_$ARCH_NAME" ;;
            Linux) OUTPUT="dist/Open_AG_Patcher_Linux_$ARCH_NAME" ;;
            MINGW*|MSYS*|CYGWIN*) OUTPUT="dist/Open_AG_Patcher_Windows_$ARCH_NAME.exe" ;;
            *) OUTPUT="dist/Open_AG_Patcher_${OS_NAME}_$ARCH_NAME" ;;
        esac
    fi
    cp "$ARTIFACT" "$OUTPUT"
    chmod +x "$OUTPUT"
fi

echo "[OK] Built: $OUTPUT"
echo "[OK] Size:  $(wc -c < "$OUTPUT" | tr -d ' ') bytes"
