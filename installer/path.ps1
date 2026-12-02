param(
    [ValidateSet("Install", "Remove")]
    [string]$Action,
    [string]$InstallPath
)

$current = [Environment]::GetEnvironmentVariable("Path", "Machine")
$entries = @($current -split ";" | Where-Object { $_ -and $_.TrimEnd("\") -ine $InstallPath.TrimEnd("\") })

if ($Action -eq "Install") {
    $entries += $InstallPath
}

[Environment]::SetEnvironmentVariable("Path", ($entries -join ";"), "Machine")
