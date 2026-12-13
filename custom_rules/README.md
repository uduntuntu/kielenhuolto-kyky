# custom_rules/

Tähän kansioon voit lisätä omia **sääntötiedostoja**, joita Kielenhuolto-kyky noudattaa niiden soveltamisalalla. Säännöt ovat käskeviä direktiivejä: aina näin, ei koskaan noin, korvaa X sanalla Y.

Omat säännöt voivat ohittaa oletusarvoiset tyyliohjeet ja patternisäännöt. Tekstilajiin soveltuvat kielioppi- ja oikeinkirjoitussäännöt ovat muutoin voimassa, ellei tehtävä perustele tarkoituksellista poikkeamaa.

## Mihin tätä käytetään

- **Kielletyt sanat** – sanat, joita et koskaan halua tekstiin
- **Pakolliset termit** – kuinka brändin tai tuotteen nimi kirjoitetaan
- **Korvaussäännöt** – "kun näet X, käytä Y"
- **Tyyliohjeet** – "vältä emojit aina", "käytä aina sinutteluja"
- **Projektikohtaiset reunaehdot** – "tämän asiakkaan teksteissä ei koskaan passiivia"

## Miten lisätä sääntö

1. Luo `.md`-tiedosto tähän kansioon (esim. `kielletyt_sanat.md`, `brandin_termit.md`)
2. Kirjoita säännöt selkeästi: mitä tehdä, mitä ei, miksi
3. Kielenhuolto-kyky lukee tehtävään soveltuvat säännöt ja noudattaa niitä koko työn ajan

## Sääntöhierarkia

Noudata juuren [SKILL.md](../SKILL.md#sääntöhierarkia)-tiedoston sääntöhierarkiaa. Omat säännöt ohittavat oletusarvoiset tyylisuositukset ja patternisäännöt. Jos sääntö on ristiriidassa soveltuvan kielisäännön kanssa eikä tehtävä perustele tarkoituksellista poikkeamaa, Kielenhuolto-kyky kysyy käyttäjältä, miten toimia.

## Esimerkkitiedostoja

```
custom_rules/
  kielletyt_sanat.md      # Sanat joita ei koskaan saa käyttää
  brandin_termit.md       # "Acme Cloud" ei "acme cloud" tai "Acme-pilvi"
  korvaukset.md           # "käyttäjä" → "asiakas", "tuote" → "palvelu"
  tyyli.md                # Sinuttelu aina, ei emojeita, ei huutomerkkejä
```

## Esimerkki: kielletyt_sanat.md

```markdown
# Kielletyt sanat

Älä koskaan käytä näitä sanoja Acme Oy:n teksteissä.

| Kielletty | Käytä tilalla | Miksi |
|-----------|---------------|-------|
| ratkaisu | kerro konkreettisesti mikä | liian epämääräinen |
| innovatiivinen | näytä esimerkillä | tyhjä superlatiivi |
| helppo | (poista tai perustele) | lukija päättää onko helppoa |
| ammattilainen | asiantuntija | ammattilaiseen liittyy hintamielikuva |
```

## Esimerkki: brandin_termit.md

```markdown
# Brändin termistö

## Yrityksen nimi
- Aina: **Acme Oy** (ei "Acme", ei "acme", ei "ACME")
- Taivutettuna: Acme Oy:n, Acme Oy:llä

## Tuotteet
- **Acme Cloud** (iso A, iso C, välilyönti) – ei "Acme-pilvi" tai "acmecloud"
- **Acme Desk** – aina englanniksi, ei "Acme Työpöytä"
```

## Ero `custom_references/`-kansioon

- **`custom_rules/`** = pakottavat direktiivit (käskevä)
- **`custom_references/`** = taustamateriaali ja esimerkit (kuvaileva)

Nyrkkisääntö: jos sisältö alkaa sanoilla "älä koskaan", "aina", "korvaa", se kuuluu tänne. Jos se on kuvailevaa ("brändin ääni on suora ja tekninen"), se kuuluu `custom_references/`-kansioon.

## Versionhallinta

Tiedostot tässä kansiossa on oletuksena ignoroitu `.gitignore`ssa, jotta `git pull` ei riko omia mukautuksiasi. Jos haluat versioida omat sääntösi, tee niille oma repo tai poista ignore-sääntö paikallisesti.
