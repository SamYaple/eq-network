# usage: outage.ps1 <name of a branch>
# Takes the network from a Windows computer for a while, with a session whose
# both ends are on it and use the address of an adapter that nothing else needs.
param([string]$Name)
$here = $PSScriptRoot
$commit = python "$here/../versions.py" commit $Name
git checkout -q --detach $commit
python "$here/../versions.py" is-broken $Name
if ($LASTEXITCODE -eq 0) {
  python "$here/../versions.py" break $Name
  git diff --stat
}
New-Item -ItemType Directory -Force crates/eq-network-transport/examples | Out-Null
Copy-Item "$here/outage.rs" crates/eq-network-transport/examples/
cargo build --release -q -p eq-network-transport --features test-link --example outage
if ($LASTEXITCODE) { exit 0 }
"=== $Name at $(git rev-parse HEAD)"
$nic = Get-NetAdapter | Where-Object Name -like 'vEthernet*' | Select-Object -First 1
if (-not $nic) {
  New-VMSwitch -Name spare -SwitchType Internal | Out-Null
  New-NetIPAddress -InterfaceAlias 'vEthernet (spare)' -IPAddress 10.9.0.2 -PrefixLength 24 | Out-Null
  Start-Sleep 5
  $nic = Get-NetAdapter -Name 'vEthernet (spare)'
}
$ip = (Get-NetIPAddress -InterfaceIndex $nic.ifIndex -AddressFamily IPv4).IPAddress
New-NetFirewallRule -DisplayName outage -Direction Inbound -Protocol UDP -LocalPort 9200-9299 -Action Allow | Out-Null
$play = "$PWD\target\release\examples\outage.exe"
$port = 9200
foreach ($away in 0, 1, 4) {
  $port++
  $server = Start-Process -FilePath $play -ArgumentList 'serve', "0.0.0.0:$port", '45' -PassThru -NoNewWindow
  Start-Sleep -Milliseconds 700
  $job = Start-Job -ScriptBlock {
    param($name, $away)
    if (-not $away) { return }
    Start-Sleep 5
    $clock = [Diagnostics.Stopwatch]::StartNew()
    Disable-NetAdapter -Name $name -Confirm:$false
    Start-Sleep $away
    Enable-NetAdapter -Name $name -Confirm:$false
    while ((Get-NetIPAddress -InterfaceAlias $name -AddressFamily IPv4 -ErrorAction SilentlyContinue).AddressState -ne 'Preferred') { Start-Sleep -Milliseconds 100 }
    "  the address was gone for at most $([math]::Round($clock.Elapsed.TotalSeconds, 1)) s"
  } -ArgumentList $nic.Name, $away
  "adapter off for $away s"
  & $play $(if ($env:KIND) { $env:KIND } else { "titanium" }) "${ip}:$port" 32
  Wait-Job $job -Timeout 40 | Out-Null
  Receive-Job $job
  if (-not $server.HasExited) { Stop-Process -Id $server.Id }
}
'=== done'
exit 0
