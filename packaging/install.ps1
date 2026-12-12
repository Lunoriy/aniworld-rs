# Install aniworld and aniworld-w for the current user.
#   .\install.ps1                    -> %LOCALAPPDATA%\Programs\aniworld
#   .\install.ps1 -Prefix D:\Tools   -> D:\Tools
param([string]$Prefix = (Join-Path $env:LOCALAPPDATA 'Programs\aniworld'))

$ErrorActionPreference = 'Stop'
$here = if ($PSScriptRoot) { $PSScriptRoot } else { Split-Path -Parent $MyInvocation.MyCommand.Path }

New-Item -ItemType Directory -Force -Path $Prefix | Out-Null
Copy-Item (Join-Path $here 'aniworld.exe') (Join-Path $Prefix 'aniworld.exe') -Force
Copy-Item (Join-Path $here 'aniworld-w.cmd') (Join-Path $Prefix 'aniworld-w.cmd') -Force

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
$parts = @($userPath -split ';' | Where-Object { $_ })
if ($parts -notcontains $Prefix) {
    $newPath = (@($Prefix) + $parts) -join ';'
    [Environment]::SetEnvironmentVariable('Path', $newPath, 'User')
    Write-Host "Added $Prefix to your user PATH. Open a new terminal to use it."
}

& (Join-Path $Prefix 'aniworld.exe') --version
Write-Host "Installed to $Prefix"
Write-Host 'Try: aniworld web --host 0.0.0.0 --port 8080'
