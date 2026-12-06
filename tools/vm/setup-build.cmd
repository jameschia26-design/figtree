@echo off
rem One-shot build setup for the Windows 11 test VM.
rem No share is needed: the repo is fetched by the operator, this script installs
rem the MSVC linker and Rust, builds the renderer, and posts the PNG + log back
rem to the host upload endpoint given as %1 (e.g. http://172.17.0.1:8099).
setlocal
set UPLOAD=%1
set SRC=%~dp0..\..
set LOG=C:\figtree-build.log
echo === setup start %DATE% %TIME% > "%LOG%"
echo upload=%UPLOAD% >> "%LOG%"

where link.exe >> "%LOG%" 2>&1
if errorlevel 1 (
  echo installing build tools >> "%LOG%"
  winget install --id Microsoft.VisualStudio.2022.BuildTools -e --silent --accept-source-agreements --accept-package-agreements --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" >> "%LOG%" 2>&1
)

where cargo >> "%LOG%" 2>&1
if errorlevel 1 (
  echo installing rustup >> "%LOG%"
  powershell -NoProfile -Command "[Net.ServicePointManager]::SecurityProtocol='Tls12'; Invoke-WebRequest -Uri https://win.rustup.rs/x86_64 -OutFile C:\rustup-init.exe" >> "%LOG%" 2>&1
  C:\rustup-init.exe -y --profile minimal --default-toolchain stable --default-host x86_64-pc-windows-msvc >> "%LOG%" 2>&1
)

for /f "usebackq tokens=*" %%i in (`"%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set VSDIR=%%i
if defined VSDIR call "%VSDIR%\VC\Auxiliary\Build\vcvars64.bat" >> "%LOG%" 2>&1

set PATH=%USERPROFILE%\.cargo\bin;%PATH%
cd /d "%SRC%"
cargo build -p figtree-ui --features renderer --bin render-dialog >> "%LOG%" 2>&1
echo build exit %ERRORLEVEL% >> "%LOG%"
set OUTDIR=%CD%\out
if not exist "%OUTDIR%" mkdir "%OUTDIR%"
target\debug\render-dialog.exe --spec spec\dialogs.json --id sppeachw.dll:138 --out "%OUTDIR%\gj_windows.png" >> "%LOG%" 2>&1

rem The same render doubles as the comparison image here: the reference captures
rem stay on the host, so this stage proves the diff tool builds and writes its
rem overlay and inventory report on Windows.
cargo build -p figtree-parity >> "%LOG%" 2>&1
echo parity build exit %ERRORLEVEL% >> "%LOG%"
target\debug\render-dialog.exe --spec spec\dialogs.json --id sppeachw.dll:138 --out "%OUTDIR%\gj_windows.png" --inventory "%OUTDIR%\gj_windows.controls.json" >> "%LOG%" 2>&1
target\debug\figtree-parity.exe align --figtree "%OUTDIR%\gj_windows.png" --vm "%OUTDIR%\gj_windows.png" --out "%OUTDIR%\align_windows.json" >> "%LOG%" 2>&1
echo parity align exit %ERRORLEVEL% >> "%LOG%"
target\debug\figtree-parity.exe diff --figtree "%OUTDIR%\gj_windows.png" --vm "%OUTDIR%\gj_windows.png" --crop 0,0,200,120 --out "%OUTDIR%\diff_windows.png" >> "%LOG%" 2>&1
echo parity diff exit %ERRORLEVEL% >> "%LOG%"
target\debug\figtree-parity.exe controls --spec spec\dialogs.json --id sppeachw.dll:138 --inventory "%OUTDIR%\gj_windows.controls.json" >> "%LOG%" 2>&1
echo parity controls exit %ERRORLEVEL% >> "%LOG%"

if not "%UPLOAD%"=="" (
  powershell -NoProfile -Command "if (Test-Path '%OUTDIR%\gj_windows.png') { Invoke-WebRequest -Method Put -InFile '%OUTDIR%\gj_windows.png' -Uri '%UPLOAD%/gj_windows.png' }" >> "%LOG%" 2>&1
  powershell -NoProfile -Command "foreach ($f in @('align_windows.json','diff_windows.png','gj_windows.controls.json')) { $p = Join-Path '%OUTDIR%' $f; if (Test-Path $p) { Invoke-WebRequest -Method Put -InFile $p -Uri ('%UPLOAD%/' + $f) } }" >> "%LOG%" 2>&1
  powershell -NoProfile -Command "Invoke-WebRequest -Method Put -InFile '%LOG%' -Uri '%UPLOAD%/build.log'" >> "%LOG%" 2>&1
)
echo === setup exit %ERRORLEVEL% >> "%LOG%"
