# Runs the kept test program of the crash check under the debugger and shows where it crashes.
$ErrorActionPreference = 'Continue'
$cdb = @(Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\Debuggers\x64\cdb.exe', 'C:\Program Files\Windows Kits\10\Debuggers\x64\cdb.exe' -ErrorAction SilentlyContinue)[0].FullName
$root = (Get-Location).Path
$deps = "$root\target\debug\deps"
New-Item -ItemType Directory -Force $deps | Out-Null
Copy-Item "$env:RUNNER_TEMP\program\*" $deps
$exe = @(Get-ChildItem "$deps\*.exe")[0].FullName
Set-Location crates\eq-client-render
$env:CARGO_MANIFEST_DIR = (Get-Location).Path
function Try-Tests([string]$name, [string[]]$arguments) {
  $log = "$env:RUNNER_TEMP\tests.txt"
  & $exe @arguments *> $log
  $code = $LASTEXITCODE
  $passed = @(Select-String -Path $log -Pattern '\.\.\. ok$').Count
  "== ${code}: $name, $passed passed"
  Get-Content $log | Select-Object -Last 3 | ForEach-Object { "   $_" }
}
foreach ($n in 1..4) { Try-Tests "sound tests, run $n" @('sounds::') }
Try-Tests 'sound tests on one thread' @('sounds::', '--test-threads', '1')
Try-Tests 'two tests: the order of systems, a sound without a device' @('systems_that_share_data_keep_a_fixed_order', 'a_sound_plays_to_its_end_with_or_without_an_audio_output')
$symbols = "$deps;srv*$env:RUNNER_TEMP\symbols*https://msdl.microsoft.com/download/symbols"
$commands = '.lastevent; .exr -1; .echo ==stack; kn 90; .echo ==modules; lm; q'
foreach ($arguments in @(, @('sounds::')), @(, @())) {
  "== debugger: $($arguments[0])"
  $given = @('-g', '-G', '-lines', '-y', $symbols, '-c', $commands, $exe) + @($arguments[0])
  & $cdb @given *> "$env:RUNNER_TEMP\debugger.txt"
  Select-String -Path "$env:RUNNER_TEMP\debugger.txt" -NotMatch -Pattern '^test |^ModLoad|^NatVis|^running ' | ForEach-Object { $_.Line } | Select-Object -Last 330
}
exit 0
