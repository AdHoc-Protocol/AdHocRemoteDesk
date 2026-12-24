<#
.SYNOPSIS
  Adds or removes the Windows Firewall rule that lets viewers reach AdHoc RemoteDesk.

.DESCRIPTION
  Does nothing without -Action. The rules let in TCP connections to the program on one port, on the chosen network profiles, and
  UDP on the same port number (for a channel of UDP beside the one of TCP). The installer makes the same rules: same name, same
  default port (8765, the --listen port of the program).
  Needs an administrator. -WhatIf shows what would be done and changes nothing.

.PARAMETER Action
  Add: makes the rule new (an old one of the same name is removed first). Remove: removes it. Show: prints it.

.PARAMETER Program
  The program the rule is for. Default: adhoc-remotedesk.exe beside this script.

.PARAMETER Port
  The port the program listens on (--listen), for TCP and for UDP. Default 8765.

.PARAMETER Profile
  Private, Domain, Public: the networks the rule is on. Default: Private and Domain.

.EXAMPLE
  powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add
  powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Add -Port 9000 -Profile Private
  powershell -ExecutionPolicy Bypass -File firewall.ps1 -Action Remove
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [ValidateSet('Add', 'Remove', 'Show')]
    [string]$Action,
    [string]$Program = (Join-Path $PSScriptRoot 'adhoc-remotedesk.exe'),
    [ValidateRange(1, 65535)]
    [int]$Port = 8765,
    [ValidateSet('Private', 'Domain', 'Public')]
    [string[]]$Profile = @('Private', 'Domain')
)

$ErrorActionPreference = 'Stop'
$Name = 'AdHoc RemoteDesk'

if (-not $Action) {
    Write-Host "Nothing done: give -Action Add, Remove or Show. See: Get-Help $PSCommandPath"
    return
}

if ($Action -eq 'Show') {
    Get-NetFirewallRule -DisplayName $Name -ErrorAction SilentlyContinue |
        ForEach-Object {
            $port = $_ | Get-NetFirewallPortFilter
            $app = $_ | Get-NetFirewallApplicationFilter
            [pscustomobject]@{ Name = $_.DisplayName; Enabled = $_.Enabled; Profile = $_.Profile; Action = $_.Action
                               Protocol = $port.Protocol; LocalPort = $port.LocalPort; Program = $app.Program }
        }
    return
}

# the rule is changed: only an administrator may (a -WhatIf run only says what it would do)
if (-not $WhatIfPreference) {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    if (-not (New-Object Security.Principal.WindowsPrincipal $id).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Run this script as an administrator.'
    }
}

if ($Action -eq 'Remove') {
    if ($PSCmdlet.ShouldProcess($Name, 'Remove the firewall rule')) {
        Get-NetFirewallRule -DisplayName $Name -ErrorAction SilentlyContinue | Remove-NetFirewallRule
        Write-Host "Rules '$Name' removed."
    }
    return
}

# Add
if (-not (Test-Path -LiteralPath $Program)) {
    throw "The program is not there: $Program (give -Program)."
}
$Program = (Resolve-Path -LiteralPath $Program).Path
if ($PSCmdlet.ShouldProcess("$Name ($Program, TCP and UDP $Port, $($Profile -join ','))", 'Add the firewall rules')) {
    Get-NetFirewallRule -DisplayName $Name -ErrorAction SilentlyContinue | Remove-NetFirewallRule
    foreach ($proto in 'TCP', 'UDP') {
        New-NetFirewallRule -DisplayName $Name -Direction Inbound -Action Allow -Program $Program -Protocol $proto -LocalPort $Port `
            -Profile ($Profile -join ',') -Description 'Lets viewers connect to AdHoc RemoteDesk' | Out-Null
    }
    Write-Host "Rules '$Name' added: TCP and UDP $Port, $($Profile -join ' and '), $Program"
}
