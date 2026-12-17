[CmdletBinding()]
param([Parameter(Mandatory)][string]$Log)
$ErrorActionPreference = 'Stop'
$rows = foreach ($line in Get-Content -LiteralPath $Log) {
    if ($line -match '^OpenXR: app ([0-9.]+) fps, target interval ([0-9.]+) ms, work avg ([0-9.]+) ms, max [0-9.]+ ms, over interval (\d+)/(\d+)') {
        [pscustomobject]@{ FPS=[double]$Matches[1]; Period=$Matches[2]; Work=[double]$Matches[3]; Over=[long]$Matches[4]; Frames=[long]$Matches[5] }
    }
}
foreach ($group in $rows | Group-Object Period) {
    $items = $group.Group
    $frames = ($items | Measure-Object Frames -Sum).Sum
    [pscustomobject]@{
        PeriodMs=$group.Name
        Windows=$items.Count
        MeanWindowFPS=[math]::Round(($items | Measure-Object FPS -Average).Average,2)
        MeanWindowWorkMs=[math]::Round(($items | Measure-Object Work -Average).Average,2)
        OverBudgetPct=[math]::Round(100*($items | Measure-Object Over -Sum).Sum/$frames,1)
    } | Format-Table -AutoSize
}
if (!$rows) { Write-Warning 'No complete focused FPS windows.' }
Select-String -LiteralPath $Log -Pattern '^OpenXR profile ms ' | ForEach-Object { $_.Line }
