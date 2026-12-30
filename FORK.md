# Questo fork

È [Smooth](https://github.com/fursonek/smooth) con un'isola in più, **Avvio Claude**: sincronizzazione fra i computer, traffico, computer
collegati e progetti con Claude aperto. Si accende in *Impostazioni → Isole*.

- `main` è uguale all'originale e non si tocca. Il nostro lavoro è sul ramo `avvio-claude`.
- I dati li scrive l'icona di Avvio Claude in `%LOCALAPPDATA%\ClaudeAvvio\smooth.json` (`finestra/smooth.go` nel suo progetto). Smooth legge
  il file ogni 3 secondi, solo mentre l'isola o il pannello si vedono. Oltre i 90 secondi il file è considerato vecchio.
- I clic aprono solo pagine di `claude-avvio-finestra.exe` (`stato`, `attivita`, `progetto "<nome>"`): il percorso non viene mai dal file.

## Aggiornare

`.\aggiorna-fork.ps1` unisce l'ultima versione pubblicata di Smooth, esegue i test e compila. Se due modifiche toccano le stesse righe si ferma
e lo dice: si sistemano, poi `.\aggiorna-fork.ps1 -SoloCompila`.

Compilare sempre con lo script: imposta `SMOOTH_REPO`, così il programma cerca gli aggiornamenti in questo fork. Senza, li cercherebbe
nell'originale, e accettandone uno l'isola sparirebbe.

I file di compilazione vanno in `%LOCALAPPDATA%\smooth-fork\target`, non nella cartella dei progetti, che è sincronizzata con Syncthing.
Per usare `cargo` a mano: `$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\smooth-fork\target"`.

## Dove sono le nostre modifiche

Tutto il codice è in due file nuovi, `crates/core/src/avvio.rs` e `crates/shell/src/avvio.rs`. Negli altri ci sono solo agganci di poche righe,
che si trovano cercando `avvio` (senza distinguere le maiuscole), e `SMOOTH_REPO` in `crates/core/src/release.rs`.
