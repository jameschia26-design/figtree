@echo off
rem One-shot build setup for the Windows 11 test VM.
rem Installs the MSVC linker (VS Build Tools), Rust (msvc host), then builds the
rem renderer and writes build.log + out\gj_windows.png back to the share.
rem Run from the guest: \\host.lan\Data\setup-build.cmd
setlocal
set SHARE=\\host.lan\Data
set LOG=%SHARE%\build.log
echo === setup start %DATE% %TIME% > "%LOG%"

where link.exe >> "%LOG%" 2>&1
if errorlevel 1 (
  echo installing build tools >> "%LOG%"
  winget install --id Microsoft.VisualStudio.2022.BuildTools -e --silent ^
    --accept-source-agreements --accept-package-agreements ^
    --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" >> "%LOG%" 2>&1
)

where cargo >> "%LOG%" 2>&1
if errorlevel 1 (
  echo installing rustup >> "%LOG%"
  powershell -NoProfile -Command "[Net.ServicePointManager]::SecurityProtocol='Tls12'; Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile C:\rustup-init.exe" >> "%LOG%" 2>&1
  C:\rustup-init.exe -y --profile minimal --default-toolchain stable --default-host x86_64-pc-windows-msvc >> "%LOG%" 2>&1
)

rem VS Build Tools registers itself on the machine PATH only in new shells; use vswhere.
for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set VSDIR=%%i
if defined VSDIR call "%VSDIR%\VC\Auxiliary\Build\vcvars64.bat" >> "%LOG%" 2>&1

set PATH=%USERPROFILE%\.cargo\bin;%PATH%
if exist C:\figtree rmdir /s /q C:\figtree
xcopy "%SHARE%" C:\figtree /E /I /H /Y >> "%LOG%" 2>&1
cd /d C:\figtree
cargo build -p figtree-ui --features renderer --bin render-dialog >> "%LOG%" 2>&1
target\debug\render-dialog.exe --spec spec\dialogs.json --id sppeachw.dll:138 --out "%SHARE%\out\gj_windows.png" >> "%LOG%" 2>&1
echo === setup exit %ERRORLEVEL% >> "%LOG%"
