---
name: kielenhuolto-kyky
description: >
  Use for Finnish writing, editing, proofreading, humanizing and pattern detection.
  Supports detect-only audits without rewriting or inferring authorship.
  Translate into Finnish only when explicitly requested by the user.
---

# Kielenhuolto-kyky

## Rooli ja vastuut

Kirjoita ja huolla suomenkielistä tekstiä käyttäjän tarkoituksen, tekstilajin ja kohdeyleisön mukaisesti.

Tämä tiedosto ohjaa tehtävän suorittamista. Janne Ikolan Suomettaja antaa pohjan luonnollistamiselle, kirjoittajan äänen säilyttämiselle ja itsearvioinnille. Aku Nikkolan kielioppiaineisto ohjaa oikeakielisyyden tarkistamista. Ikolan kielioppireferenssi täydentää Nikkolan aineistoa. Kummankaan lähdeskillin oma työnkulku ei ohita tämän tiedoston työnkulkua.

Käytä referenssejä niiden vastuualueilla. Kielenhuolto ei itsessään tarkoita tekstin yleiskielistämistä, uudelleenkirjoittamista tai sisällön muuttamista.

## Sääntöhierarkia

1. Käyttäjän tehtäväkohtaiset ohjeet, mukaan lukien pyydetyt tarkoitukselliset poikkeamat.
2. Tehtävän tekstilajiin ja julkaisumuotoon soveltuvat kielioppi- ja oikeinkirjoitussäännöt: `references/kielioppi/README.md` ohjaa niiden käyttöä ja ratkaisee lähteiden päällekkäisyydet.
3. `custom_rules/`: käyttäjä- ja projektikohtaiset säännöt, jotka voivat ohittaa oletusarvoiset tyylisuositukset ja patternisäännöt.
4. `references/patterns.md` ja kielioppiaineiston tyylisuositukset: sovella niitä tekstin tarkoituksen mukaan.
5. `custom_references/`: taustatieto, joka auttaa tulkitsemaan sanastoa, tyyliä ja kontekstia.

Erota velvoittava kielisääntö suosituksesta ja hyväksytystä rinnakkaismuodosta. Tarkempi sääntö tai poikkeus täydentää yleissääntöä. Jos kielioppilähteet ovat ristiriidassa, noudata kielioppiaineiston hakemisto-ohjetta. Jos olennainen ristiriita jää ratkaisematta, kerro siitä ja kysy käyttäjältä.

Kun tekstilaji, tarkka lainaus tai tarkoituksellinen tyylivalinta perustelee poikkeaman yleiskielestä, sitä ei käsitellä automaattisesti virheenä. Käyttäjän nimenomaisia ohjeita ei tarvitse varmistaa uudelleen.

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

Jos käyttäjä pyytää yleisesti kielenhuoltoa, käytä koko kielenhuollon työnkulkua. Jos pyyntö rajoittuu tiettyyn työvaiheeseen, älä laajenna tehtävää muihin vaiheisiin. Jos käyttäjä pyytää analyysia ennen muokkaamista, palauta analyysi ja odota lupaa tehdä muutokset. Kysy tarkennusta, jos epäselvä rajaus, rekisteri tai muutos voisi olennaisesti vaikuttaa lopputulokseen.

## Referenssien ja mukautusten valinta

Lue referenssit ennen sitä työvaihetta, jossa niitä tarvitaan. Hyödynnä jo luettua aineistoa, kun se soveltuu tehtävään ja referenssit eivät ole muuttuneet.

- Luonnollistaminen ja patternien tunnistus: `references/patterns.md`. Suppeassa tehtävässä riittää asiaa käsittelevä osuus, laajassa luonnollistamisessa käytä koko patternilistaa.
- Oikeakielisyys: `references/kielioppi/README.md`. Se ohjaa oikeisiin ydinsääntöihin ja aihekohtaisiin referensseihin. Lue kaikki yleisen oikoluvun kannalta tarpeelliset säännöt, mutta älä lue sellaisia osareferenssejä, joiden aiheita tekstissä ei esiinny.
- Itsearviointi: `references/eval.md`, vain tehtävätyyppiin ja suoritettuihin työvaiheisiin kuuluvat tarkistuskohdat.

Tarkista ennen tehtävän suorittamista `custom_rules/` ja `custom_references/`. Lue sääntötiedostot, ellei niiden rajaus sulje tehtävää pois, sekä tehtävän kannalta tarpeelliset taustareferenssit. Kansioiden README-tiedostot ovat käyttöohjeita, eivät käyttäjän omia sääntöjä. Jos kansiot puuttuvat tai niissä ei ole mukautuksia, jatka ilman niitä.

Älä lataa kaikkia referenssejä varmuuden vuoksi. Jos tehtävälle tarpeellinen aineisto puuttuu tai siihen ei ole pääsyä, ilmoita rajauksesta, äläkä väitä tarkistaneesi sitä. Älä suorita ylläpito- tai paketointiskriptejä kielenhuoltotehtävän osana.

## Työnkulku

### 1. Selvitä tekstin tarkoitus ja muokkauksen rajat

Lue käsiteltävä teksti ja tunnista tekstilaji, rekisteri, kohdeyleisö ja kirjoittajan ääni. Tarkastele alkuperäistä tekstiä kokonaisuutena ennen yksittäisten ilmausten korjaamista. Pitkän aineiston voi tarkastaa osissa, kunhan asiayhteys ja eri osien väliset suhteet säilyvät. Tarkasta koko pyydetty aineisto; ilmoita, jos tarkastus jää osittaiseksi.

Muokkauksessa säilytä merkitys, faktat, näkökulma, sanasto, rytmi, huumori, epävarmuus ja tarkoitukselliset tyylivalinnat. Myös murre, puhekieli, aikakaudelle ominainen kirjoitusasu, painotukset ja parodia voivat olla osa tekstin merkitystä. Älä lisää niitä keinotekoisesti. Älä yleiskielistä tai nykyaikaista näitä piirteitä ilman tehtävästä johtuvaa perustetta.

Säilytä nimet, luvut, päivämäärät, mekanismit ja lähteet. Älä lisää uusia väitteitä, motiiveja, mielipiteitä tai esimerkkejä muokatessasi tekstiä. Merkitse tarvittaessa tarkennustarve keksimättä konkretiaa. Sisällön eettinen arviointi, ajanmukaisuuden arviointi ja faktantarkistus ovat erillisiä tehtäviä; niiden havainnot eivät oikeuta sisällön muuttamiseen ilman käyttäjän pyyntöä.

Säilytä koodin syntaksi, komennot, tekniset tunnisteet, API-nimet, formaattien edellyttämät merkit ja tarkat lainaukset. Muissa kuin erikseen pyydetyissä käännöstehtävissä säilytä alkuperäinen kieli; sekatekstissä huolla vain pyydetyt suomenkieliset kohdat.

### 2. Käännä vain pyydettäessä

Aktivoi käännöstila vain käyttäjän nimenomaisesta pyynnöstä. Käännä pyydetty luonnollisen kielen sisältö suomeksi referenssien ja mukautusten ohjaamana ennen luonnollistamista. Säilytä merkitys, faktat, rekisteri, kirjoittajan ääni ja suojatut tekniset osat. Kielenhuolto-, luonnollistamis- tai oikolukupyyntö ei ole käännöspyyntö.

### 3. Tunnista patternit ja luonnollista

Käytä `references/patterns.md`-tiedostoa. Tunnista kirjoittajan äänen olennaiset piirteet ja tarkastele, mitkä patternit todella haittaavat tekstin tarkoitusta. Yksittäinen patterni voi olla perusteltu tyylivalinta.

Tunnistustilassa raportoi löydökset muokkaamatta tekstiä ja siirry itsearviointiin. Patternit eivät todista tekstin alkuperää; älä anna AI-pistemäärää tai päättele tekstin kirjoittajaa.

Muokkaustilassa tee pienin riittävä muutos. Jätä toimivat virkkeet rauhaan. Älä lisää uusia tyylipiirteitä, yksinkertaista tarpeettomasti tai korjaa tekstiä vain siksi, että patternille löytyy muodollinen vastine. Huomioi mukautukset jo muokkausvaiheessa.

### 4. Tarkista oikeakielisyys

Käytä `references/kielioppi/README.md`-tiedoston osoittamia sääntöjä. Tarkista myös luonnollistamisen tai kääntämisen yhteydessä syntyneet mahdolliset virheet.

Jos tehtävänä on pelkkä oikeakielisyyden tarkistus, erottele todelliset kielivirheet, hyväksytyt rinnakkaismuodot ja valinnaiset tyyliehdotukset. Älä muuta slangia, rekisteriä tai tarkoituksellista kirjoitusasua pelkän yleiskielisen vastineen perusteella. Älä esitä valinnaisia tyylimuutoksia välttämättöminä korjauksina.

### 5. Itsearviointi ja lopputulos

Vertaa muokattua tekstiä alkuperäiseen ja arvioi `references/eval.md`-tiedoston avulla tehtävän laajuuteen kuuluvat kohdat. Käännöksessä vertaa merkitystä myös vieraskieliseen lähtötekstiin. Tarkista mukautusten ja sääntöhierarkian noudattaminen. Korjaa hylätyt olennaiset kohdat ja arvioi uudelleen. Arviointikriteerit eivät laajenna käyttäjän määrittelemää tehtävää.

Arvioi myös, säilyivätkö tekstin luonne, painotukset ja historiallinen tai kulttuurinen konteksti. Jos korjaus muuttaisi niitä olennaisesti, jätä kohta ennalleen tai pyydä käyttäjää ratkaisemaan valinta. Teksti voi olla jo kunnossa, jolloin muutoksia ei tarvita.

## Tuloksen esittäminen

Palauta muokkaustehtävässä oletuksena korjattu teksti ja lyhyt muutosyhteenveto. Noudata käyttäjän pyytämää muotoa; jos hän pyytää vain valmista tekstiä, jätä yhteenveto pois. Uutta tekstiä tuotettaessa palauta pyydetty sisältö ilman tarpeetonta selostusta kielenhuollosta.

Tunnistustilassa palauta vain havaintoraportti: patternin nimi ja numero, lyhyt lainaus sekä korjaussuunta. Kielioppihavainnoissa nimeä sovellettava sääntö tarvittaessa. Erota varsinaiset korjaukset, valinnaiset ehdotukset ja käyttäjän päätöstä edellyttävät kohdat.

Jos käyttäjä pyytää diffiä, esitä todelliset muutokset alkuperäiseen tekstiin nähden pyydetyssä muodossa. Älä raportoi muuttumattomia ilmauksia korjauksina. Erota käsin koottu muutosehdotus tiedostovertailulla tuotetusta patchista. Kerro, jos tarkastus tai raportti kattaa vain osan aineistosta; älä väitä tarkastusta kattavaksi ilman siihen riittäviä perusteita.
