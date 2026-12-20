#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)
work_dir=$(mktemp -d "${TMPDIR:-/tmp}/datadog-cli-test.XXXXXX")
trap 'rm -rf "$work_dir"' EXIT
fixture="$work_dir/source checkout"
mkdir -p "$fixture/scripts" "$fixture/src" "$fixture/.claude/skills/datadog-query" "$work_dir/tmp"
cp "$repo_root/scripts/install.sh" "$fixture/scripts/"
cp "$repo_root/rust-toolchain.toml" "$fixture/"
cp -R "$repo_root/.claude/skills/datadog-query/." "$fixture/.claude/skills/datadog-query/"
cat > "$fixture/Cargo.toml" <<'TOML'
[package]
name = "datadog-cli"
version = "0.4.0"
edition = "2024"
TOML
cat > "$fixture/src/main.rs" <<'RS'
fn main() {
    println!("datadog-cli {}", env!("CARGO_PKG_VERSION"));
}
RS
export CARGO_NET_OFFLINE=true
export CARGO_BUILD_TARGET=wasm32-unknown-unknown
export TMPDIR="$work_dir/tmp"
export INSTALL_DIR="$work_dir/bin"
export DATADOG_CLI_SKILL_DIR="$work_dir/skills/datadog-query"
unset DATADOG_CLI_VERSION CARGO_TARGET_DIR
cargo generate-lockfile --manifest-path "$fixture/Cargo.toml"
mkdir -p "$fixture/target/release"
printf '#!/usr/bin/env bash\nprintf "stale binary\\n"\n' > "$fixture/target/release/datadog-cli"
chmod +x "$fixture/target/release/datadog-cli"

for scenario in default environment configuration; do
    if [ -f "$DATADOG_CLI_SKILL_DIR/SKILL.md" ]; then
        printf 'Obsolete resource\n' > "$DATADOG_CLI_SKILL_DIR/obsolete.md"
    fi
    case "$scenario" in
        environment) export CARGO_TARGET_DIR="$work_dir/shared target" ;;
        configuration)
            unset CARGO_TARGET_DIR
            mkdir -p "$fixture/.cargo"
            printf '[build]\ntarget-dir = "%s"\n' "$work_dir/configured target" > "$fixture/.cargo/config.toml"
            ;;
    esac
    if ! bash "$fixture/scripts/install.sh" --source </dev/null > "$work_dir/install.log" 2>&1; then
        cat "$work_dir/install.log" >&2
        exit 1
    fi
    test "$("$INSTALL_DIR/datadog-cli" --version)" = "datadog-cli 0.4.0"
    diff -r "$fixture/.claude/skills/datadog-query" "$DATADOG_CLI_SKILL_DIR"
    for path in "$TMPDIR"/datadog-cli-install.* "$TMPDIR"/datadog-cli-skill-stage.*; do
        test ! -e "$path"
    done
    echo "Source install ($scenario target directory): passed"
done

printf 'Previous skill\n' > "$DATADOG_CLI_SKILL_DIR/SKILL.md"
printf 'Obsolete resource\n' > "$DATADOG_CLI_SKILL_DIR/obsolete.md"
bash "$fixture/scripts/install.sh" --source </dev/null > "$work_dir/install.log" 2>&1
diff -r "$fixture/.claude/skills/datadog-query" "$DATADOG_CLI_SKILL_DIR"
test "$(find "$work_dir/skills" -name SKILL.md | wc -l | tr -d ' ')" = 1
for path in "$TMPDIR"/datadog-cli-install.* "$TMPDIR"/datadog-cli-skill-stage.*; do
    test ! -e "$path"
done
echo "Skill upgrade replaces old files without discoverable copies: passed"

mkdir -p "$work_dir/failing-copy"
cat > "$work_dir/failing-copy/cp" <<'SH'
#!/usr/bin/env bash
case "${!#}" in
    "$TMPDIR"/datadog-cli-skill-stage.*/) exit 1 ;;
esac
exec "$TEST_REAL_CP" "$@"
SH
chmod +x "$work_dir/failing-copy/cp"
if TEST_REAL_CP="$(command -v cp)" PATH="$work_dir/failing-copy:$PATH" \
    bash "$fixture/scripts/install.sh" --source </dev/null > "$work_dir/install.log" 2>&1; then
    echo "A failed skill copy must fail installation" >&2
    exit 1
fi
diff -r "$fixture/.claude/skills/datadog-query" "$DATADOG_CLI_SKILL_DIR"
for path in "$TMPDIR"/datadog-cli-install.* "$TMPDIR"/datadog-cli-skill-stage.*; do
    test ! -e "$path"
done
echo "Failed skill staging preserves the installed skill and cleans temporary files: passed"

printf 'invalid Rust\n' > "$fixture/src/main.rs"
if bash "$fixture/scripts/install.sh" --source </dev/null > "$work_dir/install.log" 2>&1; then
    echo "A failed source build must fail installation" >&2
    exit 1
fi
test "$("$INSTALL_DIR/datadog-cli" --version)" = "datadog-cli 0.4.0"
for path in "$TMPDIR"/datadog-cli-install.*; do
    test ! -e "$path"
done
echo "Failed source build preserves the installed binary and cleans staging: passed"

release="$work_dir/release"
release_skill="$release/datadog-cli-0.4.0/.claude/skills/datadog-query"
mkdir -p "$release_skill/references" "$work_dir/release-download"
printf 'Release skill\n' > "$release_skill/SKILL.md"
printf 'Release reference\n' > "$release_skill/references/queries.md"
tar -C "$release" -czf "$release/source.tar.gz" datadog-cli-0.4.0
tar -C "$INSTALL_DIR" -czf "$release/binary.tar.gz" datadog-cli
cat > "$work_dir/release-download/curl" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
url="$2"
output="${4:-${url##*/}}"
case "$url" in
    */archive/v0.4.0.tar.gz) cp "$TEST_RELEASE/source.tar.gz" "$output" ;;
    */releases/download/v0.4.0/*.sha256)
        if command -v sha256sum >/dev/null; then
            sha256sum "${output%.sha256}" > "$output"
        else
            shasum -a 256 "${output%.sha256}" > "$output"
        fi
        ;;
    */releases/download/v0.4.0/*) cp "$TEST_RELEASE/binary.tar.gz" "$output" ;;
    *) exit 22 ;;
esac
SH
chmod +x "$work_dir/release-download/curl"
if ! TEST_RELEASE="$release" DATADOG_CLI_VERSION=0.4.0 PATH="$work_dir/release-download:$PATH" \
    bash "$fixture/scripts/install.sh" </dev/null > "$work_dir/install.log" 2>&1; then
    cat "$work_dir/install.log" >&2
    exit 1
fi
diff -r "$release_skill" "$DATADOG_CLI_SKILL_DIR"
for path in "$TMPDIR"/datadog-cli-install.* "$TMPDIR"/datadog-cli-skill.* "$TMPDIR"/datadog-cli-skill-stage.*; do
    test ! -e "$path"
done
echo "Release install takes every skill file of that release: passed"

mkdir -p "$work_dir/blocked-download"
cat > "$work_dir/blocked-download/curl" <<'SH'
#!/usr/bin/env bash
printf 'partial archive\n' > partial-download
pwd -P > "$TEST_DOWNLOAD_STAGE"
exec sleep 30
SH
chmod +x "$work_dir/blocked-download/curl"
cp "$INSTALL_DIR/datadog-cli" "$work_dir/binary-before-interrupted-download"
TEST_DOWNLOAD_STAGE="$work_dir/download-stage" DATADOG_CLI_VERSION=0.4.0 \
    PATH="$work_dir/blocked-download:$PATH" \
    python3 - "$fixture/scripts/install.sh" "$work_dir/interrupted-install.log" <<'PY'
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

stage_record = Path(os.environ["TEST_DOWNLOAD_STAGE"])
with open(sys.argv[2], "w") as output:
    installer = subprocess.Popen(
        ["bash", sys.argv[1]], stdin=subprocess.DEVNULL,
        stdout=output, stderr=subprocess.STDOUT, start_new_session=True,
    )
    try:
        deadline = time.monotonic() + 10
        while not stage_record.exists() or not stage_record.read_text().strip():
            if installer.poll() is not None or time.monotonic() >= deadline:
                raise AssertionError("Installer did not start the blocked download")
            time.sleep(0.02)
        os.killpg(installer.pid, signal.SIGINT)
        if installer.wait(timeout=10) == 0:
            raise AssertionError("Interrupted installation must fail")
    finally:
        if installer.poll() is None:
            os.killpg(installer.pid, signal.SIGKILL)
            installer.wait()
PY
download_stage=$(cat "$work_dir/download-stage")
download_temp_root=$(cd "$TMPDIR" && pwd -P)
case "$download_stage" in
    "$download_temp_root"/datadog-cli-install.*) ;;
    *) echo "Unexpected download staging directory: $download_stage" >&2; exit 1 ;;
esac
if [ -e "$download_stage" ]; then
    echo "Interrupted installation left its download staging directory" >&2
    exit 1
fi
cmp "$work_dir/binary-before-interrupted-download" "$INSTALL_DIR/datadog-cli"
echo "Interrupted binary download preserves the installed binary and cleans staging: passed"

bash "$repo_root/scripts/uninstall.sh" </dev/null > "$work_dir/uninstall.log"
test ! -e "$INSTALL_DIR/datadog-cli"
test -f "$DATADOG_CLI_SKILL_DIR/SKILL.md"
echo "Script uninstall preserves the skill by default: passed"
