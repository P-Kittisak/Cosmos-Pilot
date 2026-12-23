# build เกมลง dist แล้วเปิดเล่นด้วย start.cmd ครั้งแรกใช้เวลาหลายนาที
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\env.ps1"
if (-not (Get-Command trunk -ErrorAction SilentlyContinue)) { throw 'ยังไม่ได้ติดตั้งเครื่องมือ รัน scripts\setup.ps1 ก่อน' }

# cargo และ trunk เขียนความคืบหน้าทาง stderr ซึ่งไม่ใช่ข้อผิดพลาด ดูผลจาก exit code แทน
$ErrorActionPreference = 'Continue'
Push-Location -LiteralPath "$root\crates\game"
trunk build --release
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { Write-Host 'build เกมไม่สำเร็จ' -ForegroundColor Red; exit $code }

Push-Location -LiteralPath $root
cargo build --release -p tg-server
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { Write-Host 'build เซิร์ฟเวอร์ไม่สำเร็จ' -ForegroundColor Red; exit $code }

$ErrorActionPreference = 'Stop'
[IO.Directory]::CreateDirectory("$root\bin") | Out-Null
# Copy-Item อ่านวงเล็บเหลี่ยมในชื่อโฟลเดอร์ผิด จึงใช้ .NET
try { [IO.File]::Copy("$root\target\release\tg-server.exe", "$root\bin\tg-server.exe", $true) }
catch { Write-Host "คัดลอกเซิร์ฟเวอร์ไม่ได้ ถ้าเกมเปิดค้างอยู่ให้ปิดหน้าต่าง start.cmd ก่อน: $_" -ForegroundColor Red; exit 1 }
Write-Host 'build เสร็จแล้ว เปิดเล่นด้วย start.cmd'
