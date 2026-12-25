$ErrorActionPreference = 'Continue'
function Step([string[]]$Command) { & $Command[0] $Command[1..($Command.Length - 1)]; "== ${LASTEXITCODE}: $Command" }
[Environment]::OSVersion.VersionString
rustc --version
$branches = Get-Content .github/windows-check/branches.txt
foreach ($line in $branches) {
    $name, $commit = $line -split ' '
    git checkout --quiet --force --detach $commit
    "======== $name $(git log --oneline -1)"
    Step @('cargo', 'test', '--workspace', '--locked', '--no-fail-fast')
    Step @('cargo', 'clippy', '--workspace', '--locked', '--all-targets', '--', '-D', 'warnings')
}
