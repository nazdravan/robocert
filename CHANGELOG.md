# Jurnalul modificărilor

**Română** · [English](CHANGELOG.en.md) · [Русский](CHANGELOG.ru.md)

Modificările importante din fiecare versiune. Numerotarea urmează
[Semantic Versioning](https://semver.org/lang/ro/).

## [2.1.1] — 2026-12-28

### Schimbat

- Exemplele din meniu și din pachete sunt formatate: ciclurile, condițiile și
  procedurile sunt indentate. Desenează la fel ca înainte.

### Reparat

- Exemplul „Zigzag 2” se termină normal pe câmpul 16 × 20. Până acum, după ce
  termina desenul, robotul încerca să iasă din câmp și apărea o eroare.

## [2.1.0] — 2026-12-28

### Schimbat

- Robotul e desenat din nou: un robot zburător cu ochi, brațe albastre și două
  motoare cu flăcări, care pâlpâie cât se deplasează. Becul de pe spate arată
  în continuare culoarea creionului.
- Când iese din câmp, robotul devine roșu, cu ochii în X și motoarele stinse.
- Pe tema întunecată, robotul are un contur deschis și se vede mai bine.
- Iconița aplicației e nouă: fața robotului pe fundal albastru. Se recunoaște și
  la mărimi mici.
- Exemplele din meniu se deschid în limba interfeței: comenzile, titlul și
  numele din meniu. În rusă rămân exact cele originale.

## [2.0.0] — 2026-11-17

Prima versiune rescrisă în Rust după programul „Robocert” 1.10. Fișierele
`.rbc` din versiunea veche se deschid și rulează fără modificări, iar
programele salvate se deschid și în Robocert 1.10.

- Limbajul original: `PAS`, `SALT`, `ROTIRE 45` / `ROTIRE 90`, `CULOARE`
  (16 culori), `ANULEAZA` / `RESTITUIE`, cicluri, condiții și proceduri.
  Cuvintele-cheie se pot scrie în română, rusă sau engleză, cu sau fără
  diacritice.
- Editor cu numerotarea rândurilor, evidențierea sintaxei, butoane care
  inserează comenzile, variante propuse în timp ce scrii, indentare automată
  și **Formatează**.
- Analizorul verifică programul în timp ce scrii și propune corecturi.
- Execuție animată, cu rândul curent evidențiat; pas cu pas, pauză, viteză
  reglabilă sau instant.
- Mai multe fișiere deschise în tab-uri, regimul manual cu înregistrarea
  algoritmului, salvarea imaginii câmpului și bara de stare cu Linie și
  Margine, ca în original.
- Temă luminoasă și întunecată; interfața în română, rusă și engleză.
- Butonul **Caută actualizări** din Setări.
- Pachete pentru Windows (inclusiv Windows 7), Linux și macOS.

[2.1.1]: https://github.com/nazdravan/robocert/releases/tag/v2.1.1
[2.1.0]: https://github.com/nazdravan/robocert/releases/tag/v2.1.0
[2.0.0]: https://github.com/nazdravan/robocert/releases/tag/v2.0.0
