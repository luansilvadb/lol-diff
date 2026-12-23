# Publishes a new version. Only the entry point: the release itself is scripts/release.ts.
# Usage: .\publicar.ps1 [patch|minor|major|publish] [-DryRun]
[CmdletBinding()]
param(
    [ValidateSet('patch', 'minor', 'major', 'publish')]
    [string]$Target = 'patch',
    [switch]$DryRun
)

$releaseArgs = @($Target.ToLowerInvariant())
if ($DryRun) { $releaseArgs += '--dry-run' }

Push-Location -LiteralPath $PSScriptRoot
try {
    $global:LASTEXITCODE = 1  # what remains if npm cannot even start
    # npm.cmd, not npm.ps1, which rebuilds the arguments by re-reading the text of this line.
    & npm.cmd run release -- @releaseArgs
}
finally { Pop-Location }
exit $global:LASTEXITCODE
