# ใช้ใน Git Bash จากโฟลเดอร์ใดก็ได้: . env.sh
_r="$(cygpath -m "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)")"
_t="$_r/.tools"; [ -d "$_t/cargo" ] || _t="$_r/../[4]Project_4/.tools"
export RUSTUP_HOME="$_t/rustup" CARGO_HOME="$_t/cargo" CARGO_TARGET_DIR="$_r/target"
_u="$(cygpath -u "$_t")"; export PATH="$_u/cargo/bin:$_u/mingw64/bin:$_u/bin:$PATH"
