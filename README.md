# Kielenhuolto-kyky

Suomenkielisen tekstin tuottamiseen, luonnollistamiseen ja oikeakielisyyden tarkistamiseen tarkoitettu agenttikyky. Se yhdistää Janne Ikolan Suomettajan ja Aku Nikkolan suomi-finnish-skillin osa-alueet yhdeksi tehtäväkohtaisesti sovellettavaksi kokonaisuudeksi.

Kyky säilyttää tekstin tarkoituksen, merkityksen ja kirjoittajan äänen. Sen määrittely ei riipu tietystä kielimallista tai agenttiympäristöstä.

## Brief introduction

Kielenhuolto-kyky is a model-independent agent skill for Finnish writing, editing and proofreading. It combines Janne Ikola's approach to natural language, authorial voice and self-evaluation with Aku Nikkola's Finnish grammar and orthography guidance. References are consulted according to the task, genre and user instructions.

## Arkkitehtuuri

| Osa-alue | Vastuu |
|---|---|
| [Suomettaja](https://github.com/janneikola/suomettaja-skill), Janne Ikola | Luonnollistaminen, patternien tunnistus, kirjoittajan ääni ja itsearviointi |
| [Suomi-finnish-skill](https://github.com/akunikkola/suomi-finnish-skill), Aku Nikkola | Kielioppi, oikeinkirjoitus ja aihekohtaiset kielireferenssit |
| Kielenhuolto-kyky, Utu Hopiavuori | Tehtävän rajaus, työnkulku, sääntöhierarkia ja lähteiden yhteensovitus |

[SKILL.md](SKILL.md) on yhteinen toiminnanohjaus. [Referenssien README](references/README.md) kuvaa aineistojen vastuut ja alkuperän. [Kielioppiaineiston README](references/kielioppi/README.md) ohjaa aihekohtaisten ohjeiden valintaa ja lähteiden yhteensovittamista.

## Toimintatilat

| Tehtävä | Mitä kyky tekee |
|---|---|
| Kielenhuolto | Luonnollistaa tekstin ja tarkistaa oikeakielisyyden |
| Luonnollistaminen | Korjaa havaitut luonnollisuutta haittaavat piirteet |
| Oikoluku | Tarkistaa oikeakielisyyden ja erottaa varsinaiset virheet tyylisuosituksista |
| Kielikysymys | Selvittää kysymykseen soveltuvan säännön |
| Patternien tunnistus | Raportoi havaitut patternit muokkaamatta tekstiä tai päättelemättä sen kirjoittajaa |
| Uuden tekstin tuottaminen | Kirjoittaa pyydetyn sisällön ja tarkistaa sen kieliasun |
| Käännös | Kääntää suomeksi ja viimeistelee käännöksen vain nimenomaisesta pyynnöstä |

Lopputulos arvioidaan [eval.md](references/eval.md)-tiedoston avulla tehtävän laajuuden mukaisesti. Hyväksytyt rinnakkaismuodot, tietoinen puhekielisyys ja tekstilajille ominainen tyyli voivat säilyä sellaisinaan. Sisällön eettinen arviointi tai ajanmukaisuuden arviointi tehdään erillisestä pyynnöstä.

## Asennus

```bash
git clone https://github.com/uduntuntu/kielenhuolto-kyky \
  <skills-hakemisto>/kielenhuolto-kyky
```

Asenna `SKILL.md` ja sen referenssit samaan hakemistorakenteeseen agenttiympäristön tukemalla tavalla. Kyvyn käyttämiseen ei tarvita erillisiä upstream-skillejä.

```
kielenhuolto-kyky/
  SKILL.md
  README.md
  references/
    README.md
    patterns.md
    eval.md
    kielioppi.md
    kielioppi/
      README.md
      ydinsaannot.md
      lauserakenne.md
      luetelmat.md
      merkinnat.md
      sanojen-asu.md
      taivutus.md
      valimerkit.md
  custom_references/    # valinnainen
  custom_rules/         # valinnainen
  agents/               # valinnaiset alustakohtaiset metadatat
```

## Päivitys

```bash
cd <skills-hakemisto>/kielenhuolto-kyky
git pull
```

Omat mukautustiedostot on oletuksena rajattu versionhallinnan ulkopuolelle `.gitignore`-tiedostossa. Hakemistojen README-tiedostot kuuluvat versionhallintaan.

## Mukautukset ja sääntöhierarkia

Lisää omia Markdown-tiedostoja muuttamatta pohjareferenssejä:

- [custom_rules/](custom_rules/README.md): käyttäjän ja projektin velvoittavat säännöt, kuten termit, kirjoitusasut ja tyylivalinnat.
- [custom_references/](custom_references/README.md): kuvaileva tausta-aineisto, kuten sanastot, kohdeyleisö ja kirjoittajan äänen esimerkit.

Ohjeiden ensisijaisuus määräytyy [SKILL.md](SKILL.md):n mukaan. Käyttäjän tehtäväkohtaiset ohjeet ovat ensisijaisia. Tekstilajiin soveltuvat oikeakielisyyden säännöt ovat voimassa, ellei tehtävä perustele tarkoituksellista poikkeamaa. Mukautetut tyylisäännöt ohittavat oletusarvoiset tyylisuositukset ja patternit. Taustareferenssit auttavat tekemään valintoja.

## Upstream-päivitykset

Projektin pohjana on Suomettaja. Suomi-finnish-skillin kielioppiaineistoa seurataan omana kokonaisuutenaan. [Referenssien lähdekartta](references/README.md#upstream-lähteiden-vastaavuudet) yhdistää upstream-tiedostot paikallisiin vastineisiin.

Yhdistä upstream-päivitykset ensin niiden omiin aineistoihin. Katselmoi erikseen, tarvitseeko toiminnanohjausta, referenssien välistä vastuunjakoa tai paikallisia mukautuksia päivittää. Pidä upstream-aineistot, paikallinen integraatio ja alustakohtainen metadata erillään.

## Lähteet

- [janneikola/suomettaja-skill](https://github.com/janneikola/suomettaja-skill) (MIT)
- [akunikkola/suomi-finnish-skill](https://github.com/akunikkola/suomi-finnish-skill) (MIT)
- [Hakku/finnish-humanizer](https://github.com/Hakku/finnish-humanizer) (MIT), patternien lähde
- [petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop) (MIT), patternien ja itsearvioinnin lähde

Kielioppiaineisto perustuu muun muassa [Kielitoimiston ohjepankkiin](https://kielitoimistonohjepankki.fi/), [Kielitoimiston sanakirjaan](https://www.kielitoimistonsanakirja.fi/) ja [Isoon suomen kielioppiin](https://kaino.kotus.fi/visk/etusivu.php).

## Lisenssi

MIT – ks. [LICENSE](LICENSE).
