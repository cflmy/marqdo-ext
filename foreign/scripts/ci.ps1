param(
    [Parameter(Mandatory = $true)][string]$MarqdoBin,
    [Parameter(Mandatory = $true)][string]$StdlibDir,
    [string]$Python = "python"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
Set-Location $Root

$env:MARQDO_BIN = $MarqdoBin
$env:MARQDO_STDLIB_DIR = $StdlibDir

& $MarqdoBin --version
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& $MarqdoBin check index.mq.md
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& $Python -c "from pathlib import Path; compile(Path('scripts/run_cases.py').read_text(encoding='utf-8'), 'scripts/run_cases.py', 'exec')"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

& $Python scripts/run_cases.py
exit $LASTEXITCODE
