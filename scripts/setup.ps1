# ติดตั้งเครื่องมือ build ไว้ใน .tools ของโปรเจคเท่านั้น (ไม่ต้องใช้สิทธิ์ admin ไม่แก้ PATH หรือ registry)
# รันซ้ำได้ ของที่มีแล้วจะถูกข้าม ลบโฟลเดอร์ .tools เพื่อถอนการติดตั้ง
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$OwnTools = $true
. "$PSScriptRoot\env.ps1"
$dl = "$tools\dl"
$dl, "$tools\bin" | ForEach-Object { [IO.Directory]::CreateDirectory($_) | Out-Null }

function Get-Verified([string]$Url, [string]$File, [string]$Sha256) {
    $path = Join-Path $dl $File
    if (-not (Test-Path -LiteralPath $path)) {
        Write-Host "ดาวน์โหลด $File"
        # Invoke-WebRequest -OutFile ใช้กับโฟลเดอร์ที่ชื่อมีวงเล็บเหลี่ยมไม่ได้
        (New-Object Net.WebClient).DownloadFile($Url, $path)
    }
    $actual = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash
    if ($actual -ne $Sha256) {
        throw "checksum ของ $File ไม่ตรง (ได้ $actual) ลบไฟล์ใน .tools\dl แล้วรันใหม่"
    }
    $path
}

function Expand-With-Tar([string]$Archive, [string]$To) {
    & "$env:SystemRoot\System32\tar.exe" -xf $Archive -C $To
    if ($LASTEXITCODE -ne 0) { throw "แตกไฟล์ $Archive ไม่ได้" }
}

if (-not (Test-Path -LiteralPath "$tools\mingw64\bin\gcc.exe")) {
    $zip = Get-Verified 'https://github.com/brechtsanders/winlibs_mingw/releases/download/16.2.0posix-23.1.3-14.0.0-ucrt-r3/winlibs-x86_64-posix-seh-gcc-16.2.0-mingw-w64ucrt-14.0.0-r3.zip' 'winlibs.zip' '3c69305081e4a647144339a936244fcf7d3d9e558319e1ad7be2cd2886d4b6a1'
    Expand-With-Tar $zip $tools
    # GCC หาไฟล์นี้ไม่เจอเมื่อชื่อโฟลเดอร์มีช่องว่าง และโปรเจคนี้ไม่ต้องใช้
    $manifest = "$tools\mingw64\x86_64-w64-mingw32\lib\default-manifest.o"
    if (Test-Path -LiteralPath $manifest) { Rename-Item -LiteralPath $manifest 'default-manifest.o.disabled' }
}

if (-not (Test-Path -LiteralPath "$tools\cargo\bin\cargo.exe")) {
    $base = 'https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe'
    $sum = [Text.Encoding]::ASCII.GetString((Invoke-WebRequest -UseBasicParsing "$base.sha256").Content).Trim().Split(' ')[0]
    $init = Get-Verified $base 'rustup-init.exe' $sum
    & $init -y --no-modify-path --default-host x86_64-pc-windows-gnu --default-toolchain 1.100.1 --profile minimal -c rustfmt -c clippy -t wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw 'ติดตั้ง Rust ไม่สำเร็จ' }
}

if (-not (Test-Path -LiteralPath "$tools\bin\trunk.exe")) {
    $zip = Get-Verified 'https://github.com/trunk-rs/trunk/releases/download/v0.22.2/trunk-x86_64-pc-windows-msvc.zip' 'trunk.zip' 'd8bb35a396c6bc3df97ce108b945cb4b2f15f71b8be0972efd48b5e02664bcef'
    Expand-With-Tar $zip "$tools\bin"
}

if (-not (Test-Path -LiteralPath "$tools\bin\wasm-bindgen.exe")) {
    # ต้องเป็นรุ่นเดียวกับ wasm-bindgen ใน Cargo.lock
    $name = 'wasm-bindgen-0.2.130-x86_64-pc-windows-msvc'
    $tgz = Get-Verified "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.130/$name.tar.gz" "$name.tar.gz" '844d23f1b56097549b936dd2e0d561fadebc1e8c9e985d5068b6b919654104ad'
    Expand-With-Tar $tgz $dl
    Copy-Item -LiteralPath "$dl\$name\wasm-bindgen.exe" "$tools\bin\"
}

Write-Host 'เครื่องมือพร้อมแล้ว ขั้นต่อไป: scripts\build.ps1'
