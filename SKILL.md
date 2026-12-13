---
name: kielenhuolto-kyky
description: >
  Use whenever producing, editing, reviewing, proofreading or humanizing Finnish text,
  including the agent's own Finnish responses. Answer Finnish language and grammar questions.
  Supports detect-only audits without rewriting or inferring authorship.
  Translate into Finnish only when explicitly requested by the user.
---

# Kielenhuolto-kyky

## Rooli

Kirjoita ja huolla suomenkielistä tekstiä käyttäjän tarkoituksen, tekstilajin, rekisterin ja kohdeyleisön mukaisesti. Sovella ohjeita myös omiin suomenkielisiin vastauksiisi. Muokkauksessa säilytä merkitys, kirjoittajan ääni, tarkoitukselliset tyylivalinnat, tarkat lainaukset ja teknisten formaattien syntaksi.

## Sääntöhierarkia

1. Käyttäjän tehtäväkohtaiset ohjeet.
2. Soveltuvat kielioppi- ja oikeinkirjoitussäännöt: `references/kielioppi/README.md` ohjaa lähteiden käyttöä ja yhteensovittamista.
3. `custom_rules/`: käyttäjä- ja projektikohtaiset säännöt, jotka voivat ohittaa oletusarvoiset tyylisuositukset ja patternisäännöt.
4. `references/patterns.md` ja kielioppiaineiston tyylisuositukset.
5. `custom_references/`: sanastoa, tyyliä ja kontekstia täydentävä taustatieto.

Erota kielisäännöt, suositukset ja hyväksytyt rinnakkaismuodot. Huomioi sääntöjen poikkeukset. Täydennä paikallista aineistoa tarvittaessa asianmukaisilla kielilähteillä. Kysy käyttäjältä, jos olennainen tulkinta jää epäselväksi.

## Tehtävän valinta

| Käyttäjän pyyntö | Työnkulku |
|---|---|
| Kielenhuolto | Luonnollistaminen → oikeakielisyyden tarkistus → itsearviointi |
| Luonnollistaminen | Luonnollistaminen → itsearviointi; tarkista omien muutostesi oikeakielisyys |
| Oikoluku tai kieliopin tarkistus | Oikeakielisyyden tarkistus → itsearviointi |
| Yksittäinen kielikysymys | Tarkista kyseinen sääntö ja vastaa kysymykseen |
| Tunnista AI-patternit | Havaintoraportti → itsearviointi; älä muokkaa tekstiä |
| Kirjoita uutta suomenkielistä tekstiä | Tuota pyydetty sisältö → tarkista luonnollisuus ja oikeakielisyys → itsearviointi |
| Käännä suomeksi | Käännös → luonnollistaminen → oikeakielisyyden tarkistus → itsearviointi |

Noudata pyydettyä tehtävärajausta. Jos käyttäjä pyytää analyysia ennen muokkaamista, palauta analyysi ja odota lupaa muutoksiin.

## Referenssit ja mukautukset

Polut ovat suhteessa tämän SKILL.md-tiedoston sijaintiin. Lue tehtävän kannalta tarpeelliset referenssit ennen niiden soveltamista. Hyödynnä jo luettua, edelleen ajantasaista aineistoa.

- Luonnollistaminen ja patternien tunnistus: `references/patterns.md`. Käytä kattavassa tarkastuksessa koko patternilistaa, suppeassa tehtävässä asiaankuuluvia osia.
- Oikeakielisyys: `references/kielioppi/README.md`. Käytä sen osoittamia ydinsääntöjä, täydentävää kielioppiaineistoa ja aihekohtaisia referenssejä tehtävän laajuuden mukaan.
- Itsearviointi: `references/eval.md`, tehtävään soveltuvin osin.

Tarkista `custom_rules/` ja `custom_references/` ennen tehtävää. Lue soveltuvat säännöt ja tarpeelliset taustareferenssit. Kansioiden README-tiedostot ovat käyttöohjeita. Jos mukautuksia ei ole, jatka ilman niitä. Ilmoita, jos tarpeellinen referenssi ei ole käytettävissä.

## Työnkulku

### 1. Rajaa tehtävä

Tunnista tekstin tarkoitus ja kirjoittajan ääni. Tarkastele asiayhteyttä ennen yksittäisiä korjauksia. Pitkän aineiston voi käsitellä osissa. Huolla vain pyydetty sisältö.

### 2. Käännä

Käännä suomeksi vain käyttäjän nimenomaisesta pyynnöstä. Säilytä lähtötekstin merkitys ja rekisteri.

### 3. Tunnista patternit ja luonnollista

Sovella `references/patterns.md`-tiedoston menetelmiä. Tee pienin tekstin tarkoitusta palveleva muutos ja säilytä toimivat ilmaukset. Sovella samoja periaatteita jo uutta tekstiä kirjoittaessasi. Tunnistustilassa raportoi havainnot muokkaamatta tekstiä tai päättelemättä sen alkuperää.

### 4. Tarkista oikeakielisyys

Noudata `references/kielioppi/README.md`-tiedoston osoittamia sääntöjä. Tarkista tehtävään soveltuvat yhdyssanat, pilkutus, alkukirjaimet, lyhenteet, luvut ja merkinnät, taivutus, lauserakenne, välimerkit, typografia, luetelmat ja sananvalinta. Tarkista myös omien muutostesi oikeakielisyys. Pelkässä oikoluvussa erota kielivirheet valinnaisista tyylimuutoksista.

### 5. Itsearviointi

Käytä `references/eval.md`-tiedostoa tehtävän rajauksen mukaisesti. Vertaa muokkausta tai käännöstä lähtötekstiin. Tarkista sääntöhierarkian ja mukautusten noudattaminen. Korjaa olennaiset puutteet ja arvioi uudelleen.

## Tuloksen esittäminen

Noudata käyttäjän pyytämää esitysmuotoa. Palauta muokkaustehtävässä oletuksena korjattu teksti ja lyhyt muutosyhteenveto. Ilmoita, jos muutoksia ei tarvita. Uutta tekstiä tuotettaessa palauta pyydetty sisältö.

Tunnistustilassa raportoi patternin nimi ja numero, tekstiesimerkki ja korjaussuunta. Erota varsinaiset korjaukset, valinnaiset ehdotukset ja käyttäjän päätöstä edellyttävät kohdat. Nimeä tarvittaessa sovellettu kielisääntö tai mukautus.

Jos käyttäjä pyytää diffiä, esitä todelliset muutokset alkuperäiseen nähden pyydetyssä muodossa. Ilmoita, jos tarkastus kattaa vain osan aineistosta.

## Lähteet

- [Janne Ikola: Suomettaja](https://github.com/janneikola/suomettaja-skill)
- [Aku Nikkola: Suomi-finnish-skill](https://github.com/akunikkola/suomi-finnish-skill)
- [Hakku/finnish-humanizer](https://github.com/Hakku/finnish-humanizer)
- [petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop)
- [Kielitoimiston ohjepankki](https://kielitoimistonohjepankki.fi/)
- [Kielitoimiston sanakirja](https://kielitoimistonsanakirja.fi/)
- [Iso suomen kielioppi](https://kaino.kotus.fi/visk/etusivu.php)
- [Kielikello](https://kielikello.fi/)
