# Suomettaja — Finnish Language Editing Skill for Claude Code

A Claude Code skill that improves Finnish text quality. It identifies recurring AI-writing patterns, applies grammar guidance from Kielitoimiston ohjepankki, and makes the minimum effective edit while preserving the writer's own voice.

---

## Mitä se tekee

**Luonnollistaminen** — Tunnistaa ja korjaa 31 mekaanista kirjoituspatternia. Säilyttää kirjoittajan oman sanaston, rytmin, rekisterin ja hyödyllisen rosoisuuden.

**Kielenhuolto** — Tarkistaa oikeinkirjoituksen, kieliopin ja pilkutuksen Kielitoimiston ohjepankin sääntöjen mukaisesti.

**Havaintotila** — Nimeää tekstissä esiintyvät patternit, lainaa kohdan ja kertoo korjaussuunnan kirjoittamatta tekstiä uudelleen tai arvaamatta, kirjoittiko sen tekoäly.

**Itsearviointi** — Tarkistaa ennen palautusta, ettei muokkaus lisännyt väitteitä, lähteitä, mielipiteitä tai muuta alkuperäisestä puuttuvaa sisältöä.

### Tunnistettavat AI-patternit (31 kpl)

Suomenkieliset patternit:
- Passiivin ylikäyttö
- Nominaalirakenteet ("suorittaa tarkistuksen" → "tarkistaa")
- Pronominien ylikäyttö englannin mallin mukaan
- Puuttuvat partikkelit (-han/-hän, -pa/-pä, kyllä, vaan)
- Käännösrakenteet (englannin sanajärjestys suomessa)
- Genetiiviketjut
- Adjektiivikasaumat
- Ylipitkät virkkeet
- Joka/jotka-kasautuminen
- Virkakielisyys väärässä kontekstissa

Universaalit patternit (suomeksi):
- Merkittävyyden liioittelu ("keskeinen", "ratkaiseva", "elintärkeä")
- Mainosmainen kieli
- Mielistelevä sävy ("Hyvä kysymys!")
- Täytesanat ("On syytä huomata, että...")
- Geneerinen lopetus ("Tulevaisuus näyttää valoisalta")
- Näennäiset oivallukset ("Tässä on asia, jonka useimmat missaavat")
- Dramaattiset kaksoispisteet ("Paras osa: se oppii")
- Pintapuoliset tulkintalisät ("mikä korostaa yrityksen sitoutumista")
- Teatraalinen rytmi ("Ratkaisu? Parempi data.")
- Ja muut patternit — ks. [references/patterns.md](references/patterns.md)

### Kielioppisäännöt

- Yhdyssanat (yleisin virhetyyppi: "verkko sivusto" → verkkosivusto)
- Pilkutus (sivulauseet, Oxford-pilkku, desimaalipilkku)
- Iso/pieni alkukirjain (kansallisuudet, viikonpäivät, kuukaudet pienellä)
- Numerot ja lyhenteet (tuhaterotin välilyönti, EU:n, 15 %)
- Viivat (yhdysmerkki `-` vs. ajatusviiva `–`)

---

## Asennus

### Claude Code

```bash
# Kloonaa suoraan skills-kansioon
git clone https://github.com/janneikola/suomettaja-skill ~/.claude/skills/suomettaja
```

Skill aktivoituu automaattisesti seuraavassa Claude Code -sessiossa.

### Manuaalinen asennus

1. Lataa tai kloonaa tämä repo
2. Kopioi kansio `~/.claude/skills/suomettaja/`
3. Varmista rakenne:
   ```
   ~/.claude/skills/suomettaja/
     SKILL.md
     references/
       kielioppi.md
       patterns.md
       eval.md
     custom_references/    # valinnainen: omat lisäreferenssit
     custom_rules/         # valinnainen: omat lisäsäännöt
   ```

---

## Käyttö

Skill triggeröityy automaattisesti kun:
- Kirjoitat tai muokkaat suomenkielistä tekstiä
- Pyydät "humanisoimaan", "oikolukemaan" tai "parantamaan" suomea
- Pyydät tunnistamaan mekaanisia tai tekoälymäisiä kirjoituspatterneja ilman muokkausta
- Teksti kuulostaa robottimaiselta tai käyttää anglismeja

Voit myös kutsua sitä suoraan:

```
Suometa tämä teksti: [teksti]
```

```
Oikolue ja luonnollista: [teksti]
```

```
Tunnista tästä AI-tyyliset patternit, mutta älä kirjoita tekstiä uudelleen: [teksti]
```

### Esimerkki

**Ennen:**
> Sovelluksen uusi hakutoiminto edustaa merkittävää kehitysaskelta, joka vaikuttaa olennaisesti käyttäjien päivittäiseen työskentelyyn. On tärkeää huomata, että toiminnon avulla käyttäjät voivat löytää vanhat luonnokset poistumatta sovelluksesta.

**Jälkeen:**
> Uudella haulla löydät vanhat luonnokset poistumatta sovelluksesta.

---

## Tiedostorakenne

```
suomettaja/
  SKILL.md                  # Pääskilli: rooli, prosessi, säännöt
  references/
    patterns.md             # Kaikki 31 AI-patternia esimerkkeineen
    kielioppi.md            # Kielitoimiston ohjepankin säännöt
    eval.md                 # Muokkauksen ja havaintoraportin itsearviointi
  custom_references/        # Omat lisäreferenssit (brändin ääni, sanastot)
    README.md
  custom_rules/             # Omat lisäsäännöt (kielletyt sanat, termit)
    README.md
  README.md
  LICENSE
```

---

## Mukautukset

Voit laajentaa Suomettajaa omilla tiedostoilla, ilman että pohjaskilliä muokataan. Kaksi kansiota:

- **`custom_references/`** — kuvaileva taustamateriaali: brändin ääni, sanastot, hyvät esimerkit, kohdeyleisön kuvaus
- **`custom_rules/`** — käskevät direktiivit: kielletyt sanat, pakolliset termit, projektikohtaiset tyylivalinnat

Lisää vain `.md`-tiedostoja kansioihin. Suomettaja lukee ne automaattisesti seuraavassa käytössä.

**Esimerkki:**

```
custom_rules/
  brandin_termit.md    # "Acme Cloud" ei "acme cloud" tai "Acme-pilvi"
  kielletyt_sanat.md   # "ratkaisu", "innovatiivinen", "helppo"
```

**Sääntöhierarkia:** Käyttäjän istuntokohtaiset ohjeet määrittävät tehtävän ja tarkoitukselliset poikkeamat. Kielioppi ja oikeinkirjoitus (`references/kielioppi.md`) ovat muutoin voimassa. Omat säännöt (`custom_rules/`) voivat ohittaa pohjaskillin tyylisuosituksia ja patternisääntöjä mutta eivät tuottaa tahattomia kielioppivirheitä.

Tarkemmat ohjeet ja esimerkit: [`custom_references/README.md`](custom_references/README.md) ja [`custom_rules/README.md`](custom_rules/README.md).

**Versionhallinta.** Omat tiedostot on ignoroitu `.gitignore`ssa, joten `git pull` ei riko mukautuksiasi.

---

## Lähteet

Skill hyödyntää kolmea MIT-lisensoitua avoimen lähdekoodin projektia:

- **[Hakku/finnish-humanizer](https://github.com/Hakku/finnish-humanizer)** — suomenkieliset patternit ja kirjoittajaäänen periaatteet
- **[akunikkola/suomi-finnish-skill](https://github.com/akunikkola/suomi-finnish-skill)** — Kielitoimiston ohjepankkiin perustuva kielioppiohjeistus
- **[petergyang/no-ai-slop](https://github.com/petergyang/no-ai-slop)** — havainto- ja muokkaustilat, kirjoittajan äänen säilyttäminen ja itsearviointi

Kielioppisäännöt perustuvat:
- [Kielitoimiston ohjepankki](https://kielitoimistonohjepankki.fi/)
- [Kielitoimiston sanakirja](https://www.kielitoimistonsanakirja.fi/)
- [Iso suomen kielioppi](https://kaino.kotus.fi/visk/etusivu.php)

---

## Lisenssi

MIT — ks. [LICENSE](LICENSE)
