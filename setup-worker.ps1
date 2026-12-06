param([switch]$ModelsOnly)
$ErrorActionPreference = 'Stop'
Set-Location -LiteralPath $PSScriptRoot
$python = 'worker/.venv/Scripts/python.exe'
function Invoke-Checked {
    param([string]$Executable, [string[]]$CommandArguments)
    & $Executable @CommandArguments
    if ($LASTEXITCODE -ne 0) { throw "$Executable exited with code $LASTEXITCODE" }
}
if (-not $ModelsOnly) {
    if (-not (Test-Path -LiteralPath $python)) {
        Invoke-Checked uv @('venv', '--python', '3.12', 'worker/.venv')
    }
    Invoke-Checked uv @('pip','install','--python',$python,'--index','https://download.pytorch.org/whl/cu124','torch==2.6.0+cu124','torchaudio==2.6.0+cu124')
    Invoke-Checked uv @('pip','install','--python',$python,'numpy==1.26.4','Cython==3.0.12','wheel','scipy<1.16')
    Invoke-Checked uv @('pip','install','--python',$python,'--no-build-isolation-package','madmom','-r','worker/requirements.txt')
}
Invoke-Checked $python @('-u','worker/worker.py','setup')
