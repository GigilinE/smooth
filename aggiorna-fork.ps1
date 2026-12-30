# Porta nel nostro fork l'ultima versione di Smooth e ricompila (vedi FORK.md).
#   .\aggiorna-fork.ps1                 unisce l'ultima versione pubblicata, prova e compila
#   .\aggiorna-fork.ps1 -SoloCompila    prova e compila quello che c'è
# Non installa e non pubblica nulla: alla fine dice come farlo.
param([switch]$SoloCompila)
$ErrorActionPreference = 'Stop'
$qui = $PSScriptRoot
$ramo = 'avvio-claude'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
# Fuori dalla cartella dei progetti: Syncthing manderebbe gigabyte di file temporanei agli altri computer, e li blocca mentre si compila.
$uscita = Join-Path $env:LOCALAPPDATA 'smooth-fork\target'

function Invoke-Git {
    # La cartella può appartenere agli amministratori: l'eccezione vale solo per questi comandi.
    & git -c "safe.directory=$($qui -replace '\\','/')" -C $qui @args
    if ($LASTEXITCODE) { throw "git $($args -join ' ') non riuscito" }
}
function Invoke-Cargo {
    & $cargo @args
    if ($LASTEXITCODE) { throw "cargo $($args -join ' ') non riuscito" }
}

if ((Invoke-Git branch --show-current) -ne $ramo) { throw "Passa prima al ramo $ramo." }
if (-not $SoloCompila) {
    if (Invoke-Git status --porcelain) { throw 'Ci sono modifiche non salvate in un commit: salvale prima di aggiornare.' }
    Invoke-Git fetch upstream --no-tags main
    # Solo versioni pubblicate: il ramo principale può contenere lavori a metà.
    $tag = & gh release view -R fursonek/smooth --json tagName --jq .tagName
    if ($LASTEXITCODE -or -not $tag) { throw 'Ultima versione di Smooth non trovata su GitHub.' }
    Invoke-Git fetch upstream --no-tags "refs/tags/${tag}:refs/tags/$tag"
    Write-Host "Ultima versione di Smooth: $tag"
    & git -c "safe.directory=$($qui -replace '\\','/')" -C $qui merge --no-edit $tag
    if ($LASTEXITCODE) {
        throw "Unione con conflitti: sistemali e fai il commit, poi .\aggiorna-fork.ps1 -SoloCompila. Per rinunciare: git merge --abort"
    }
}

Push-Location $qui
$prima = $env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR = $uscita
    Invoke-Cargo test --workspace
    # Gli aggiornamenti dall'interno del programma si cercano nel nostro fork, non nell'originale che toglierebbe l'isola.
    $env:SMOOTH_REPO = 'GigilinE/smooth'
    Invoke-Cargo build --release -p smooth-shell
} finally {
    Remove-Item Env:SMOOTH_REPO -ErrorAction Ignore
    $env:CARGO_TARGET_DIR = $prima
    Pop-Location
}
Write-Host "`nPronto: $uscita\release\smooth.exe"
Write-Host "Per provarlo accanto alla barra di Windows:  & '$uscita\release\smooth.exe' --try"
Write-Host "Per installarlo al posto di quello in uso:   & '$uscita\release\smooth.exe' --install"
