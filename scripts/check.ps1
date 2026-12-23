# ตรวจโค้ดทั้งโปรเจค: รูปแบบ คำเตือน และเทสต์
. "$PSScriptRoot\env.ps1"
$failed = @()
Push-Location -LiteralPath $root
cargo fmt --all --check
if ($LASTEXITCODE -ne 0) { $failed += 'fmt' }
cargo clippy --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'clippy' }
cargo clippy -p tg-game --target wasm32-unknown-unknown -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'clippy (wasm)' }
cargo test
if ($LASTEXITCODE -ne 0) { $failed += 'test' }
Pop-Location
if ($failed) { Write-Host "ไม่ผ่าน: $($failed -join ', ')" -ForegroundColor Red; exit 1 }
Write-Host 'ผ่านทั้งหมด' -ForegroundColor Green
