param([switch]$ModelsOnly, [string]$Uv = 'uv', [string]$MadmomWheel, [string]$PythonVersion = '3.12')
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$python = 'worker/.venv/Scripts/python.exe'
function Invoke-Checked {
    param([string]$Executable, [string[]]$CommandArguments)
    $ErrorActionPreference = 'Continue'
    & $Executable @CommandArguments 2>&1 | ForEach-Object { Write-Host $_ }
    if ($LASTEXITCODE -ne 0) { throw "$Executable exited with code $LASTEXITCODE" }
}
if (-not $ModelsOnly) {
    if (-not (Test-Path -LiteralPath $python)) {
        Invoke-Checked $Uv @('venv', '--python', $PythonVersion, 'worker/.venv')
    }
    Invoke-Checked $Uv @('pip','install','--python',$python,'--index','https://download.pytorch.org/whl/cu124','torch==2.6.0+cu124','torchaudio==2.6.0+cu124')
    Invoke-Checked $Uv @('pip','install','--python',$python,'numpy==1.26.4','Cython==3.0.12','wheel','scipy<1.16')
    if ($MadmomWheel) {
        Invoke-Checked $Uv @('pip','install','--python',$python,'--no-deps',$MadmomWheel)
    }
    Invoke-Checked $Uv @('pip','install','--python',$python,'--no-build-isolation-package','madmom','-r','worker/requirements.txt')
}
for ($attempt = 1; $attempt -le 3; $attempt++) {
    try {
        Invoke-Checked $python @('-u','worker/worker.py','setup')
        break
    } catch {
        if ($attempt -eq 3) { throw }
        Write-Host "Model setup did not finish. Retrying with existing downloads ($attempt of 2)."
        Start-Sleep -Seconds (3 * $attempt)
    }
}
