# Referenssit

Juuren [SKILL.md](../SKILL.md) määrittelee työnkulun, tehtäväkohtaisen aineiston valinnan ja sääntöhierarkian. Tässä hakemistossa ovat työn suorittamiseen tarvittavat kieli- ja tyylireferenssit.

| Tiedosto | Vastuu |
|---|---|
| [patterns.md](patterns.md) | AI-patternien tunnistus ja luonnollistaminen |
| [eval.md](eval.md) | Muokkauksen ja havaintoraportin itsearviointi |
| [kielioppi.md](kielioppi.md) | Suomettajan kielioppireferenssi, täydentävä aineisto |
| [kielioppi/README.md](kielioppi/README.md) | Kielioppiaineiston aihekohtainen valinta ja lähteiden yhteensovitus |
| [kielioppi/ydinsaannot.md](kielioppi/ydinsaannot.md) | Suomi-finnish-skillin kieliopin ydinsäännöt |
| [kielioppi/](kielioppi/) | Suomi-finnish-skillin kuusi aihekohtaista referenssiä |

## Upstream-lähteiden vastaavuudet

| Upstream | Upstream-tiedosto | Paikallinen tiedosto |
|---|---|---|
| [Suomettaja](https://github.com/janneikola/suomettaja-skill), `suomettaja/main` | `references/patterns.md` | `patterns.md` |
| Suomettaja | `references/eval.md` | `eval.md` |
| Suomettaja | `references/kielioppi.md` | `kielioppi.md` |
| [Suomi-finnish-skill](https://github.com/akunikkola/suomi-finnish-skill), `suomi-finnish-skill/main` | `SKILL.md`, luvut 1–9 | `kielioppi/ydinsaannot.md` |
| Suomi-finnish-skill | `references/{lauserakenne,luetelmat,merkinnat,sanojen-asu,taivutus,valimerkit}.md` | `kielioppi/`, samat tiedostonimet |

Pohjana ovat Suomettajan revisio `b13e5da` ja suomi-finnish-skillin revisio `1a059e1`. Patternit sisältävät lisäksi Kielenhuolto-kyvyssä säilytetyn tasaisen rytmin patternin (#32), jonka lähde on [Hakku/finnish-humanizer](https://github.com/Hakku/finnish-humanizer).

Päivityksissä vertaa kutakin lähdetiedostoa sen paikalliseen vastineeseen. Säilytä upstream-muutokset omissa tiedostoissaan ja käsittele paikalliset täydennykset sekä lähteiden yhteensovitus erillisessä adaptaatiossa. Juuren `SKILL.md` ja tämän hakemiston README-ohjeet määrittelevät, miten lähdeaineistoja käytetään yhdessä.
