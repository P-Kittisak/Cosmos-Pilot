# เปิดใช้เครื่องมือใน .tools เฉพาะหน้าต่างนี้ ไม่แก้ PATH ของเครื่อง:  . .\scripts\env.ps1
$root = Split-Path -Parent $PSScriptRoot
$tools = Join-Path $root '.tools'
# เครื่องนี้มีชุดเครื่องมือเดียวกันใน Project_4 อยู่แล้ว ใช้ร่วมกันได้ถ้ายังไม่ได้ติดตั้งของตัวเอง
$shared = Join-Path (Split-Path -Parent $root) '[4]Project_4\.tools'
if (-not (Test-Path -LiteralPath "$tools\cargo\bin\cargo.exe") -and (Test-Path -LiteralPath "$shared\cargo\bin\cargo.exe") -and -not $OwnTools) { $tools = $shared }
$env:RUSTUP_HOME = "$tools\rustup"
$env:CARGO_HOME = "$tools\cargo"
$env:CARGO_TARGET_DIR = "$root\target"
if ($env:PATH -notlike "*$tools\cargo\bin*") {
    $env:PATH = "$tools\cargo\bin;$tools\mingw64\bin;$tools\bin;$env:PATH"
}
