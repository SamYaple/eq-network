# Runs the render crate's tests several times. If the test program crashes, Windows
# writes a dump and the debugger prints where.
param([int]$Times)
$ErrorActionPreference = 'Continue'
$dumps = Join-Path $env:RUNNER_TEMP 'dumps'
New-Item -ItemType Directory -Force $dumps | Out-Null
$key = 'HKLM:\SOFTWARE\Microsoft\Windows\Windows Error Reporting\LocalDumps'
New-Item -Force $key | Out-Null
New-ItemProperty -Force $key -Name DumpFolder -Value $dumps -PropertyType ExpandString | Out-Null
New-ItemProperty -Force $key -Name DumpType -Value 2 -PropertyType DWord | Out-Null
New-ItemProperty -Force $key -Name DumpCount -Value 3 -PropertyType DWord | Out-Null
$cdb = @(Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe', 'C:\Program Files\Windows Kits\10\Debuggers\x64\cdb.exe' -ErrorAction SilentlyContinue)[0]
"debugger: $cdb"
cargo test --locked -p eq-client-render --lib --no-run
"== ${LASTEXITCODE}: build"
$log = Join-Path $env:RUNNER_TEMP 'render.txt'
foreach ($n in 1..$Times) {
  $start = Get-Date
  cargo test --locked -p eq-client-render --lib *> $log
  $code = $LASTEXITCODE
  "== ${code}: render tests, run $n, $([int]((Get-Date) - $start).TotalSeconds) s, $((Select-String -Path $log -Pattern '\.\.\. ok$').Count) ok"
  if ($code -ne 0) { Select-String -Path $log -Pattern 'exit code|FAILED|panicked' | Select-Object -First 8 | ForEach-Object { "   $($_.Line)" } }
  foreach ($dump in Get-ChildItem $dumps -Filter *.dmp) {
    "   dump $($dump.Name) $([int]($dump.Length / 1MB)) MB"
    if ($cdb) { & $cdb.FullName -z $dump.FullName -y "$(Resolve-Path target\debug\deps);srv*$env:RUNNER_TEMP\symbols*https://msdl.microsoft.com/download/symbols" -c '.lines -e; .ecxr; r; k 40; lm; q' 2>&1 | Select-Object -Last 260 }
    Remove-Item $dump.FullName
  }
}
