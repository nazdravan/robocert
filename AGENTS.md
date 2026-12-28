# AGENTS.md

Robocert 2: rescrierea în Rust a programului „Robocert” 1.10 (Робочерт), făcută după
[Cangurul 3](https://github.com/nazdravan/cangurul). Limba proiectului: română (commituri,
comentarii, documentație).

## Comenzi

```sh
cargo test                                   # biblioteca (limbaj, .rbc, VM), interfața, ambalarea
cargo clippy --all-targets -- -D warnings    # ca în CI
python3 -m unittest discover -s site/tests   # pagina de prezentare
node --test 'site/tests/*.test.mjs'
ROBOCERT_SHOTS=docs/assets cargo test --bin robocert site_screenshots   # capturile din README/site
python3 assets/art/make.py                   # logo, iconițe, desenele robotului pentru site
python3 tools/ref-sim.py                     # simularea de referință a exemplelor originale
```

## Ce trebuie știut

- Nucleul e bibliotecă (`src/lib.rs`: `world`, `lang`, `check`, `vm`, `rbc`, `picture`);
  interfața (`src/main.rs`, `src/app.rs`, `src/app/`) o folosește.
- Compatibilitatea cu Robocert 1.10 e regula principală: testul `vm::tests::examples_match_reference`
  fixează numărul de linii desenate de fiecare exemplu din `examples/`, după
  simularea independentă `tools/ref-sim.py`.
  Nu schimba numerele ca să treacă un test.
- `examples/` = originalele din `tests/originale/`, formatate; „Zigzag 2” are și finalul corectat
  (`fix_zigzag2` din `tests/exemple.rs`). Originalele nu se modifică; după o schimbare
  a formatării: `ROBOCERT_FORMAT_EXAMPLES=1 cargo test --test exemple`.
- Ciclurile și condițiile se potrivesc prin text, nu ca blocuri (vezi `examples/zigzag2.rbc`);
  la execuție, `SFIRSIT CICLU` închide ciclul deschis cel mai recent.
- Cuvintele-cheie scrise de butoane sunt exact cele din exe-ul vechi (fără diacritice, cu
  `TUROCOAZ` / `LBASTRU-DESCHIS`), ca fișierele salvate să ruleze în Robocert 1.10.
- `.rbc` se salvează RTF cp1251 (`lang::to_rbc`), diacriticele românești ca `\uN?`.
- Glifele din etichete trebuie să existe în fonturi (egui panichează altfel; testele de UI prind asta).
- `UpgradeCode` din `packaging/windows/robocert.wxs` e al Robocertului; nu-l copia din Cangurul
  sau Furnica (testul `tests/ambalare.rs`).

## Git

- Commituri în română, propoziții simple.
- `main` se protejează cu ruleset-ul „Protect main”: orice modificare merge doar prin PR, de pe un
  branch separat (`git switch -c <tip>/<nume>`, `gh pr create --base main`). Nu împinge direct pe
  `main` și nu propune `--force`.
