#!/usr/bin/env bash

# SPDX-License-Identifier: MIT
# Copyright (c) 2026 Uwe Martin
#
# Permission is hereby granted, free of charge, to any person obtaining a copy
# of this software and associated documentation files (the "Software"), to deal
# in the Software without restriction, including without limitation the rights
# to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
# copies of the Software, and to permit persons to whom the Software is
# furnished to do so, subject to the following conditions:
#
# The above copyright notice and this permission notice shall be included in all
# copies or substantial portions of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
# FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
# AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
# SOFTWARE.

#
# Release preparation script for aquarium_control (Linux only).
#
# Prior to running this script:
#   - Update the package version in Cargo.toml (and Cargo.lock) and commit it.
#
# Steps executed (stops immediately on any failure):
#   1. Verify existence and access rights of all files required to execute tests:
#        - RAM-disk files in /var/local/aquarium-ctrl
#        - PID files in /var/local
#        - Log files in /var/log (including /var/log/watchdog.log)
#        - POSIX message queues in /dev/mqueue
#   2. Execute all unit and integration tests via cargo-nextest
#        (`cargo nextest run --features test-utils`), generating JUnit XML at
#        target/nextest/default/junit.xml (configured in .config/nextest.toml).
#   3. Measure code coverage with tarpaulin and store report under
#        tests/reports/tarpaulin/<version>/<YYYYMMDD>_linux_tarpaulin-report.html
#   4. Measure code coverage with llvm-cov and store report under
#        tests/reports/llvm-cov/<version>/<YYYYMMDD>_linux/
#   5. Record version-linked test results (with extracted tarpaulin & llvm-cov
#        percentages and `--snapshot`) into docs/test_results/ via
#        aquariumcontrol-doc/scripts/record_test_results.py.
#   6. Build and validate Sphinx-Needs requirements traceability via
#        aquariumcontrol-doc (`make strict`) and archive traceability report +
#        needs.json under tests/reports/requirements/<version>/
#   7. Cross-compile for Raspberry Pi 4 in release configuration
#        (default target: aarch64-unknown-linux-gnu.2.31, builder: zigbuild,
#        features: "target_hw controllino_hw").
#   8. Commit recorded docs/test_results/ artifacts (if changed) and create an
#        annotated semver Git tag (v<version>).
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

CARGO_TOML="$REPO_ROOT/Cargo.toml"
TEST_CONFIG_TOML="$REPO_ROOT/config/aquarium_control_test_generic.toml"

RAMDISK_DIR="/var/local/aquarium-ctrl"
PID_TEST_FILE="/var/local/aquarium-ctrl-test.pid"
PID_INVALID_CONTENT_FILE="/var/local/aquarium-ctrl-test-invalid-content.pid"
PID_ALREADY_FILLED_FILE="/var/local/aquarium-ctrl-test-already-filled.pid"
LOG_FILE="/var/log/aquarium.log"
WATCHDOG_LOG_FILE="/var/log/watchdog.log"
MQUEUE_NAMES=(
    "/dev/mqueue/aquarium_control.4UXp"
    "/dev/mqueue/aquarium_control.5UXp"
    "/dev/mqueue/aquarium_control.6UXp"
    "/dev/mqueue/aquarium_control.7UXp"
    "/dev/mqueue/aquarium_control.8UXp"
    "/dev/mqueue/aquarium_control.9UXp"
)

RPI_TARGET="aarch64-unknown-linux-gnu.2.31"
RELEASE_FEATURES="target_hw controllino_hw"
BUILDER="zigbuild"
TARPAULIN_TIMEOUT="6000"
LLVM_COV_TOOLCHAIN="nightly"
LLVM_COV_IGNORE_REGEX='(main\.rs|.*_channels\.rs|mock.*\.rs|pingable\.rs|privilege_check\.rs|recorder_data_frame\.rs)'
DOC_DIR="$(cd "$REPO_ROOT/.." && pwd)/aquariumcontrol-doc"
ALLOW_DIRTY=0
DRY_RUN=0

TMP_DIRS=()
cleanup() {
    local d
    for d in "${TMP_DIRS[@]:-}"; do
        if [[ -n "$d" && -d "$d" ]]; then
            rm -rf "$d"
        fi
    done
}
trap cleanup EXIT

usage() {
    cat <<EOF
Usage: $(basename "$0") [options]

Prepare a Linux release of aquarium_control.
Must be executed in the Linux environment after updating the version in Cargo.toml.

Options:
  --target <triple>             Rust target triple for Raspberry Pi 4 cross-compilation
                                (default: ${RPI_TARGET})
  --builder <tool>              Build tool for Step 7: cargo, cross, or zigbuild
                                (default: ${BUILDER})
  --release-features <list>     Comma/space-separated Cargo features for RPi 4 release build
                                (default: ${RELEASE_FEATURES})
  --tarpaulin-timeout <sec>     Per-test timeout in seconds for cargo-tarpaulin
                                (default: ${TARPAULIN_TIMEOUT})
  --llvm-cov-toolchain <name>   Rustup toolchain for cargo-llvm-cov
                                (default: ${LLVM_COV_TOOLCHAIN})
  --llvm-cov-ignore-regex <re>  Filename regex excluded from llvm-cov reports
                                (default: ${LLVM_COV_IGNORE_REGEX})
  --doc-dir <path>              Path to aquariumcontrol-doc checkout for Steps 5-6
                                (default: ${DOC_DIR})
  --allow-dirty                 Allow uncommitted tracked changes before tagging
  --dry-run                     Run pre-flight & file checks, then print planned Steps 2-8
  -h, --help                    Show this help message

Examples:
  $(basename "$0")
  $(basename "$0") --builder cargo --target aarch64-unknown-linux-gnu
  $(basename "$0") --builder cross --target aarch64-unknown-linux-gnu
  $(basename "$0") --dry-run
EOF
}

log()  { printf "\n==> %s\n" "$*"; }
info() { printf "    %s\n" "$*"; }
ok()   { printf "    [OK] %s\n" "$*"; }
warn() { printf "    [WARN] %s\n" "$*" >&2; }
err()  { printf "    [FAIL] %s\n" "$*" >&2; }
die()  { printf "\nERROR: %s\n" "$*" >&2; exit 1; }

while [[ $# -gt 0 ]]; do
    case "$1" in
        --target)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            RPI_TARGET="$2"
            shift 2
            ;;
        --builder)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            BUILDER="$2"
            shift 2
            ;;
        --release-features)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            RELEASE_FEATURES="$2"
            shift 2
            ;;
        --tarpaulin-timeout)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            TARPAULIN_TIMEOUT="$2"
            shift 2
            ;;
        --llvm-cov-toolchain)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            LLVM_COV_TOOLCHAIN="$2"
            shift 2
            ;;
        --llvm-cov-ignore-regex)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            LLVM_COV_IGNORE_REGEX="$2"
            shift 2
            ;;
        --doc-dir)
            [[ $# -ge 2 ]] || die "Missing value for $1"
            DOC_DIR="$2"
            shift 2
            ;;
        --allow-dirty)
            ALLOW_DIRTY=1
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "Unknown option: $1 (use --help for usage)"
            ;;
    esac
done

case "$BUILDER" in
    cargo|cross|zigbuild) ;;
    *) die "Unsupported --builder value '$BUILDER' (expected: cargo, cross, or zigbuild)" ;;
esac

extract_package_version() {
    awk '
        /^\[package\]/ { in_pkg = 1; next }
        /^\[/          { in_pkg = 0 }
        in_pkg && /^[[:space:]]*version[[:space:]]*=/ {
            if (match($0, /"[^"]+"/)) {
                print substr($0, RSTART + 1, RLENGTH - 2)
                exit
            }
        }
    ' "$1"
}

run_cmd() {
    if [[ "$DRY_RUN" -eq 1 ]]; then
        printf "    [dry-run] %s\n" "$*"
    else
        info "Running: $*"
        "$@"
    fi
}

# ==============================================================================
# Pre-flight checks
# ==============================================================================
log "Pre-flight checks"

OS_NAME="$(uname -s)"
[[ "$OS_NAME" == "Linux" ]] || die "This script must be run in the Linux environment (detected OS: $OS_NAME)."
ok "Running on Linux ($(uname -m))"

[[ -f "$CARGO_TOML" ]] || die "Cargo.toml not found at $CARGO_TOML"
[[ -f "$TEST_CONFIG_TOML" ]] || die "Test configuration not found at $TEST_CONFIG_TOML"

VERSION="$(extract_package_version "$CARGO_TOML")"
[[ -n "$VERSION" ]] || die "Could not read [package] version from $CARGO_TOML"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?(\+[0-9A-Za-z.-]+)?$ ]]; then
    die "Version '$VERSION' in $CARGO_TOML is not valid SemVer (expected X.Y.Z)"
fi
TAG_NAME="v${VERSION}"
DATE_STAMP="$(date +%Y%m%d)"

info "Repository:       $REPO_ROOT"
info "Package version:  $VERSION"
info "Git tag to build: $TAG_NAME"
info "RPi 4 target:     $RPI_TARGET (builder: $BUILDER, features: $RELEASE_FEATURES)"

# Required CLI tools
for tool in git cargo rustup make; do
    command -v "$tool" >/dev/null 2>&1 || die "Required tool '$tool' is not installed or not in PATH."
done

[[ -f "$DOC_DIR/Makefile" ]] \
    || die "aquariumcontrol-doc Makefile not found at $DOC_DIR/Makefile (pass --doc-dir <path>)."
[[ -f "$DOC_DIR/scripts/record_test_results.py" ]] \
    || die "record_test_results.py not found at $DOC_DIR/scripts/record_test_results.py (pass --doc-dir <path>)."

if [[ -x "$DOC_DIR/.venv/bin/python" ]]; then
    DOC_PYTHON="$DOC_DIR/.venv/bin/python"
elif command -v python3 >/dev/null 2>&1; then
    DOC_PYTHON="$(command -v python3)"
else
    die "Python 3 is required to run record_test_results.py (expected $DOC_DIR/.venv/bin/python or python3 in PATH)."
fi

cargo nextest --version >/dev/null 2>&1 \
    || die "cargo-nextest is not installed (install with: cargo install cargo-nextest --locked)."
cargo tarpaulin --version >/dev/null 2>&1 \
    || die "cargo-tarpaulin is not installed (install with: cargo install cargo-tarpaulin)."
cargo llvm-cov --version >/dev/null 2>&1 \
    || die "cargo-llvm-cov is not installed (install with: cargo install cargo-llvm-cov)."

if ! rustup toolchain list | grep -Eq "^${LLVM_COV_TOOLCHAIN}(-|[[:space:]]|$)"; then
    die "Rustup toolchain '${LLVM_COV_TOOLCHAIN}' is not installed (install with: rustup toolchain install ${LLVM_COV_TOOLCHAIN})."
fi
if ! rustup component list --toolchain "$LLVM_COV_TOOLCHAIN" --installed | grep -q '^llvm-tools'; then
    die "Component 'llvm-tools-preview' is not installed for toolchain '${LLVM_COV_TOOLCHAIN}' (install with: rustup component add llvm-tools-preview --toolchain ${LLVM_COV_TOOLCHAIN})."
fi

# Strip optional zigbuild glibc version suffix (e.g. aarch64-unknown-linux-gnu.2.31 -> aarch64-unknown-linux-gnu)
RUSTUP_TARGET="${RPI_TARGET%%.*}"

case "$BUILDER" in
    cargo)
        if [[ "$RPI_TARGET" != "$RUSTUP_TARGET" ]]; then
            die "Target '$RPI_TARGET' specifies a glibc suffix, which requires --builder zigbuild (not cargo)."
        fi
        if ! rustup target list --installed | grep -Fxq "$RUSTUP_TARGET"; then
            die "Rust target '${RUSTUP_TARGET}' is not installed (install with: rustup target add ${RUSTUP_TARGET})."
        fi
        HOST_ARCH="$(uname -m)"
        TARGET_ARCH="${RUSTUP_TARGET%%-*}"
        if [[ "$HOST_ARCH" != "$TARGET_ARCH" ]]; then
            TARGET_ENV_KEY="$(printf '%s' "$RUSTUP_TARGET" | tr '[:lower:]-' '[:upper:]_')"
            LINKER_VAR="CARGO_TARGET_${TARGET_ENV_KEY}_LINKER"
            if [[ -z "${!LINKER_VAR:-}" ]] && ! command -v "${TARGET_ARCH}-linux-gnu-gcc" >/dev/null 2>&1; then
                warn "Cross-compiling from ${HOST_ARCH} to ${RPI_TARGET} with cargo: ensure a cross-linker (e.g., ${TARGET_ARCH}-linux-gnu-gcc) is configured, or re-run with --builder zigbuild or --builder cross."
            fi
        fi
        ;;
    cross)
        if [[ "$RPI_TARGET" != "$RUSTUP_TARGET" ]]; then
            die "Target '$RPI_TARGET' specifies a glibc suffix, which requires --builder zigbuild (not cross)."
        fi
        command -v cross >/dev/null 2>&1 || die "'cross' is not installed (install with: cargo install cross)."
        ;;
    zigbuild)
        command -v cargo-zigbuild >/dev/null 2>&1 || die "'cargo-zigbuild' is not installed (install with: cargo install cargo-zigbuild)."
        command -v zig >/dev/null 2>&1 || die "'zig' is not installed or not in PATH (required by cargo-zigbuild)."
        if ! rustup target list --installed | grep -Fxq "$RUSTUP_TARGET"; then
            die "Rust target '${RUSTUP_TARGET}' is not installed (install with: rustup target add ${RUSTUP_TARGET})."
        fi
        ;;
esac
ok "All required build, test, and coverage tools are available"

# Git state & tag preconditions
git -C "$REPO_ROOT" rev-parse --is-inside-work-tree >/dev/null 2>&1 \
    || die "$REPO_ROOT is not a Git repository."

if git -C "$REPO_ROOT" rev-parse --verify --quiet "refs/tags/${TAG_NAME}" >/dev/null; then
    die "Git tag '${TAG_NAME}' already exists locally. Did you forget to bump the version in Cargo.toml?"
fi

if [[ "$ALLOW_DIRTY" -eq 0 ]]; then
    if ! git -C "$REPO_ROOT" diff --quiet || ! git -C "$REPO_ROOT" diff --cached --quiet; then
        die "Working tree has uncommitted changes to tracked files. Commit your Cargo.toml (and Cargo.lock) version bump before running this script so '${TAG_NAME}' tags the updated version (or pass --allow-dirty)."
    fi
    HEAD_VERSION="$(git -C "$REPO_ROOT" show HEAD:Cargo.toml | awk '
        /^\[package\]/ { in_pkg = 1; next }
        /^\[/          { in_pkg = 0 }
        in_pkg && /^[[:space:]]*version[[:space:]]*=/ {
            if (match($0, /"[^"]+"/)) {
                print substr($0, RSTART + 1, RLENGTH - 2)
                exit
            }
        }
    ')"
    if [[ "$HEAD_VERSION" != "$VERSION" ]]; then
        die "HEAD Cargo.toml version ('$HEAD_VERSION') does not match working tree version ('$VERSION'). Commit Cargo.toml first."
    fi
fi
ok "Git state verified (HEAD=$(git -C "$REPO_ROOT" rev-parse --short HEAD), tag '${TAG_NAME}' is available)"

# ==============================================================================
# Step 1: Check existence and access rights of all required test files
# ==============================================================================
log "Step 1/8: Checking existence and access rights of all required test files"

FILE_ERRORS=0

check_rw_file() {
    local path="$1"
    local hint="${2:-}"
    if [[ ! -e "$path" ]]; then
        err "Missing file: $path${hint:+ ($hint)}"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
    if [[ ! -f "$path" ]]; then
        err "Not a regular file: $path"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
    if [[ ! -r "$path" || ! -w "$path" ]]; then
        err "Insufficient permissions (need read+write): $path ($(stat -c '%A %U:%G' "$path" 2>/dev/null || ls -ld "$path"))"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
}

check_ro_file() {
    local path="$1"
    local hint="${2:-}"
    if [[ ! -e "$path" ]]; then
        err "Missing file: $path${hint:+ ($hint)}"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
    if [[ ! -f "$path" ]]; then
        err "Not a regular file: $path"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
    if [[ ! -r "$path" ]]; then
        err "Insufficient permissions (need read): $path ($(stat -c '%A %U:%G' "$path" 2>/dev/null || ls -ld "$path"))"
        FILE_ERRORS=$((FILE_ERRORS + 1))
        return
    fi
}

# 1a. RAM-disk directory and files in /var/local/aquarium-ctrl
info "Checking RAM-disk directory and files in ${RAMDISK_DIR}"
if [[ ! -d "$RAMDISK_DIR" ]]; then
    err "Missing RAM-disk directory: $RAMDISK_DIR"
    FILE_ERRORS=$((FILE_ERRORS + 1))
elif [[ ! -r "$RAMDISK_DIR" || ! -w "$RAMDISK_DIR" || ! -x "$RAMDISK_DIR" ]]; then
    err "Insufficient permissions on directory $RAMDISK_DIR (need rwx): $(stat -c '%A %U:%G' "$RAMDISK_DIR" 2>/dev/null || ls -ld "$RAMDISK_DIR")"
    FILE_ERRORS=$((FILE_ERRORS + 1))
fi

RAMDISK_FILES=()
while IFS= read -r line; do
    [[ -n "$line" ]] && RAMDISK_FILES+=("$line")
done < <(sed -nE 's/^[[:space:]]*output_file_name_[A-Za-z0-9_]+[[:space:]]*=[[:space:]]*"([^"]+)".*/\1/p' "$TEST_CONFIG_TOML" | sort -u)

[[ "${#RAMDISK_FILES[@]}" -gt 0 ]] || die "Failed to parse RAM-disk output_file_name_* entries from $TEST_CONFIG_TOML"

RAMDISK_ERRORS_BEFORE="$FILE_ERRORS"
for f in "${RAMDISK_FILES[@]}"; do
    check_rw_file "$f"
done
if [[ "$FILE_ERRORS" -eq "$RAMDISK_ERRORS_BEFORE" ]]; then
    ok "All ${#RAMDISK_FILES[@]} RAM-disk files in ${RAMDISK_DIR} exist and are readable/writable"
fi

# 1b. PID files in /var/local
info "Checking PID files in /var/local"
PID_ERRORS_BEFORE="$FILE_ERRORS"
check_rw_file "$PID_TEST_FILE" "used by test_publish_pid"
check_ro_file "$PID_INVALID_CONTENT_FILE" "used by test_publish_pid_invalid_content_pid_file"
check_ro_file "$PID_ALREADY_FILLED_FILE" "used by test_publish_pid_file_already_contains_pid"

if [[ -f "$PID_INVALID_CONTENT_FILE" && -r "$PID_INVALID_CONTENT_FILE" ]]; then
    INVALID_CONTENT="$(tr -d '[:space:]' < "$PID_INVALID_CONTENT_FILE")"
    if [[ "$INVALID_CONTENT" =~ ^[0-9]+$ ]]; then
        err "$PID_INVALID_CONTENT_FILE must contain non-numeric invalid PID content (currently: '$INVALID_CONTENT')"
        FILE_ERRORS=$((FILE_ERRORS + 1))
    fi
fi

if [[ -f "$PID_ALREADY_FILLED_FILE" && -r "$PID_ALREADY_FILLED_FILE" ]]; then
    FILLED_CONTENT="$(tr -d '[:space:]' < "$PID_ALREADY_FILLED_FILE")"
    if [[ ! "$FILLED_CONTENT" =~ ^[1-9][0-9]*$ ]]; then
        err "$PID_ALREADY_FILLED_FILE must contain a positive non-zero integer PID (currently: '${FILLED_CONTENT:-<empty>}')"
        FILE_ERRORS=$((FILE_ERRORS + 1))
    fi
fi

if [[ "$FILE_ERRORS" -eq "$PID_ERRORS_BEFORE" ]]; then
    ok "All 3 PID test files in /var/local exist with proper permissions and expected content"
fi

# 1c. Log files in /var/log (including watchdog test log)
info "Checking log files in /var/log"
LOG_ERRORS_BEFORE="$FILE_ERRORS"
check_rw_file "$LOG_FILE"
check_rw_file "$WATCHDOG_LOG_FILE" "create via ./create_temp_watchdog_file.sh"
if [[ "$FILE_ERRORS" -eq "$LOG_ERRORS_BEFORE" ]]; then
    ok "Log files (${LOG_FILE}, ${WATCHDOG_LOG_FILE}) exist and are readable/writable"
fi

# 1d. POSIX message queues in /dev/mqueue (required by tests/dispatch.rs on Linux)
info "Checking POSIX message queues in /dev/mqueue"
MQ_ERRORS_BEFORE="$FILE_ERRORS"
for mq in "${MQUEUE_NAMES[@]}"; do
    if [[ ! -e "$mq" ]]; then
        err "Missing POSIX message queue: $mq (create via ./create_mqueues.sh)"
        FILE_ERRORS=$((FILE_ERRORS + 1))
    elif [[ ! -r "$mq" || ! -w "$mq" ]]; then
        err "Insufficient permissions on POSIX message queue (need read+write): $mq ($(stat -c '%A %U:%G' "$mq" 2>/dev/null || ls -ld "$mq"))"
        FILE_ERRORS=$((FILE_ERRORS + 1))
    fi
done
if [[ "$FILE_ERRORS" -eq "$MQ_ERRORS_BEFORE" ]]; then
    ok "All ${#MQUEUE_NAMES[@]} POSIX message queues in /dev/mqueue exist and are readable/writable"
fi

if [[ "$FILE_ERRORS" -gt 0 ]]; then
    die "Precondition file check failed with ${FILE_ERRORS} error(s). Fix the missing files/permissions above and re-run."
fi

# ==============================================================================
# Step 2: Execute all tests with cargo-nextest (generates JUnit XML)
# ==============================================================================
log "Step 2/8: Executing all tests via cargo-nextest"
cd "$REPO_ROOT"
JUNIT_XML="$REPO_ROOT/target/nextest/default/junit.xml"
run_cmd cargo nextest run --features test-utils
if [[ "$DRY_RUN" -eq 0 ]]; then
    [[ -f "$JUNIT_XML" ]] \
        || die "Expected nextest JUnit XML not found at $JUNIT_XML (check .config/nextest.toml)"
fi
ok "All tests passed (JUnit XML: $JUNIT_XML)"

# ==============================================================================
# Step 3: Code coverage measurement with tarpaulin
# ==============================================================================
log "Step 3/8: Measuring code coverage with tarpaulin"

TARPAULIN_OUT_DIR="$REPO_ROOT/tests/reports/tarpaulin/${VERSION}"
TARPAULIN_REPORT_FILE="${TARPAULIN_OUT_DIR}/${DATE_STAMP}_linux_tarpaulin-report.html"
TARPAULIN_PERCENT=""

if [[ "$DRY_RUN" -eq 1 ]]; then
    info "[dry-run] mkdir -p \"$TARPAULIN_OUT_DIR\""
    info "[dry-run] cargo tarpaulin --features test-utils --out Html --output-dir <tmp> --timeout ${TARPAULIN_TIMEOUT}"
    info "[dry-run] mv <tmp>/tarpaulin-report.html \"$TARPAULIN_REPORT_FILE\""
else
    mkdir -p "$TARPAULIN_OUT_DIR"
    TARPAULIN_TMP_DIR="$(mktemp -d)"
    TMP_DIRS+=("$TARPAULIN_TMP_DIR")
    TARPAULIN_LOG="$TARPAULIN_TMP_DIR/tarpaulin.log"

    cargo tarpaulin \
        --features test-utils \
        --out Html \
        --output-dir "$TARPAULIN_TMP_DIR" \
        --timeout "$TARPAULIN_TIMEOUT" \
        | tee "$TARPAULIN_LOG"

    [[ -f "$TARPAULIN_TMP_DIR/tarpaulin-report.html" ]] \
        || die "Expected tarpaulin report not found at $TARPAULIN_TMP_DIR/tarpaulin-report.html"
    mv "$TARPAULIN_TMP_DIR/tarpaulin-report.html" "$TARPAULIN_REPORT_FILE"
    TARPAULIN_PERCENT="$(sed -nE 's/^([0-9]+(\.[0-9]+)?)% coverage,.*/\1/p' "$TARPAULIN_LOG" | tail -n 1 || true)"
    ok "Tarpaulin report saved to: $TARPAULIN_REPORT_FILE${TARPAULIN_PERCENT:+ (${TARPAULIN_PERCENT}%)}"
fi

# ==============================================================================
# Step 4: Code coverage measurement with llvm-cov
# ==============================================================================
log "Step 4/8: Measuring code coverage with llvm-cov"

LLVM_COV_OUT_DIR="$REPO_ROOT/tests/reports/llvm-cov/${VERSION}/${DATE_STAMP}_linux"
LLVM_COV_SUMMARY_FILE="${LLVM_COV_OUT_DIR}/summary.txt"
LLVM_COV_PERCENT=""
LLVM_COV_IGNORE_ARGS=()
if [[ -n "$LLVM_COV_IGNORE_REGEX" ]]; then
    LLVM_COV_IGNORE_ARGS=(--ignore-filename-regex "$LLVM_COV_IGNORE_REGEX")
fi

if [[ "$DRY_RUN" -eq 1 ]]; then
    info "[dry-run] mkdir -p \"$LLVM_COV_OUT_DIR\""
    info "[dry-run] cargo +${LLVM_COV_TOOLCHAIN} llvm-cov --features test-utils --html ${LLVM_COV_IGNORE_REGEX:+--ignore-filename-regex '${LLVM_COV_IGNORE_REGEX}' }--output-dir \"$LLVM_COV_OUT_DIR\""
    info "[dry-run] cargo +${LLVM_COV_TOOLCHAIN} llvm-cov report --summary-only ${LLVM_COV_IGNORE_REGEX:+--ignore-filename-regex '${LLVM_COV_IGNORE_REGEX}' }> \"$LLVM_COV_SUMMARY_FILE\""
else
    mkdir -p "$LLVM_COV_OUT_DIR"
    cargo "+${LLVM_COV_TOOLCHAIN}" llvm-cov \
        --features test-utils \
        --html \
        ${LLVM_COV_IGNORE_ARGS[@]+"${LLVM_COV_IGNORE_ARGS[@]}"} \
        --output-dir "$LLVM_COV_OUT_DIR"

    cargo "+${LLVM_COV_TOOLCHAIN}" llvm-cov report \
        --summary-only \
        ${LLVM_COV_IGNORE_ARGS[@]+"${LLVM_COV_IGNORE_ARGS[@]}"} \
        > "$LLVM_COV_SUMMARY_FILE"

    [[ -f "$LLVM_COV_OUT_DIR/html/index.html" ]] \
        || die "Expected llvm-cov HTML report not found at $LLVM_COV_OUT_DIR/html/index.html"
    LLVM_COV_PERCENT="$(awk '$1 == "TOTAL" { gsub(/%/, "", $10); print $10; exit }' "$LLVM_COV_SUMMARY_FILE" || true)"
    ok "llvm-cov HTML report saved to: $LLVM_COV_OUT_DIR/html/index.html"
    ok "llvm-cov summary saved to:     $LLVM_COV_SUMMARY_FILE${LLVM_COV_PERCENT:+ (${LLVM_COV_PERCENT}% lines)}"
fi

# ==============================================================================
# Step 5: Record version-linked test results for Release Dashboard & Sphinx-Needs
# ==============================================================================
log "Step 5/8: Recording version-linked test results into docs/test_results/"

RECORD_CMD=(
    "$DOC_PYTHON"
    "$DOC_DIR/scripts/record_test_results.py"
    --repo core
    --repo-dir "$REPO_ROOT"
    --junit "$JUNIT_XML"
    --runner "cargo nextest run --features test-utils"
    --snapshot
)
if [[ -n "$TARPAULIN_PERCENT" ]]; then
    RECORD_CMD+=(--tarpaulin-percent "$TARPAULIN_PERCENT")
fi
if [[ -n "$LLVM_COV_PERCENT" ]]; then
    RECORD_CMD+=(--llvm-cov-percent "$LLVM_COV_PERCENT")
fi

run_cmd "${RECORD_CMD[@]}"

if [[ "$DRY_RUN" -eq 0 ]]; then
    [[ -f "$REPO_ROOT/docs/test_results/latest.json" ]] \
        || die "Expected recorded test results not found at $REPO_ROOT/docs/test_results/latest.json"
    ok "Recorded test results in: $REPO_ROOT/docs/test_results/latest.json and ${TAG_NAME}.json"
fi

# ==============================================================================
# Step 6: Requirements traceability & validation with Sphinx-Needs
# ==============================================================================
log "Step 6/8: Generating and validating requirements traceability with Sphinx-Needs"

REQ_COV_OUT_DIR="$REPO_ROOT/tests/reports/requirements/${VERSION}"
REQ_COV_REPORT_FILE="${REQ_COV_OUT_DIR}/${DATE_STAMP}_linux_traceability.html"
REQ_COV_NEEDS_FILE="${REQ_COV_OUT_DIR}/${DATE_STAMP}_linux_needs.json"

if [[ "$DRY_RUN" -eq 1 ]]; then
    info "[dry-run] make -C \"$DOC_DIR\" strict CORE_DIR=\"$REPO_ROOT\""
    info "[dry-run] mkdir -p \"$REQ_COV_OUT_DIR\""
    info "[dry-run] cp \"$DOC_DIR/docs/_build/html/system/traceability.html\" \"$REQ_COV_REPORT_FILE\""
    info "[dry-run] cp \"$DOC_DIR/docs/_build/html/needs.json\" \"$REQ_COV_NEEDS_FILE\""
else
    make -C "$DOC_DIR" strict CORE_DIR="$REPO_ROOT"
    mkdir -p "$REQ_COV_OUT_DIR"
    cp "$DOC_DIR/docs/_build/html/system/traceability.html" "$REQ_COV_REPORT_FILE"
    cp "$DOC_DIR/docs/_build/html/needs.json" "$REQ_COV_NEEDS_FILE"
    [[ -s "$REQ_COV_REPORT_FILE" ]] \
        || die "Expected traceability report not found or empty at $REQ_COV_REPORT_FILE"
    [[ -s "$REQ_COV_NEEDS_FILE" ]] \
        || die "Expected needs.json export not found or empty at $REQ_COV_NEEDS_FILE"
    ok "Traceability report saved to: $REQ_COV_REPORT_FILE"
    ok "needs.json archive saved to:  $REQ_COV_NEEDS_FILE"
fi

# ==============================================================================
# Step 7: Cross-compilation for Raspberry Pi 4 in release configuration
# ==============================================================================
log "Step 7/8: Cross-compiling for Raspberry Pi 4 (${RPI_TARGET}, release, features: ${RELEASE_FEATURES})"

BUILD_FLAGS=(--release --target "$RPI_TARGET")
if [[ -n "$RELEASE_FEATURES" ]]; then
    BUILD_FLAGS+=(--features "$RELEASE_FEATURES")
fi

case "$BUILDER" in
    cargo)
        run_cmd cargo build "${BUILD_FLAGS[@]}"
        ;;
    cross)
        run_cmd cross build "${BUILD_FLAGS[@]}"
        ;;
    zigbuild)
        run_cmd cargo zigbuild "${BUILD_FLAGS[@]}"
        ;;
esac

RELEASE_BIN_DIR="$REPO_ROOT/target/${RUSTUP_TARGET}/release"
MAIN_BIN="${RELEASE_BIN_DIR}/aquarium_control"
CLIENT_BIN="${RELEASE_BIN_DIR}/aquarium_client"
COMMISSIONING_BIN="${RELEASE_BIN_DIR}/aquarium_commissioning"
USERS_BIN="${RELEASE_BIN_DIR}/aquarium_users"

if [[ "$DRY_RUN" -eq 0 ]]; then
    [[ -x "$MAIN_BIN" ]] || die "Expected release binary not found or not executable: $MAIN_BIN"
    [[ -x "$CLIENT_BIN" ]] || die "Expected release binary not found or not executable: $CLIENT_BIN"
    [[ -x "$COMMISSIONING_BIN" ]] || die "Expected release binary not found or not executable: $COMMISSIONING_BIN"
    [[ -x "$USERS_BIN" ]] || die "Expected release binary not found or not executable: $USERS_BIN"
    ok "Built release binaries in: $RELEASE_BIN_DIR"
    if command -v file >/dev/null 2>&1; then
        info "$(file "$MAIN_BIN")"
    fi
fi

# ==============================================================================
# Step 8: Commit recorded test results and create annotated semver Git tag
# ==============================================================================
log "Step 8/8: Committing recorded test results and creating annotated Git tag '${TAG_NAME}'"

if [[ "$DRY_RUN" -eq 1 ]]; then
    info "[dry-run] git -C \"$REPO_ROOT\" add docs/test_results/"
    info "[dry-run] git -C \"$REPO_ROOT\" commit -m \"Record ${TAG_NAME} test results\" (if docs/test_results/ changed)"
else
    if [[ -n "$(git -C "$REPO_ROOT" status --porcelain -- docs/test_results/)" ]]; then
        git -C "$REPO_ROOT" add docs/test_results/
        git -C "$REPO_ROOT" commit -m "Record ${TAG_NAME} test results"
        ok "Committed docs/test_results/ at $(git -C "$REPO_ROOT" rev-parse --short HEAD)"
    else
        info "No changes in docs/test_results/ to commit"
    fi
fi

TAG_MESSAGE="Release ${TAG_NAME}"
run_cmd git -C "$REPO_ROOT" tag -a "$TAG_NAME" -m "$TAG_MESSAGE"

if [[ "$DRY_RUN" -eq 0 ]]; then
    ok "Created annotated tag '${TAG_NAME}' at $(git -C "$REPO_ROOT" rev-parse --short HEAD)"
fi

# ==============================================================================
# Summary
# ==============================================================================
log "Release preparation complete (${TAG_NAME})"
info "Test results:         $REPO_ROOT/docs/test_results/latest.json (${TAG_NAME}.json)"
info "Tarpaulin report:     $TARPAULIN_REPORT_FILE"
info "llvm-cov report:      $LLVM_COV_OUT_DIR/html/index.html"
info "llvm-cov summary:     $LLVM_COV_SUMMARY_FILE"
info "Requirements report:  $REQ_COV_REPORT_FILE"
info "RPi 4 binaries:       $RELEASE_BIN_DIR"
info "Git tag:              $TAG_NAME"
echo ""
info "Next steps:"
info "  - Push branch and tag to remote: git push origin main && git push origin ${TAG_NAME}"
info "  - Optional: commit coverage reports under tests/reports/ if you archive them in Git"
