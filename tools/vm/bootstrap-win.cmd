@echo off
rem Build and run the Figtree renderer on Windows, writing a log and a PNG
rem back to the shared folder. Run from the guest: \\host.lan\Data\bootstrap-win.cmd
setlocal
set LOG=\\host.lan\Data\build.log
echo === bootstrap start %DATE% %TIME% > %LOG%
if exist C:\figtree rmdir /s /q C:\figtree
mkdir C:\figtree
xcopy \\host.lan\Data C:\figtree /E /I /H /Y >> %LOG% 2>&1
where cargo >> %LOG% 2>&1
if errorlevel 1 (
  echo installing rustup >> %LOG%
  powershell -NoProfile -Command "[Net.ServicePointManager]::SecurityProtocol='Tls12'; Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile C:\rustup-init.exe" >> %LOG% 2>&1
  C:\rustup-init.exe -y --profile minimal --default-toolchain stable --default-host x86_64-pc-windows-gnu >> %LOG% 2>&1
)
set PATH=%USERPROFILE%\.cargo\bin;%PATH%
cd /d C:\figtree
cargo build -p figtree-ui --features renderer --bin render-dialog >> %LOG% 2>&1
target\debug\render-dialog.exe --spec spec\dialogs.json --id sppeachw.dll:138 --out \\host.lan\Data\out\gj_windows.png >> %LOG% 2>&1
echo === bootstrap exit %ERRORLEVEL% >> %LOG%
