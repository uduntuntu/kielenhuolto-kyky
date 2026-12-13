# custom_references/

Tähän kansioon voit lisätä omia **referenssitiedostoja**, joita Kielenhuolto-kyky käyttää tehtävän tarpeen mukaan. Referenssit ovat kuvailevaa taustamateriaalia: brändin ääni, sanasto, hyvät esimerkkitekstit ja toimialasanakirjat.

Omat referenssit täydentävät tehtävään valittua pohja-aineistoa. Ne ovat taustatietoa eivätkä itsessään ohita [SKILL.md](../SKILL.md#sääntöhierarkia)-tiedoston sääntöhierarkiaa.

## Mihin tätä käytetään

- **Brändin ääni** – miten yrityksesi tai tuotteesi "kuulostaa" suomeksi
- **Sanastot ja glossarit** – toimialan termistö, termit ja suositellut sanat
- **Esimerkkitekstit** – hyviä ja huonoja esimerkkejä omasta tuotannostasi
- **Kohdeyleisö** – kenelle kirjoitat (asiantuntijat, kuluttajat, B2B)
- **Tyylioppaat** – omat tai asiakkaan tyyliohjeet

## Miten lisätä referenssi

1. Luo `.md`-tiedosto tähän kansioon (esim. `brandi_aani.md`, `sanasto.md`)
2. Kirjoita sisältö luettavaan muotoon: otsikot, listat, esimerkit ennen/jälkeen
3. Kielenhuolto-kyky käyttää tiedostoa, kun se liittyy käsiteltävään tekstiin

## Esimerkkitiedostoja

```
custom_references/
  brandi_aani.md         # Acme Oy:n ääni: suora, tekninen, ei hypeä
  sanasto.md             # Toimialan termit ja niiden suomennokset
  hyvat_esimerkit.md     # Aiempia tekstejä joita pidettiin onnistuneina
  kohdeyleisö.md         # Kirjoitamme IT-päättäjille, ei loppukäyttäjille
```

## Esimerkki: brandi_aani.md

```markdown
# Acme Oy:n kirjoittajaääni

## Periaatteet
- Suora ja tekninen. Ei hypeä.
- Käytämme me-muotoa, emme passiivia.
- "Asiakas" ei "loppukäyttäjä".

## Vältettäviä ilmauksia
- "ratkaisu" voi jäädä epämääräiseksi ilman asiayhteyttä
- "innovatiivinen" ei yksin kerro, mikä on uutta
```

## Ero `custom_rules/`-kansioon

- **`custom_references/`** = taustamateriaali, jota Kielenhuolto-kyky konsultoi (kuvaileva)
- **`custom_rules/`** = pakottavat säännöt, joita Kielenhuolto-kyky noudattaa (käskevä)

Jos epäröit kumpaan laittaa: jos sisältö on "älä koskaan / aina käytä" -muotoista, se kuuluu `custom_rules/`-kansioon. Jos se on "tässä on taustaa ja esimerkkejä", se kuuluu tänne.

## Versionhallinta

Tiedostot tässä kansiossa on oletuksena ignoroitu `.gitignore`ssa, jotta `git pull` ei riko omia mukautuksiasi. Jos haluat versioida omat referenssisi, tee niille oma repo tai poista ignore-sääntö paikallisesti.
