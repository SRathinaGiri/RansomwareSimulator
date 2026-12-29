@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "RUSTFLAGS=%RUSTFLAGS% -C target-feature=+crt-static"
cargo build --locked --release --target x86_64-pc-windows-msvc || exit /b 1
copy /y "target\x86_64-pc-windows-msvc\release\ransomware-awareness-simulator.exe" "demo\ransomware-awareness-simulator.exe" || exit /b 1
echo Standalone executable staged in demo\ransomware-awareness-simulator.exe
