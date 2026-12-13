# Kielenhuolto-kyky: Täysi patternilista

Kaikki 32 AI-patternia esimerkkeineen. Kanoninen lähde — SKILL.md viittaa tähän tiedostoon.

Lähteet: [Hakku/finnish-humanizer](https://github.com/Hakku/finnish-humanizer) (MIT) ja [petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop) (MIT). Patternit on sovitettu suomen kieleen. Yksittäinen patterni ei todista, että tekstin on kirjoittanut tekoäly.

## Sisällysluettelo

- [Suomenkieliset AI-patternit (1–12)](#suomenkieliset-ai-patternit)
  - [1. Passiivin ylikäyttö](#1-passiivin-ylikäyttö)
  - [2. Nominaalirakenteet](#2-nominaalirakenteet)
  - [3. Pronominien ylikäyttö](#3-pronominien-ylikäyttö)
  - [4. Puuttuvat partikkelit](#4-puuttuvat-partikkelit)
  - [5. Käännösrakenteet](#5-käännösrakenteet)
  - [6. Genetiiviketjut](#6-genetiiviketjut)
  - [7. Adjektiivikasaumat](#7-adjektiivikasaumat)
  - [8. Ylipitkät virkkeet](#8-ylipitkät-virkkeet)
  - [9. Joka/jotka-kasautuminen](#9-jokajotka-kasautuminen)
  - [10. Virkakielisyys väärässä kontekstissa](#10-virkakielisyys-väärässä-kontekstissa)
  - [11. Astevaihtelun välttely](#11-astevaihtelun-välttely)
  - [12. Liiallinen kohteliaisuus](#12-liiallinen-kohteliaisuus)
- [Universaalit AI-patternit suomeksi (13–32)](#universaalit-ai-patternit-suomeksi)
  - [13. Merkittävyyden liioittelu](#13-merkittävyyden-liioittelu)
  - [14. Mainosmainen kieli](#14-mainosmainen-kieli)
  - [15. Mielistelevä sävy](#15-mielistelevä-sävy)
  - [16. Liiallinen varautuminen](#16-liiallinen-varautuminen)
  - [17. Täytesanat ja -lauseet](#17-täytesanat-ja--lauseet)
  - [18. Geneerinen, toistava tai teennäisen syvällinen lopetus](#18-geneerinen-toistava-tai-teennäisen-syvällinen-lopetus)
  - [19. Epämääräiset viittaukset](#19-epämääräiset-viittaukset)
  - [20. "Haasteista huolimatta" -kaava](#20-haasteista-huolimatta--kaava)
  - [21. Kolmen sääntö ja synonyymikierto](#21-kolmen-sääntö-ja-synonyymikierto)
  - [22. Partisiippirakenteet](#22-partisiippirakenteet)
  - [23. Kopulan välttely](#23-kopulan-välttely)
  - [24. Negatiivinen rinnastus](#24-negatiivinen-rinnastus)
  - [25. Keinotekoiset skaalaviittaukset](#25-keinotekoiset-skaalaviittaukset)
  - [26. Tietokatkos-vastuuvapauslausekkeet](#26-tietokatkos-vastuuvapauslausekkeet)
  - [27. Kontrastiivinen kieltorakenne](#27-kontrastiivinen-kieltorakenne)
  - [28. Näennäinen oivallus](#28-näennäinen-oivallus)
  - [29. Dramaattinen kaksoispiste](#29-dramaattinen-kaksoispiste)
  - [30. Pintapuolinen tulkintalisä](#30-pintapuolinen-tulkintalisä)
  - [31. Teatraalinen rytmi](#31-teatraalinen-rytmi)
  - [32. Tasainen rytmi (LLM-prosa)](#32-tasainen-rytmi-llm-prosa)
- [Tyylimerkinnät](#tyylimerkinnät)
- [Täysimittainen esimerkki](#täysimittainen-esimerkki)

---

## Suomenkieliset AI-patternit

### 1. Passiivin ylikäyttö

AI käyttää passiivia kaikkialla. Suomessa passiivi on luonnollinen, mutta AI ylikäyttää sitä välttääkseen tekijän nimeämistä.

Ennen: Sovellus on suunniteltu tarjoamaan käyttäjille mahdollisuus hallita omia tietojaan tehokkaasti.
Jälkeen: Sovelluksella hallitset omat tietosi.

Ennen: Tutkimuksessa havaittiin, että menetelmä tuottaa parempia tuloksia.
Jälkeen: Tutkimus osoitti menetelmän toimivan paremmin.

### 2. Nominaalirakenteet

Verbi muutetaan substantiiviksi ja lisätään tukiverbi. "Suorittaa tarkistuksen" kun voisi sanoa "tarkistaa".

Ennen: Järjestelmä suorittaa tietojen validoinnin ennen tallennuksen toteuttamista.
Jälkeen: Järjestelmä validoi tiedot ennen tallennusta.

Ennen: Tiimi tekee arvioinnin projektin etenemisestä.
Jälkeen: Tiimi arvioi projektin etenemisen.

### 3. Pronominien ylikäyttö

Suomessa pronomini jätetään pois kun konteksti on selvä. AI lisää "me", "se", "tämä" joka paikkaan englannin mallin mukaan.

Ennen: Me uskomme, että meidän ratkaisumme tarjoaa merkittävää arvoa.
Jälkeen: Ratkaisumme tuottaa arvoa.

Ennen: Se on työkalu, joka auttaa sinua parantamaan tuottavuuttasi.
Jälkeen: Työkalu parantaa tuottavuuttasi.

### 4. Puuttuvat partikkelit

AI voi silottaa keskustelevasta tekstistä partikkelit (-han/-hän, -pa/-pä, kyllä), vaikka ne ilmaisevat asennetta ja suhdetta lukijaan. Partikkeleita ei kuitenkaan lisätä mekaanisesti viralliseen tai neutraaliin tekstiin.

Ennen (keskusteleva teksti): Tämä on totta. Tilanne on kuitenkin monimutkainen.
Jälkeen: Onhan se totta. Tilanne on silti monimutkainen.

Ennen (keskusteleva teksti): Kokeile tätä. Se toimii hyvin.
Jälkeen: Kokeilepa tätä. Kyllä se toimii.

### 5. Käännösrakenteet

AI tuottaa suomea, joka noudattaa englannin sanajärjestystä ja rakenteita. Tuloksena on teknisesti oikeaa mutta luonnotonta kieltä.

Ennen: Tämän lisäksi, on tärkeää huomioida se tosiasia, että markkinat ovat muuttuneet.
Jälkeen: Markkinatkin ovat muuttuneet.

Ennen: Se on juuri tämä seikka, joka tekee asiasta mielenkiintoisen.
Jälkeen: Juuri tämä tekee asiasta kiinnostavan.

### 6. Genetiiviketjut

Peräkkäiset genetiivimuodot kasautuvat, kun AI yrittää ilmaista monimutkaisia suhteita yhdessä rakenteessa.

Ennen: Tuotteen laadun parantamisen mahdollisuuksien arvioinnin tulokset osoittavat kehityspotentiaalia.
Jälkeen: Arvioimme miten tuotteen laatua voisi parantaa. Kehityspotentiaalia löytyi.

Ennen: Yrityksen strategisen suunnittelun prosessin uudistamisen tavoitteena on tehokkuuden lisääminen.
Jälkeen: Yritys uudistaa strategista suunnitteluaan tehostuakseen.

### 7. Adjektiivikasaumat

AI kasaa useita adjektiiveja peräkkäin. Suomessa yksi osuva adjektiivi on parempi kuin neljä geneeristä.

Ennen: Moderni, innovatiivinen, käyttäjäystävällinen ja monipuolinen alusta tarjoaa kattavia ratkaisuja.
Jälkeen: Monipuolinen alusta, jota on helppo käyttää.

Ennen: Tehokas, luotettava, skaalautuva ja turvallinen infrastruktuuri.
Jälkeen: Luotettava ja skaalautuva infrastruktuuri.

### 8. Ylipitkät virkkeet

AI kirjoittaa yhden pitkän virkkeen johon pakataan useita ajatuksia pilkuilla ja konjunktioilla erotettuna.

Ennen: Uusi järjestelmä, joka otettiin käyttöön viime kuussa, on parantanut asiakastyytyväisyyttä merkittävästi, sillä se tarjoaa nopeamman vasteajan ja intuitiivisemman käyttöliittymän, minkä ansiosta käyttäjät löytävät tarvitsemansa tiedot helpommin ja voivat suorittaa tehtävänsä tehokkaammin.
Jälkeen: Uusi järjestelmä otettiin käyttöön viime kuussa. Asiakastyytyväisyys on parantunut selvästi. Vasteaika on nopeampi ja käyttöliittymä selkeämpi, joten tiedot löytyvät helpommin.

### 9. Joka/jotka-kasautuminen

AI ketjuttaa sivulauseita "joka"- ja "jotka"-pronomineilla. Suomessa partisiippirakenne tai erillinen virke on luontevampi.

Ennen: Tiimi, joka vastaa projektista, joka on saanut rahoituksen, jota haettiin viime vuonna, esitteli tulokset.
Jälkeen: Viime vuonna rahoituksen saanut projektitiimi esitteli tulokset.

Ennen: Raportti, joka sisältää tiedot, jotka kerättiin kyselystä, joka lähetettiin asiakkaille.
Jälkeen: Raportti perustuu asiakkaille lähetetyn kyselyn tuloksiin.

### 10. Virkakielisyys väärässä kontekstissa

AI käyttää virallista kieltä tilanteissa, joissa se ei sovi. "Kyseinen" ja "edellä mainittu" kuuluvat lakitekstiin, eivät blogikirjoitukseen.

Ennen: Kyseinen tuote soveltuu erinomaisesti edellä mainittujen käyttötapausten toteuttamiseen.
Jälkeen: Tuote toimii hyvin näihin tarkoituksiin.

Ennen: Mikäli käyttäjä haluaa hyödyntää kyseistä toiminnallisuutta, tulee hänen ensisijaisesti suorittaa kirjautuminen.
Jälkeen: Kirjaudu ensin sisään, niin pääset käyttämään toimintoa.

### 11. Astevaihtelun välttely

AI saattaa välttää sanoja, joissa astevaihtelu tuottaa vieraannäköisiä muotoja. Kyse ei ole systemaattisesta virheestä vaan taipumuksesta valita "turvallisempia" sanoja.

Tunnistus: Teksti käyttää toistuvasti samoja helppoja sanoja ja välttelee esim. muotoja kuten "luvun" (luku), "halvempi" (halpa), "leveämpi" (leveä).

Toimenpide: Ei automaattista korjausta. Tarkista käyttääkö teksti epätavallisen suppeaa sanastoa ja laajenna tarvittaessa.

### 12. Liiallinen kohteliaisuus

AI siirtää englannin kohteliaisuusnormit suomeen. Suomessa liiallinen kohteliaisuus kuulostaa epäaidolta tai jopa ironiselta.

Ennen: Olisin erittäin kiitollinen, mikäli voisitte ystävällisesti harkita mahdollisuutta osallistua tapahtumaemme.
Jälkeen: Tervetuloa tapahtumaamme.

Ennen: Haluaisin nöyrästi ehdottaa, että ehkäpä voisimme mahdollisesti tarkastella tätä asiaa uudelleen.
Jälkeen: Tarkastellaan tätä uudelleen.

---

## Universaalit AI-patternit suomeksi

Nämä esiintyvät kaikissa kielissä mutta tunnistetaan ja korjataan suomenkielisin esimerkein.

### 13. Merkittävyyden liioittelu

AI paisuttaa kaiken merkittäväksi, keskeiseksi tai ratkaisevaksi. Samaan perheeseen kuuluvat olennainen, elintärkeä ja kriittinen.

Ennen: Tekoäly tulee olemaan merkittävässä ja keskeisessä roolissa tulevaisuuden ratkaisevien haasteiden ratkaisemisessa.
Jälkeen: Tekoälystä tulee tärkeä työkalu moniin ongelmiin.

### 14. Mainosmainen kieli

Teksti kuulostaa mainokselta vaikka konteksti on neutraali. Tunnistuu sanoista kuten ainutlaatuinen, uraauurtava, vertaansa vailla ja vallankumouksellinen.

Ennen: Uraauurtava ja ainutlaatuinen alustamme tarjoaa vertaansa vailla olevan käyttökokemuksen.
Jälkeen: Alusta toimii hyvin ja erottuu kilpailijoista.

### 15. Mielistelevä sävy

AI kehuu kysyjää tai aihevalintaa. Suomessa tämä on erityisen kiusallista. Alkaa usein sanoilla "Hyvä kysymys!", "Ehdottomasti!" tai "Erinomainen huomio!".

Ennen: Hyvä kysymys! Tämä on ehdottomasti yksi tärkeimmistä aiheista tällä hetkellä.
Jälkeen: Aihe on ajankohtainen.

### 16. Liiallinen varautuminen

AI pehmentää jokaisen väitteen varmuuden vuoksi. Tunnistuu ilmauksista kuten saattaisi mahdollisesti, voitaneen todeta ja lienee perusteltua.

Ennen: Saattaisi olla mahdollista, että tämä lähestymistapa voisi potentiaalisesti tuottaa jonkinlaisia parannuksia tietyissä olosuhteissa.
Jälkeen: Lähestymistapa todennäköisesti parantaa tuloksia.

### 17. Täytesanat ja -lauseet

AI aloittaa tai täyttää kappaleita fraaseilla, jotka eivät lisää sisältöä, kuten "On syytä huomata", "Tässä yhteydessä on tärkeää" ja "Kuten aiemmin mainittiin".

Ennen: On syytä huomata, että tässä yhteydessä on tärkeää ymmärtää alustan arkkitehtuuri ennen käyttöönottoa.
Jälkeen: Ymmärrä alustan arkkitehtuuri ennen käyttöönottoa.

### 18. Geneerinen, toistava tai teennäisen syvällinen lopetus

AI päättää tekstin usein jollakin kolmesta tavasta:

- tyhjä optimismi: "tulevaisuus näyttää valoisalta"
- yhteenveto, joka toistaa juuri luetun: "Yhteenvetona voidaan todeta..."
- aforismi, metafora tai "mikrofonin pudotus", joka yrittää tehdä lopusta syvällisen

Lopeta viimeiseen konkreettiseen havaintoon, tekstissä jo olevaan johtopäätökseen tai seuraavaan toimeen. Älä keksi uutta metaforaa, mielipidettä tai toimintakehotusta vain saadaksesi tekstiin loppunostatuksen.

Ennen: Tulevaisuus näyttää valoisalta ja ala jatkaa kehittymistään, avaten uusia mahdollisuuksia kaikille toimijoille.
Jälkeen: [Poista, jos tekstissä ei ole konkreettista loppupäätelmää.]

Ennen: Lopulta kyse ei ole teknologiasta, vaan rohkeudesta astua tulevaisuuteen.
Jälkeen: [Poista teennäinen loppunostatus ja päätä edelliseen konkreettiseen kohtaan.]

### 19. Epämääräiset viittaukset

AI viittaa auktoriteetteihin nimeämättä niitä, kuten "asiantuntijoiden mukaan", "tutkimukset osoittavat" tai "alan johtavat toimijat".

Ennen: Tutkimukset osoittavat, että tämä on alan paras käytäntö.
Jälkeen: [Nimeä lähde, jos se on lähdeaineistossa. Muuten merkitse lähdetarve tai poista väite.]

Älä koskaan keksi raporttia, tutkimusta, vuotta, organisaatiota tai sitaattia epämääräisen viittauksen tilalle.

### 20. "Haasteista huolimatta" -kaava

AI tunnustaa haasteen mutta mitätöi sen välittömästi. Rakenne: "vaikka X, niin silti Y". Alkaa usein sanoilla "haasteista huolimatta".

Ennen: Haasteista huolimatta yritys on onnistunut kasvattamaan markkinaosuuttaan ja jatkaa vahvaa kehitystään.
Jälkeen: Yritys on kasvattanut markkinaosuuttaan. Haasteitakin on: [nimeä ne].

### 21. Kolmen sääntö ja synonyymikierto

AI listaa asioita kolmen ryhmissä ja kierrättää synonyymejä välttääkseen toistoa. Suomessa toisto on luonnollista.

Ennen: Ratkaisu on tehokas, vaikuttava ja tuloksellinen. Se parantaa, kehittää ja optimoi prosesseja.
Jälkeen: Ratkaisu on tehokas. Se parantaa prosesseja.

Ennen: Alusta yhdistää, integroi ja kokoaa yhteen eri tietolähteet.
Jälkeen: Alusta yhdistää eri tietolähteet.

Tarkista samalla robottimainen symmetria: toistuuko jokaisessa kappaleessa sama virkejärjestys tai sama kolmen kohdan rakenne? Vaihda rakennetta vain, jos se selkeyttää tekstiä. Älä lisää vaihtelua koristelun vuoksi.

### 22. Partisiippirakenteet

AI ylikäyttää -malla/-mällä ja -en -muotoja korvikkeena konkreettisemmille ilmaisuille.

Ennen: Hyödyntämällä uusia teknologioita ja tarkastelemalla olemassa olevia prosesseja voidaan saavuttaa merkittäviä parannuksia.
Jälkeen: Uusilla teknologioilla ja prosessien tarkastelulla voidaan parantaa tuloksia.

Ennen: Ottamalla huomioon käyttäjien tarpeet ja analysoimalla käyttödataa voidaan kehittää parempia ratkaisuja.
Jälkeen: Käyttäjien tarpeet ja käyttödata ohjaavat kehitystä.

### 23. Kopulan välttely

AI välttelee yksinkertaista "on/olla" ja korvaa sen monimutkaisemmilla verbeillä: "toimii", "tarjoaa", "edustaa", "muodostaa".

Ennen: Alusta toimii keskeisenä työkaluna datan hallinnassa ja tarjoaa monipuolisia mahdollisuuksia.
Jälkeen: Alusta on hyvä työkalu datan hallintaan.

Ennen: Tämä ratkaisu edustaa modernia lähestymistapaa ja muodostaa perustan tulevalle kehitykselle.
Jälkeen: Tämä on moderni ratkaisu, jolle voi rakentaa jatkossa.

### 24. Negatiivinen rinnastus

"Ei pelkästään...vaan myös" / "ei ainoastaan...vaan" -kaavan ylikäyttö korostuskeinona.

Ennen: Alusta ei pelkästään tehosta työskentelyä, vaan myös parantaa tiimien välistä yhteistyötä.
Jälkeen: Alusta tehostaa työskentelyä ja parantaa yhteistyötä.

Ennen: Ratkaisu ei ainoastaan säästä aikaa, vaan tarjoaa myös uusia näkökulmia päätöksentekoon.
Jälkeen: Ratkaisu säästää aikaa ja tuo uusia näkökulmia.

### 25. Keinotekoiset skaalaviittaukset

"X:stä Y:hyn" -rakenne luo valheellista kattavuutta. AI käyttää sitä vaikuttaakseen kokonaisvaltaiselta.

Ennen: Alusta kattaa kaiken strategisesta suunnittelusta operatiiviseen toteutukseen.
Jälkeen: Alusta tukee sekä suunnittelua että toteutusta.

Ennen: Palvelu auttaa aina pienimmistä yksityiskohdista suurimpiin kokonaisuuksiin.
Jälkeen: Palvelu auttaa eri kokoisissa tehtävissä.

### 26. Tietokatkos-vastuuvapauslausekkeet

AI lisää tarpeettomia vastuuvapauslausekkeita omasta tietotasostaan, kuten "viimeisimpien tietojeni mukaan" tai "saatavilla olevien tietojen perusteella".

Ennen: Viimeisimpien tietojeni mukaan markkinatilanne on muuttunut merkittävästi viime vuosina.
Jälkeen: Markkinatilanne on muuttunut viime vuosina.

Ennen: Saatavilla olevien tietojen perusteella voidaan todeta, että kehitys on ollut positiivista.
Jälkeen: Kehitys on ollut positiivista.

### 27. Kontrastiivinen kieltorakenne

AI käyttää korostuskeinona "ei X, vaan Y" -rakennetta tai sen variaatioita: kahdella erillisellä lauseella ("Tämä ei ole X. Se on Y.") tai jatkuvalla ("Kyse ei ole X:stä, kyse on Y:stä."). Englanniksi sama pattern on "It's not X. It's Y." Tämä on yksi tunnistetuimmista AI-tunnusmerkeistä erityisesti markkinoinnissa, opetussisällöissä ja LinkedIn-postauksissa.

Erotuksena patternista #24 (negatiivinen rinnastus, "ei pelkästään...vaan myös") tämä on määrittelevä tai korjaava: ensin kielletään yksi luonnehdinta, sitten tarjotaan toinen sen tilalle.

**Tunnistus:**
- "Ei X, vaan Y."
- "Tämä ei ole X. Se on Y."
- "Kyse ei ole X:stä, kyse on Y:stä."
- "X ei ole oikea sana. Y on."
- "Ei pelkkä X. Vaan Y." (lyhennetty muoto)

**Tärkeää: korjaus ei saa olla sama pattern toiseen suuntaan.** Kierrätettyjä rakenteita kuten "Y, ei X" tai "Y ratkaisee, ei X" ovat sama pattern eri sanajärjestyksessä.

**Korjausstrategia:** Pudota kieltolause kokonaan ja totea positiivinen suoraan. Jos kontrasti on aidosti tarpeellinen, kirjoita kahdella eri lauserakenteella eri kulmasta.

Ennen: Tämä ei ole vitsi. Se on toistuva kuvio.
Jälkeen: Se on toistuva kuvio.

Ennen: Ei isompi malli, vaan enemmän ajatteluaikaa.
Jälkeen: Ratkaisu löytyy ajatteluajasta.

Ennen: Kyse ei ole nopeudesta, vaan tarkkuudesta.
Jälkeen: Tarkkuus ratkaisee.

Ennen: Ei dokumenttien kirjoittamista, vaan ajattelun haastamista.
Jälkeen: Olennaisinta on ajattelun haastaminen.

Ennen: Tämä ei ole pelkkä työkalu. Se on koko liiketoiminnan perusta.
Jälkeen: Työkalusta on tullut koko liiketoiminnan perusta.

### 28. Näennäinen oivallus

AI rakentaa väitteen eteen asetelman, jossa kirjoittaja esiintyy ainoana asian ymmärtävänä asiantuntijana. Tunnusmerkkejä ovat esimerkiksi:

- "Tässä on asia, jonka useimmat missaavat."
- "Mitä kukaan ei kerro..."
- "Tämä on kohta, jonka kaikki ohittavat."
- "Yksi asia muuttaa kaiken."

Poista kehystys ja anna väitteen seistä omilla jaloillaan. Säilytä johdanto vain, jos se kertoo todellisen havainnon, kokemuksen tai rajauksen.

Ennen: Tässä on asia, jonka useimmat missaavat: jakelu ratkaisee tuotteen menestyksen.
Jälkeen: Jakelu ratkaisee tuotteen menestyksen.

### 29. Dramaattinen kaksoispiste

AI käyttää kaksoispistettä keinotekoisena paljastuksena: lyhyt nimilauseke, kaksoispiste ja dramaattinen väite. Kaksoispiste itsessään ei ole virhe; sitä käytetään luetteloissa, selityksissä, lainauksissa ja otsikkomaisissa ilmauksissa.

Ennen: Paras osa: järjestelmä oppii jokaisesta korjauksesta.
Jälkeen: Järjestelmä oppii jokaisesta korjauksesta.

Ennen: Ratkaiseva yksityiskohta: erillinen agentti tarkistaa vastauksen.
Jälkeen: Erillinen agentti tarkistaa vastauksen.

### 30. Pintapuolinen tulkintalisä

AI lisää tosiasian perään näennäisen analyysin, joka ei kerro mekanismia tai seurausta. Suomenkielisiä tunnusmerkkejä ovat:

- "mikä korostaa yrityksen sitoutumista..."
- "mikä osoittaa asian merkityksen..."
- "heijastaen alan laajempaa muutosta"
- "osoittaen tiimin omistautumisen"

Poista tulkintalisä tai korvaa se lähdetekstissä jo olevalla konkreettisella vaikutuksella. Älä keksi vaikutusta.

Ennen: Päivitys lisää tiedostohaun, mikä korostaa tiimin sitoutumista parempiin työnkulkuihin.
Jälkeen: Päivitys lisää tiedostohaun.

Ennen: Hakutoiminto löytää vanhat luonnokset ilman sovelluksen vaihtamista, mikä osoittaa tuotteen käyttäjälähtöisyyden.
Jälkeen: Hakutoiminto löytää vanhat luonnokset ilman sovelluksen vaihtamista.

### 31. Teatraalinen rytmi

AI yrittää tehdä tekstistä iskevää katkomalla sen pinoksi lyhyitä fragmentteja, kielteisiä luetteloita tai itse vastattuja kysymyksiä. Yksittäinen fragmentti voi kuulua kirjoittajan ääneen. Pattern syntyy, kun rakennetta toistetaan tehokeinona ilman sisällöllistä syytä.

Tunnistus:

- "Ratkaisu? Parempi data."
- "Ei selityksiä. Ei tekosyitä. Pelkkiä tuloksia."
- "Siinä se. Koko juttu."
- useita peräkkäisiä kappaleita, joissa jokainen sisältää yhden samanmuotoisen iskulauseen

Ennen: Ratkaisu? Parempi data.
Jälkeen: Ratkaisu on parempi data.

Ennen: Ei selityksiä. Ei tekosyitä. Pelkkiä tuloksia.
Jälkeen: Tulokset ratkaisevat.

Säilytä katkonainen rytmi, jos se on selvästi kirjoittajan omaa tyyliä ja palvelee tekstin tarkoitusta.

### 32. Tasainen rytmi (LLM-prosa)

AI tuottaa metronomimaisesti tasapainoisia lauserakenteita: sama rytminen kaava toistuu virkkeestä toiseen. Tyypillinen rakenne: pitkä johdanto + abstrakti substantiivi + selittävä loppu. Yhdistelmä kolmesta muusta patternista (#13 merkittävyyden liioittelu, #17 täytesanat, #21 retorinen symmetria) — mutta niiden yhtäaikainen esiintyminen tekee rytmistä tunnistettavaa jo ensimmäisestä kappaleesta.

Ennen: Nykyaikainen ohjelmistokehitys on merkittävä ja keskeinen osa digitaalista transformaatiota. On syytä huomata, että alan kehitys on ollut erittäin nopeaa viime vuosina. Me näemme, että uudet teknologiat, innovatiiviset työkalut ja tehokkaat menetelmät ovat muuttaneet tapaa, jolla ohjelmistoja suunnitellaan, kehitetään ja ylläpidetään.
Jälkeen: Ohjelmistokehitys on muuttunut nopeasti. Uudet työkalut ovat muuttaneet tapaa tehdä työtä. Kaikki ei kuitenkaan ole vielä selvää.

Ennen: Asiakaspalvelu on keskeinen ja tärkeä osa yrityksen toimintaa. On huomattava, että laadukas palvelu luo merkittävän pohjan pitkäaikaisille asiakassuhteille. Voidaan todeta, että panostaminen asiakaspalveluun, henkilöstön kouluttamiseen ja prosessien kehittämiseen tuottaa tuloksia pitkällä aikavälillä.
Jälkeen: Asiakaspalvelu ratkaisee. Hyvä palvelu pitää asiakkaat — ja se näkyy tuloksessa.

---

## Tyylimerkinnät

Nämä eivät ole patterneita vaan muotoiluvalintoja joita AI suosii:

- **Lihavoinnin ylikäyttö.** AI lihavoi jokaisen avainsanan. Lihavoi vain se mikä oikeasti vaatii huomiota.
- **Emojit.** Poista ellei konteksti ole selvästi epämuodollinen (some, chat).
- **"Otsikko:" -listaus.** AI kirjoittaa "**Hyöty:** parempi suorituskyky", kun voisi sanoa "Suorituskyky paranee".
- **Mikro-otsikot ja turhat luettelot.** Älä lisää väliotsikkoa yhden tai kahden lyhyen virkkeen ylle. Älä muuta kahta tavallista virkettä luetteloksi vain visuaalisen rytmin vuoksi.
- **Lainausmerkit.** Julkaistavassa suomenkielisessä tekstissä ensisijaiset kokolainausmerkit ovat ”tällaiset”. Säilytä suorat lainausmerkit koodissa, raakatekstissä tai alustalla, joka ei tue typografisia merkkejä.
- **Em-dash (—) ajatusviivana.** Suomessa ajatusviiva on lyhyt `–` välilyönneillä (SFS 4175). AI käyttää amerikkalaista pitkää viivaa `—` koska koulutusdatassa painottuu englanti. Korvaa `—` merkillä `–` tai käytä pistettä, pilkkua tai kaksoispistettä.

---

## Täysimittainen esimerkki

### Ennen (AI-generoitu)

> **Kattava katsaus moderniin ohjelmistokehitykseen**
>
> Nykyaikainen ohjelmistokehitys on merkittävä ja keskeinen osa digitaalista transformaatiota. On syytä huomata, että alan kehitys on ollut erittäin nopeaa viime vuosina. Me näemme, että uudet teknologiat, innovatiiviset työkalut ja tehokkaat menetelmät ovat muuttaneet tapaa, jolla ohjelmistoja suunnitellaan, kehitetään ja ylläpidetään.
>
> Ketterät menetelmät, jotka ovat saaneet laajaa hyväksyntää, tarjoavat merkittäviä etuja perinteisiin lähestymistapoihin verrattuna. Kyseisten menetelmien avulla tiimit voivat suorittaa nopeamman reagoinnin muuttuviin vaatimuksiin. Tutkimukset osoittavat, että ketterää kehitystä hyödyntävät organisaatiot saavuttavat parempia tuloksia asiakastyytyväisyyden, tuottavuuden ja laadun saralla.
>
> Haasteista huolimatta ala jatkaa vahvaa kehitystään. Tekoäly tulee olemaan ratkaisevassa roolissa ohjelmistokehityksen tulevaisuuden muovaamisessa. Tulevaisuus näyttää valoisalta ja avaa uusia, jännittäviä mahdollisuuksia kaikille alan toimijoille.

### Jälkeen (luonnollistettu)

> Ohjelmistokehitys on muuttunut nopeasti. Uudet työkalut ja menetelmät ovat muuttaneet ohjelmistojen suunnittelua, kehitystä ja ylläpitoa.
>
> Ketterät menetelmät ovat yleistyneet. Niiden avulla tiimit voivat reagoida nopeammin muuttuviin vaatimuksiin.
>
> Tekoäly muuttaa ohjelmistokehitystä.

**Lähdehuomio:** Alkuperäisen tekstin väite paremmasta asiakastyytyväisyydestä, tuottavuudesta ja laadusta tarvitsee nimetyn lähteen. Väite poistettiin esimerkistä, koska lähdettä ei ollut annettu.

### Tehdyt muutokset

| # | Pattern | Muutos |
|---|---------|--------|
| 1 | Passiivin ylikäyttö | "on ollut erittäin nopeaa" → "on muuttunut nopeasti" |
| 2 | Nominaalirakenteet | "suorittaa nopeamman reagoinnin" → "reagoivat nopeammin" |
| 3 | Pronominien ylikäyttö | "Me näemme, että" → poistettu |
| 5 | Käännösrakenteet | "tapaa, jolla" → "suunnittelusta ylläpitoon" |
| 7 | Adjektiivikasaumat | "uudet teknologiat, innovatiiviset työkalut ja tehokkaat menetelmät" → "Uudet työkalut ja menetelmät" |
| 8 | Ylipitkät virkkeet | Ensimmäinen kappale pilkottu |
| 9 | Joka/jotka-kasautuminen | "jotka ovat saaneet laajaa hyväksyntää" → "ovat yleistyneet" |
| 10 | Virkakielisyys | "Kyseisten menetelmien avulla" → poistettu |
| 13 | Merkittävyyden liioittelu | "merkittävä ja keskeinen" → poistettu |
| 17 | Täytesanat | "On syytä huomata, että" → poistettu |
| 18 | Geneerinen lopetus | "Tulevaisuus näyttää valoisalta" → poistettu |
| 19 | Epämääräiset viittaukset | Lähteetön "Tutkimukset osoittavat" -väite poistettu ja lähdetarve merkitty |
| 20 | "Haasteista huolimatta" | Poistettu kaava, haasteet jätetty auki |
| 21 | Kolmen sääntö | Kolmen ryhmät karsittu |
| 32 | Tasainen rytmi | Monotoninen lauserakenne rikottu, rytmi vaihtelee |
| 27 | Kontrastiivinen kieltorakenne | Kieltolause poistettu, positiivinen väite suoraan |
