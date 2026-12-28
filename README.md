<div align="center">

<p align="center">
  <img src="assets/logo.png" alt="Robocert" width="130">
</p>

<img src="docs/assets/robocert-banner.png" alt="Robocert" />


**Mediu de învățare a algoritmilor pentru elevi. Elevul scrie comenzi simple, iar robotul Robodes merge pe câmp în opt direcții și desenează linii colorate.**

[![Licență](https://img.shields.io/badge/licen%C8%9B%C4%83-GPL--3.0-3b82f6?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024-B7410E?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![egui](https://img.shields.io/badge/UI-egui%20%2F%20eframe-EB8137?style=flat-square)](https://github.com/emilk/egui)
[![Windows](https://img.shields.io/badge/Windows-7%20%7C%2010%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white)](#windows-7-32-și-64-de-biți)
[![Linux](https://img.shields.io/badge/Linux-AppImage-FCC624?style=flat-square&logo=linux&logoColor=black)](packaging/linux/)
[![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon%20%7C%20Intel-000000?style=flat-square&logo=apple&logoColor=white)](#macos)

[**Pagina programului**](https://nazdravan.github.io/robocert/) · [Pornire rapidă](#pornire-rapidă) · [Limbajul](#limbajul) · [Analizorul de cod](#analizorul-de-cod) · [Modificări](CHANGELOG.md) · [Releases](../../releases) · [Issues](../../issues)

**Română** · [English](README.en.md) · [Русский](README.ru.md)

</div>

<br />

Rescris în **Rust** după programul „Robocert” („Робочерт”, versiunea 1.10).
Fișierele `.rbc` din versiunea veche se deschid și rulează fără modificări, iar
programele salvate aici se deschid și în Robocert 1.10.

<img src="docs/assets/screenshot.png" alt="Robocert: exemplul original „Floare” după execuție" />

## Pornire rapidă

Arhivele gata construite sunt pe pagina [Releases](../../releases):

```
robocert-<versiune>-linux-x86_64.AppImage         # Linux, un singur fișier
robocert-<versiune>-linux-x86_64.deb              # Ubuntu / Debian / Mint
robocert-<versiune>-linux-x86_64.tar.gz           # Linux, arhivă
robocert-<versiune>-macos-universal.dmg           # macOS (Apple Silicon și Intel)
robocert-<versiune>-windows-x64.msi               # Windows 10/11, 64 de biți, instalator
robocert-<versiune>-windows-x86.msi               # Windows 10/11, 32 de biți, instalator
robocert-<versiune>-windows-x64-portable.zip      # Windows 10/11, 64 de biți
robocert-<versiune>-windows-x86-portable.zip      # Windows 10/11, 32 de biți
robocert-<versiune>-windows7-x86-portable.zip     # Windows 7, 8, 10, 11 (32 și 64 de biți)
SHA256SUMS.txt                                    # sumele de control
```

Pe fiecare platformă:

- **Windows:** `.msi`-ul instalează Robocert în *Program Files* sau în alt
  dosar ales la instalare, cu scurtătură în meniul Start și, dacă e bifată, pe
  desktop, iar fișierele `.rbc` se deschid cu dublu-click. Pentru mai multe
  calculatoare: `msiexec /i robocert-*.msi /qn`, cu
  `INSTALLFOLDER="D:\Robocert"` pentru alt dosar și `DESKTOPSHORTCUT=""` fără
  scurtătura de pe desktop. Fără instalare: se dezarhivează zip-ul și se
  pornește `Robocert.exe`;
- **Linux:** AppImage-ul se face executabil și se pornește
  (`chmod +x robocert-*.AppImage && ./robocert-*.AppImage`); pe Ubuntu / Debian
  se poate instala `.deb`-ul (`sudo apt install ./robocert-*.deb`);
- **macOS:** se deschide `.dmg`-ul și `Robocert.app` se trage peste
  *Applications*. Nu e semnată cu un certificat Apple, deci la prima pornire:
  click dreapta → *Deschide*, vezi [macOS](#macos).

### Din cod sursă

Trebuie instalat [Rust](https://rustup.rs). Apoi, în acest dosar:

```sh
cargo run --release                 # pornește aplicația
cargo run --release -- program.rbc  # deschide direct un fișier
```

Executabilul rezultat este în `target/release/` (`robocert.exe` pe Windows) și
poate fi copiat pe alte calculatoare: nu are nevoie de alte fișiere. Pentru
afișare se folosește OpenGL 2.0, ca să meargă și pe calculatoarele mai vechi
din laboratoare.

---

## Ce e nou față de versiunea originală

| | |
|---|---|
| **Interfață** | temă luminoasă și întunecată; interfața în română, rusă și engleză |
| **Editor** | numerotarea rândurilor, evidențierea sintaxei, butoane care inserează comenzile, variante propuse în timp ce scrii, indentare automată, formatare |
| **Execuție** | animație fluidă, rândul curent evidențiat în editor; pas cu pas, pauză, viteză reglabilă sau instant |
| **Analizor** | programul e verificat în timp ce scrii, cu sugestii de corectură ([detalii](#analizorul-de-cod)) |
| **Limbi** | cuvintele-cheie pot fi scrise în română, rusă sau engleză, cu sau fără diacritice |
| **Fișiere** | programul și tab-urile deschise se păstrează între porniri; deschidere din linia de comandă |

Ce avea originalul rămâne: mai multe fișiere deschise în tab-uri, regimul
manual (cu înregistrarea comenzilor în editor), salvarea imaginii câmpului,
bara de stare cu `Linie [0/1]` și `Margine [0/1]`, panoul de comenzi avansate.

---

## Limbajul

Un program are proceduri (opțional), apoi algoritmul între
`INCEPUT DE ALGORITM` și `SFIRSIT DE ALGORITM`. O comandă pe rând; un rând care
începe cu `*` e comentariu.

| Comandă | Ce face |
|---|---|
| `PAS` | un pas înainte, cu linie în culoarea curentă |
| `SALT` | un pas înainte, fără linie |
| `ROTIRE 45` / `ROTIRE 90` | rotire în sensul acelor de ceasornic |
| `CULOARE=ROSU`, `CULOARE+`, `CULOARE-` | culoarea liniilor: una din 16, următoarea sau precedenta |
| `ANULEAZA` / `RESTITUIE` | robotul dispare de pe câmp / reapare; programul continuă |
| `CICLU. EXECUTA N ORI` … `SFIRSIT CICLU` | repetă de N ori |
| `CICLU. EXECUTA PINA CIND [NU E] condiție` … `SFIRSIT CICLU` | repetă cât timp condiția e adevărată |
| `CONDITIA. DACA [NU E] condiție` / `ATUNCI` … `ALTFEL` … `SFIRSIT DACA` | ramificare (`ALTFEL` poate lipsi) |
| `PROCEDURA Nume` … `SFIRSIT PROCEDURA` | definește o procedură (înainte de algoritm) |
| `EXECUTA Nume` | apelează procedura |

Condiții: `MARGINE` (pasul următor ar ieși din câmp) și `LINIE` (în față e deja
o linie sau marginea). Robotul pornește din colțul din stânga-sus și privește
spre dreapta. Câmpul are implicit 16 × 20 de celule.

Culorile, în ordinea pentru `CULOARE+`: `NEGRU`, `BRUN`, `VERDE INTUNECAT`,
`BEJ`, `ALBASTRU INTUNECAT`, `VIOLET`, `TUROCOAZ`, `GRI`, `ARGINTIU`, `ROSU`,
`VERDE`, `GALBEN`, `ALBASTRU`, `LILIACHIU`, `LBASTRU-DESCHIS`, `STRAVEZIU`
(cu `STRAVEZIU`, `PAS` nu lasă linie). Butoanele scriu numele exact ca
Robocert 1.10, inclusiv `TUROCOAZ` și `LBASTRU-DESCHIS`, ca programele să
ruleze și acolo; se acceptă și `TURCOAZ`, `ALBASTRU-DESCHIS`.

### Cuvintele-cheie în trei limbi

| Română | English | Русский |
|---|---|---|
| `INCEPUT DE ALGORITM` / `SFIRSIT DE ALGORITM` | `ALGORITHM BEGIN` / `ALGORITHM END` | `НАЧАЛО АЛГОРИТМА` / `КОНЕЦ АЛГОРИТМА` |
| `PAS` · `SALT` | `STEP` · `JUMP` | `ШАГ` · `ПРЫЖОК` |
| `ROTIRE 45` · `ROTIRE 90` | `ROTATE 45` · `ROTATE 90` | `ПОВОРОТ 45` · `ПОВОРОТ 90` |
| `CULOARE` | `COLOR` | `ЦВЕТ` |
| `ANULEAZA` · `RESTITUIE` | `DESTROY` · `REBUILD` | `УНИЧТОЖИТЬ` · `ВОССТАНОВИТЬ` |
| `CICLU. EXECUTA N ORI` | `CYCLE. EXECUTE N TIMES` | `ЦИКЛ. ВЫПОЛНИТЬ N РАЗ` |
| `CICLU. EXECUTA PINA CIND` | `CYCLE. EXECUTE WHILE` | `ЦИКЛ. ВЫПОЛНЯТЬ ПОКА` |
| `SFIRSIT CICLU` | `END OF CYCLE` | `КОНЕЦ ЦИКЛА` |
| `CONDITIA. DACA` · `ATUNCI` · `ALTFEL` · `SFIRSIT DACA` | `CONDITION. IF` · `THEN` · `ELSE` · `END OF CONDITION` | `УСЛОВИЕ. ЕСЛИ` · `ТОГДА` · `ИНАЧЕ` · `КОНЕЦ УСЛОВИЯ` |
| `MARGINE` · `NU E MARGINE` · `LINIE` · `NU E LINIE` | `BORDER` · `NOT BORDER` · `LINE` · `NOT LINE` | `КРАЙ` · `НЕ КРАЙ` · `ЛИНИЯ` · `НЕ ЛИНИЯ` |
| `PROCEDURA` · `SFIRSIT PROCEDURA` · `EXECUTA` | `PROCEDURE` · `END OF PROCEDURE` · `EXECUTE` | `ПРОЦЕДУРА` · `КОНЕЦ ПРОЦЕДУРЫ` · `ВЫПОЛНИТЬ` |

Literele mari sau mici, diacriticele (`ÎNCEPUT`, `SFÂRȘIT`, `PÎNĂ CÎND`) și
spațiile în plus nu contează.

### Taste rapide

| Tastă | Acțiune |
|---|---|
| **F5** | execută / pauză |
| **F6** | pas cu pas |
| **Esc** | stop |
| **F7** | verifică |
| **Ctrl+Shift+F** | formatează |
| **Ctrl+N / Ctrl+O / Ctrl+S / Ctrl+W** | tab nou / deschide / salvează / închide tab-ul |
| **↑ / Shift+↑ / → / Shift+→** | în regim manual: PAS / SALT / ROTIRE 45 / ROTIRE 90 |

---

## Analizorul de cod

<img src="docs/assets/analizor.png" alt="Analizorul de cod cu erori și sugestii" />

Programul este analizat la fiecare modificare (se poate opri din *Setări*;
atunci analiza se face cu **Verifică** / F7). Analizorul le găsește pe toate
greșelile, nu doar pe prima:

- cuvintele greșite sunt subliniate ondulat (roșu = eroare, galben = avertisment);
- lista **Probleme** de sub editor arată toate erorile și avertismentele;
  un click duce cursorul la rândul respectiv;
- pentru cuvinte scrise greșit se propune corectura („Poate ați vrut SALT?”),
  aplicabilă cu butonul **Corectează**, și pentru nume de proceduri;
- programul cu erori nu pornește; avertismentele nu blochează rularea.

| Tip | Ce se detectează |
|---|---|
| **Erori** (ca în Robocert 1.10) | lipsa sau repetarea lui `INCEPUT` / `SFIRSIT DE ALGORITM`; comenzi înainte de început sau după sfârșit; comenzi și condiții necunoscute; `CICLU … N ORI` cu N lipsă sau 0; proceduri fără sfârșit, inexistente sau definite de două ori; cicluri și condiții neînchise sau închise de prea multe ori; culori necunoscute; rotiri cu alt unghi decât 45 sau 90 |
| **Avertismente** | proceduri nefolosite; cicluri `PINA CIND` care nu mută robotul (pot rula la nesfârșit); proceduri care se apelează pe ele însele fără oprire; algoritm gol; ciclu închis în interiorul unei condiții |

### Decizii luate acolo unde comportamentul vechi nu era documentat

Robocert 1.10 nu are documentație, iar programul vechi nu poate fi pornit pe
Mac sau Linux. Comportamentul a fost dedus din exemplele originale și din
textele programului:

- robotul pornește din nodul (0, 0), privind spre est, iar rotirea e în sensul
  acelor de ceasornic: doar așa exemplele originale desenează fără să iasă din
  câmp;
- `LINIE` este adevărat și când în față e marginea câmpului, ca la Cangurul;
- ciclurile și condițiile se potrivesc **prin text**, ca în original: în
  `zigzag2.rbc` un `SFIRSIT CICLU` stă în ramura `ATUNCI` și închide ciclul din
  afara condiției. La execuție, `SFIRSIT CICLU` închide ciclul deschis cel mai
  recent. Programul rulează la fel; analizorul arată doar un avertisment;
- `zigzag2.rbc` iese din câmp lângă colțul din stânga-jos după 191 de linii;
  probabil se oprea cu eroare și în original;
- `ANULEAZA` face robotul să dispară cu o animație scurtă, iar `RESTITUIE` îl
  readuce; programul nu se oprește și robotul continuă să deseneze;
- `PAS` și `ORI` în română: stau în exe în același loc ca `ШАГ` și `РАЗ`.

---

## Windows 7 (32 și 64 de biți)

Un `.exe` construit normal cere Windows 10+ (cerință a Rust de la versiunea
1.78). Pentru laboratoarele cu Windows 7 există o variantă separată, construită
din Linux cu:

```sh
packaging/windows7/package.sh   # rezultatul: dist/release/robocert-<versiune>-windows7-x86-portable.zip
```

Scriptul instalează singur Rust nightly în `.cache/` și descarcă ce îi trebuie;
din sistem cere doar `curl`, `7z` și compilatorul MinGW pe 32 de biți
(`mingw-w64-gcc` pe Arch, `gcc-mingw-w64-i686` pe Debian/Ubuntu). Arhiva merge
pe Windows 7, 8, 10 și 11, pe 32 și pe 64 de biți, fără instalare:

- folosește `msvcrt.dll` (există pe orice Windows 7), nu UCRT, care pe
  Windows 7 cere actualizarea KB2999226;
- `combase.dll` din arhivă redirecționează o funcție pe care bibliotecile Rust
  noi o caută acolo, dar care pe Windows 7 este în `ole32.dll`;
- dosarul `soft-gl` conține Mesa (OpenGL software). Dacă placa video nu are
  driver cu OpenGL 2.0, programul se repornește singur cu Mesa. Se poate forța
  cu `Robocert.exe --software-gl`;
- în această variantă lipsește doar suportul pentru cititoare de ecran
  (biblioteca respectivă cere Windows 8+).

**Atenție:** varianta nu a fost încă pornită pe un Windows 7 real.

---

## macOS

Imaginea de disc `robocert-<versiune>-macos-universal.dmg` conține
`Robocert.app`, un singur program pentru Mac-urile cu Apple Silicon și cu
Intel, de la macOS 10.13 în sus. Se construiește pe un Mac (în release, pe
runner-ul macOS din GitHub Actions):

```sh
packaging/macos/package.sh   # rezultatul: dist/release/robocert-<versiune>-macos-universal.dmg
```

Aplicația are doar o semnătură ad-hoc, așa că Gatekeeper o blochează la prima
pornire. Se deschide cu click dreapta → *Deschide* sau o dată din Terminal:

```sh
xattr -dr com.apple.quarantine /Applications/Robocert.app
```

---

## Structura codului

| Fișier | Conținut |
|---|---|
| `src/lang.rs` | cuvintele-cheie, analiza rândurilor, potrivirea textuală a blocurilor, compilatorul |
| `src/check.rs` | avertismentele și sugestiile de corectură |
| `src/vm.rs` | mașina virtuală care execută câte o acțiune pe rând |
| `src/world.rs` | câmpul, cele opt direcții, liniile colorate |
| `src/rbc.rs` | citirea și scrierea fișierelor `.rbc` (RTF în cp1251) |
| `src/picture.rs` | imaginea PNG a câmpului |
| `src/app.rs`, `src/app/` | interfața grafică (egui / eframe): câmpul și robotul, tab-urile, regimul manual, bara de stare |
| `src/i18n.rs` | textele interfeței în română, rusă și engleză |
| `examples/` | cele 7 exemple din Robocert 1.10, formatate („Zigzag 2” are și finalul corectat); fișierele originale, neschimbate, sunt în `tests/originale/` |
| `tools/ref-sim.py` | simularea de referință a exemplelor, scrisă separat de program: din ea vin pornirea robotului și numărul de linii verificat de teste |
| `assets/` | logo-ul și iconițele (generate cu `python3 assets/art/make.py`), fonturile; bannerul cu `python3 assets/banner.py ROBOCERT -o docs/assets/robocert-banner.png --color "#3b82f6"` |
| `packaging/` | AppImage, `.deb` și arhiva pentru Linux, `Robocert.app` (`.dmg`) pentru macOS, `.msi` și arhivele pentru Windows 10/11, arhiva pentru Windows 7 |

---

## Release

Versiunea există într-un singur loc, `Cargo.toml`, și se schimbă cu
`packaging/version.sh set 2.1.0`. Release-urile sunt **automate**: la un push
pe `main` cu o versiune încă nepublicată, GitHub Actions construiește pachetele
pentru toate platformele și publică release-ul. Detalii în
[`docs/releasing.md`](docs/releasing.md).

## Teste

```sh
cargo test
```

Testele verifică limbajul, fișierele `.rbc`, rularea tuturor exemplelor
originale (cu numărul exact de linii desenate) și interfața: apasă butoanele
reale fără fereastră. Cu `ROBOCERT_SHOTS=<dosar> cargo test` se salvează și
capturi de ecran (cele din `docs/assets/` sunt făcute așa).

## Licență

Robocert 2 este software liber, distribuit sub licența
[GNU General Public License v3](LICENSE) sau, la alegere, orice versiune
ulterioară (`GPL-3.0-or-later`). Copyright © 2026 Nicolae Postica.

Fonturile incluse și crate-urile Rust au licențele lor, enumerate în
[NOTICE](NOTICE). Fiecare pachet conține `NOTICE`, licențele fonturilor și
`THIRD-PARTY.txt`, cu textul complet al licenței fiecărui crate.
