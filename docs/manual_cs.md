# PanoStitch: uživatelská příručka

*Další jazyky: [English](manual_en.md) · [Deutsch](manual_de.md) · [Español](manual_es.md) · [Français](manual_fr.md) · [Polski](manual_pl.md)*

PanoStitch je program pro počítač na fotografii krajiny a noční oblohy se
čtyřmi kartami: spojí překrývající se snímky do panoramatu, složí snímky hvězd
do oblohy s nízkým šumem nebo do hvězdných stop, dokončí obrázek (ořez,
roztažení, barvy, šum) a udělá z řady snímků timelapse video. Čte JPEG, TIFF,
PNG, RAW z fotoaparátu, FITS a XISF. Každý krok proběhne až po stisknutí
příslušného tlačítka a každý výsledek si můžete před pokračováním prohlédnout a
opravit.

**Začínáte?** Přečtěte si [Začínáme](#1-začínáme) a pak kapitoly karty, kterou
potřebujete. V programu otevře **F1** kapitolu karty, na které právě jste.

Ovládací prvky jsou v této příručce uvedeny **tučně**, tak jak je uvidíte na
obrazovce v češtině. Jazyk okna (čeština, angličtina, němčina, španělština,
francouzština, polština) se přepíná vpravo
nahoře; tato příručka je v programu i pod tlačítkem **? Nápověda** (F1).

---

## Obsah

**Program**

1. [Začínáme](#1-začínáme)

**Skládání panoramat**

2. [Karta Panorama](#2-karta-panorama)
3. [Rychlý začátek](#3-rychlý-začátek)
4. [Krok za krokem](#4-krok-za-krokem)
5. [Pohyb v náhledu](#5-pohyb-v-náhledu)
6. [Projekce](#6-projekce)
7. [Tipy pro dobré panoramy](#7-tipy-pro-dobré-panoramy)

**Další karty**

8. [Skládání hvězd](#8-skládání-hvězd)
9. [Dodatečné úpravy](#9-dodatečné-úpravy)
10. [Timelapse](#10-timelapse)

**Pro všechny karty**

11. [Soubory RAW](#11-soubory-raw)
12. [Soubory FITS (astronomie)](#12-soubory-fits-astronomie)
13. [Ukládání](#13-ukládání)
14. [Řešení problémů](#14-řešení-problémů)
15. [Použití bez okna](#15-použití-bez-okna)
16. [Soubory](#16-soubory)
17. [Časté otázky](#17-časté-otázky)

---

## 1. Začínáme

### 1.1 Požadavky

- **Nic se neinstaluje.** Program je jediný soubor, `panostitch`
  (`panostitch.exe` na Windows, `PanoStitch.app` na macOS), a k tomu `panocli`, který dělá totéž
  z příkazové řádky bez okna (viz
  [Použití bez okna](#15-použití-bez-okna)). Na Linuxu potřebuje grafický ovladač s OpenGL a X11 nebo
  Wayland, což má každé grafické prostředí.
- **Soubory RAW z fotoaparátu** nepotřebují nic dalšího: dekodér RAW je
  součástí programu. Pokud máte nainstalovaný `dcraw_emu` z LibRaw,
  RawTherapee, darktable nebo dcraw, program je umí použít také (viz
  [Soubory RAW](#11-soubory-raw)).
- **Soubory FITS a XISF** nepotřebují nic dalšího.
- **Dialogy výběru souborů** nepotřebují na Windows a macOS nic navíc. Na
  Linuxu používají `zenity`, `kdialog` nebo `yad`, podle toho, co je
  nainstalované (většina prostředí jeden z nich má). Bez nich zadáváte cesty
  do pole pro cestu.

Pro sestavení programu ze zdrojového kódu potřebujete Rust
(<https://rustup.rs>): `cargo build --release` vytvoří
`target/release/panostitch`, `target/release/panocli` a
`target/release/panostack`.

### 1.2 Spuštění programu

Poklepejte na `panostitch`, nebo ho spusťte z terminálu:

```
panostitch
```

**Na macOS** je program `PanoStitch.app`, pro Macy s Apple Silicon i s Intelem
(můžete ho přetáhnout do Aplikací). Není podepsaný u Applu, takže první
spuštění macOS odmítne: otevřete **Nastavení systému → Soukromí a
zabezpečení** a klikněte na **Přesto otevřít** (na macOS 14 a starším klikněte
na aplikaci pravým tlačítkem a zvolte **Otevřít**). Nebo jednou v Terminálu:
`xattr -dr com.apple.quarantine` a za tím rozbalená složka. Z terminálu
spusťte `PanoStitch.app/Contents/MacOS/panostitch`.

Snímky nebo soubor projektu můžete rovnou předat k otevření:

```
panostitch ~/Pictures/pano/*.NEF
panostitch moje_pano.ppr
panostitch noc.stackproj            # otevře se na kartě skládání hvězd
panostitch noc.tlproj               # otevře se na kartě Timelapse
```

- Okno se otevře do jedné až dvou sekund. Pokud se neobjeví, spusťte program
  z terminálu: vypíše tam chybová hlášení.
- Dlouhé úlohy používají nejvýš 85 % jader procesoru a nechávají 15 % paměti
  volných, takže počítač zůstane použitelný. Fotky se načítají po tolika
  najednou, kolik volná paměť dovolí: počítač s malou pamětí jich načte
  najednou méně, místo aby mu paměť došla.

**Při prvním spuštění** se otevře **uvítací okno**: zvolte jazyk (angličtina,
pokud nevyberete jiný), vzhled (tmavý nebo světlý, moderní nebo klasický) a co
fotografujete: **☀ Denní fotky**, nebo **★ Noční obloha**. Pak ukáže karty a
jak začít. Když zrušíte **Ukázat při spuštění**, už se neukáže; **Průvodce ▾**
vpravo nahoře ho kdykoli otevře znovu. Každá karta má také **krátkého
průvodce**, který se ukáže při prvním otevření karty (lze v něm vypnout) a
z nabídky **Průvodce ▾ → Tato karta**.

### 1.3 Čtyři karty

| Karta | Co dělá | Kapitoly |
|---|---|---|
| **Skládání panoramat** | Spojí překrývající se snímky do jednoho panoramatu nebo mozaiky: krajiny, města, interiéry, panoramata Mléčné dráhy až k zenitu, mozaiky z dalekohledu. | [2–7](#2-karta-panorama) |
| **Skládání hvězd (krajina / stopy)** | Složí mnoho snímků ze stativu nebo dalekohledu: oblohu s nízkým šumem nad ostrou krajinou, hvězdné stopy, snímky hlubokého vesmíru. Ukazuje se v režimu Noc. | [8](#8-skládání-hvězd) |
| **Dodatečné úpravy** | Poslední kroky na libovolném obrázku: otočení a ořez, roztažení lineárních dat, vyvážení bílé, světla, křivky, barvy, šum, obloha a popředí zvlášť, uložení v požadované velikosti. | [9](#9-dodatečné-úpravy) |
| **Timelapse** | Udělá video z řady snímků: jeden vzhled pro všechny, odstranění blikání a jemný pohyb kamery. | [10](#10-timelapse) |

Karty si práci předávají: stack jde do Dodatečných úprav (**✎ Použít
v Dodatečných úpravách**) nebo do panoramatu jako jeden díl (**⇄ Použít ve
skládání panoramat**); uložené panorama jde do Dodatečných úprav (**✎ Dodatečně
upravit**); a vzhled z Dodatečných úprav může být výchozím bodem každého snímku
timelapse.

### 1.4 Horní lišta

| Ovládací prvek | Co dělá |
|---|---|
| **☀ Den / ★ Noc** | **Den** ukazuje jen to, co potřebují denní fotky (krajiny, města, interiéry, denní timelapse), a skryje nástroje pro noční oblohu: kartu Skládání hvězd, astrometrii (plate solving) a mřížku oblohy, režimy zobrazení, roztažení lineárních dat, neutrální pozadí, zmenšení hvězd, FITS / XISF a lineární ukládání. **Noc** ukazuje vše. Skrytím se žádné nastavení nemění: co je skryté, funguje dál, jak bylo nastaveno, a řádek pod ovládáním vypíše taková použitá nastavení (**★ Ukázat (Noc)** přepne). Snímky noční oblohy otevřené v režimu Den nabídnou přepnutí; otevření projektu skládání hvězd přepne na Noc. Skryje se i **Přechody v každé fotce** a fotky JPEG a z telefonu dostanou při prvním náhledu **Automatická expozice** (odškrtněte vedle **při prvním náhledu**, chcete-li je nechat, jak byly vyfoceny). |
| **Jednoduchý** | Vynechá pokročilé ovládání. Bez něj má každý krok sbalenou sekci **Pokročilé ▸** s málokdy potřebným nastavením: čtení RAW a parametry párování (Panorama), volby skládání hvězd kromě kompozice a oblasti oblohy, ořez v číslech a křivky (Dodatečné úpravy), pohyb kamery (Timelapse). Skryté hodnoty platí dál. Na kartě Panorama vynechá také skupiny předúprav, **✐ Masky snímků**, **Vynulovat posuny**, **Přechody v každé fotce** a **Ohnisko (× auto)** (každé se ukáže, dokud se používá) a v Nočním režimu první náhled sám roztáhne. |
| **Vzhled ▾** | **☼ Světlý**, **☾ Tmavý** nebo **● Červená noc**: vše v odstínech červené na černé, i obrázky, aby si oči při práci venku v noci zachovaly přivyknutí na tmu (jen na obrazovce: uložené soubory se nemění; obrázek ukazuje svůj červený kanál). **◆ Moderní** vzhled (oblejší, vzdušnější ovládání). **Barva zvýraznění**: barva tlačítek, výběru a drážek posuvníků, 8 na výběr (modrá je vzhled jako dosud); pozadí zůstává světlé nebo tmavé. **Barvy značek**: barva čáry obzoru, klíčových bodů a hvězd, spárovaných bodů, vybrané fotky, rámečku ořezu, mřížky oblohy a stop satelitů, u každé 8 na výběr: 5 světlých pro noční oblohu, 3 tmavé pro světlé, přeexponované snímky (zelená čára je na zelené polární záři nebo trávě špatně vidět); **↺ Jak byly** je vrátí. **Velikost textu**: text, tlačítka a všechno ostatní v okně od 80 do 200 %, také klávesami **Ctrl** a **+** nebo **−** (**Ctrl+0**: zpět na 100 %). Když se horní lišta nevejde, zabere dva řádky. **Zobrazené sekce**: skryjte sekce, které nepoužíváte (viz [Pohodlná práce](#15-pohodlná-práce)). |
| **Průvodce ▾** | Krátký průvodce zobrazenou kartou a uvítací okno. |
| **Jazyk** | Angličtina, čeština, němčina, španělština, francouzština nebo polština; přepne hned. Protokol skládání hvězd zůstává anglicky. |
| **? Nápověda** (F1) | Tato příručka s obsahem, hledáním, odkazy a tlačítkem Zpět. F1 otevře kapitolu zobrazené karty. |
| **Nedávné projekty** | Naposledy otevřené nebo uložené projekty všech druhů; kliknutím se projekt otevře na své kartě. |

Volby se ukládají do `ui.toml` ve složce nastavení: `~/.config/panostitch` na
Linuxu, `~/Library/Application Support/panostitch` na macOS,
`%APPDATA%\panostitch` na Windows.

### 1.5 Pohodlná práce

- **Zadávání hodnot:** každý posuvník má vedle sebe pole s číslem. Klikněte do
  něj, napište hodnotu a stiskněte **Enter**. **Poklepáním** na posuvník vrátíte výchozí hodnotu.
- **Skrývání sekcí:** klikněte pravým tlačítkem na nadpis sekce (např. *Křivky*
  nebo *Fisheye*) a zvolte **Skrýt tuto sekci**. Řádek na konci sloupce vypíše,
  co je skryté, a vedle je tlačítko **Zobrazit**; všechny sekce jsou ve **Vzhled ▾ →
  Zobrazené sekce**. Skryté sekce fungují dál tak, jak byly nastavené (• = něco je
  v nich nastavené). Očíslované kroky panoramatu, kroky skládání hvězd a rámečky
  pro uložení zůstávají vždy.
- **Přetažení myší:** přetáhněte snímky nebo složku na okno a přidají se na
  zobrazenou kartu (Dodatečné úpravy otevřou první snímek). Přetažený soubor
  projektu se otevře na své kartě.
- **Pamatuje si mezi spuštěními:** kartu, na které jste byli, nastavení
  skládání hvězd, nastavení videa timelapse a nastavení RAW ve skládání
  panoramat. Soubory, masky a vzhledy si nepamatuje; ty uchová soubor projektu.
- Dialogy pro soubory začínají ve složce použité naposledy. Po uložení otevře
  **Ukázat ve složce** složku ve správci souborů.
- **Zavření okna** se nejdřív zeptá, když běží úloha nebo práce není uložená
  v souboru projektu.

---

## 2. Karta Panorama

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Otevřít…] [Uložit…] │ [Obrázek + body] [Shody párů]        │ 3 · Projekce        │
│ Obrázky              │ [Panorama] [Přizpůsobit]             │  projekce, Focal,   │
│  Přidat Odebrat ▲▼   │ Pohled, Ořez, Zpět, Znovu            │  Yaw, Pitch, Roll   │
│  pole pro cestu      │                                      │ 4 · Skládání        │
│  seznam snímků       │                                      │  prolnutí, expozice,│
│  Reference, Předvolba│            hlavní náhled             │  automatická expo-  │
│  Pokročilé ▸ (RAW)   │                                      │  zice, Vyrovnat,    │
│ 1 · Význačné body    │                                      │  ořez, Posunout     │
│ 2 · Párování         │                                      │ 5 · Roztažení (Noc) │
│  Pokročilé ▸, Pár    │                                      │ formát, velikost    │
│                      │ stavový řádek (červeně)              │ [Náhled] [Uložit…]  │
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Levý sloupec:** otevření a uložení projektu, snímky, **Reference** a
  **Předvolba**, pak krok 1 (význačné body) a krok 2 (párování). Čtení RAW
  (**RAW přes**, **poloviční velikost**) a parametry párování jsou v sekci
  **Pokročilé ▸**.
- **Uprostřed:** náhled (**Obrázek + body**, **Shody párů**, **Panorama**),
  **překryvy**, **✂ Ořez**, **✐ Masky snímků**, zpět (**↶**) a znovu (**↷**).
  V **Zobrazit ▾** je to, co se kreslí přes obrázek (**▦ Mřížka**, **⊕ Mřížka
  oblohy** a co ukazuje), a tlačítka přiblížení.
- **Pravý sloupec:** krok 3 (projekce), krok 4 (skládání), krok 5 (roztažení;
  v režimu Noc) a velikost souboru. Pod nimi je stále vidět **rámeček
  ukládání**: formát, jedna věta o tom, co bude v souboru, s velikostí v
  pixelech, **◐ Náhled** a **⬇ Uložit panorama…**.
- **Červený stavový řádek** (pod náhledem): co program dělá, výsledky a chybová
  hlášení.

**▶ Spustit všechny kroky** udělá kroky 1 a 2 a náhled najednou; očíslované
kroky slouží ke kontrole a opravě každé části. V režimu **Den** jsou roztažení,
režimy zobrazení, astrometrie a mřížka oblohy skryté a FITS / XISF se
nenabízí; **Jednoduchý** vynechá i sekce **Pokročilé ▸**.

---

## 3. Rychlý začátek

**Fotografická panorama:**

1. Nechte zapnuté **poloviční velikost** (levý sloupec, **Pokročilé ▸**). Je to rychlejší a na kontrolu výsledku to
   bohatě stačí.
2. Zvolte **Předvolba** podle námětu (viz [Předvolby](#40-předvolby)).
3. Napište složku se snímky do pole pro cestu a stiskněte **Enter**, nebo
   klikněte na **Přidat…** a snímky vyberte. **Na pořadí nezáleží.**
4. Klikněte na **Spustit všechny kroky** a počkejte, až stavový řádek ukáže *Done*.
5. Vpravo zvolte **projekci**: **válcová** pro jednu řadu, **sférická**
   pro více řad nebo pro záběry sahající hodně nahoru či dolů. Je-li výsledek
   tmavý, klikněte na **Automatická expozice**; je-li horizont prohnutý, upravte
   **Sklon**. Tlačítkem **Automatický ořez** odříznete zubaté okraje.
6. Klikněte na **Uložit panorama…**. Chcete-li se k práci později vrátit,
   klikněte i na **Uložit projekt…**.

**Mozaika hlubokého vesmíru ze souborů FITS:**

1. Zvolte předvolbu **deep-sky mozaika**.
2. Načtěte dlaždice FITS (složené nebo jednotlivé snímky). Pro zobrazení se
   automaticky roztáhnou.
3. Klikněte na **Spustit všechny kroky** a potom na **Automatické roztažení**, aby roztažení
   odpovídalo celé mozaice. Podle potřeby ho dolaďte.
4. Uložte jako **`.fits`**, pokud chcete lineární data dál zpracovávat, nebo
   jako **`.tif`**, pokud chcete roztažený obrázek tak, jak ho vidíte.

---

## 4. Krok za krokem

**Zadávání čísel:** vedle každého posuvníku je číselné pole. Klikněte do něj,
napište hodnotu a stiskněte **Enter**. Hodnota se zaokrouhlí na krok a rozsah
posuvníku.

### 4.0 Předvolby

Nabídka **Předvolba** (levý sloupec, pod *Reference*) nastaví najednou všechny
hodnoty párování a skládání pro daný typ námětu. Každou hodnotu lze potom
dál měnit.

| Předvolba | Pro | Hlavní nastavení |
|---|---|---|
| **denní krajina** | denní panoramy, fotoaparát otáčený na místě | slabé odšumění, homografie, cylindrická projekce |
| **z ruky / mobil / interiér** | fotky z ruky (mobil, fotoaparát bez stativu), interiéry, blízké věci | více rohů, volnější párování, které snese drobné posuny ruky, homografie, cylindrická projekce |
| **astro / noční krajina** | noční obloha, Mléčná dráha nad krajinou | silné odšumění, volnější párování, sférická projekce, vyšší práh rohů (méně falešných rohů v šumu). Jas: **Automatická expozice** nebo **Expozice (EV)**; předvolby ho nemění |
| **deep-sky mozaika** | mozaiky hvězdných polí z dalekohledu, např. FITS | málo odšumění (hvězdy jsou malé), model podobnosti (posun + rotace pole), bez zpřesnění, přímočará projekce; použijte **Automatické roztažení** |
| **makro / mikroskop** | preparát nebo stolek posouvaný pod pevným fotoaparátem | model posunu (snímky se jen posouvají), bez zpřesnění, přímočará projekce |
| **sken / plochý dokument** | mapy, obrazy, dokumenty fotografované po částech | afinní model, bez zpřesnění, přímočará projekce |

Fotky na výšku se otočí podle značky orientace (JPEG, TIFF a PNG z mobilů a fotoaparátů i RAW soubory), jak je ukazují jiné programy.

### 4.1 Snímky (Images)

**RAW přes** a **poloviční velikost** jsou v sekci **Pokročilé ▸** v levém sloupci.

| Prvek | Co dělá |
|---|---|
| **Přidat…** | Otevře dialog pro výběr souborů. Vybrat můžete více souborů (Ctrl/Shift + klik). |
| **Pole pro cestu** | Napište cestu k souboru nebo ke **složce** a stiskněte Enter. Složka načte všechny snímky v ní, seřazené podle jména. Soubory pojmenované `panorama…` (dřívější výsledky) se přeskočí. |
| **Seznam snímků** | Kliknutím snímek vyberete a zobrazíte. **Ctrl + klik** přidá snímek do výběru nebo ho z něj odebere, **Shift + klik** vybere rozsah a **Ctrl+A** (s myší nad seznamem) vybere vše. Seznam se posouvá kolečkem myši. |
| **Odebrat** | Odstraní vybrané snímky. Totéž udělá klávesa **Smazat**, když je myš nad seznamem. |
| **Vymazat vše** | Odstraní všechny snímky. |
| **▲ / ▼** | Posune vybrané snímky v seznamu nahoru nebo dolů. Na pořadí záleží jen v režimech párování *sequential* a *grid*. |
| **Reference** | Snímek, kolem kterého se ostatní umisťují; zůstane nezkreslený. **auto (střed)** zvolí snímek uprostřed skupiny, což obvykle dává nejvyrovnanější výsledek. |
| **RAW přes** | Který převodník RAW použít, viz [Soubory RAW](#11-soubory-raw). Platí pro snímky přidané poté. |
| **poloviční velikost** | Načte soubory RAW a soubory FITS z barevných kamer v poloviční velikosti: asi 4× rychleji a se čtvrtinou paměti. Platí pro snímky přidané poté. Při ukládání s **Výstupní velikost** nad 50 % se soubory RAW načtou znovu v plné velikosti. |
| **Ignorovat orientaci z EXIF** | Načte fotky tak, jak je zaznamenal snímač fotoaparátu, neotočené podle značky orientace: pro fotky se špatnými nebo smíšenými značkami (např. focené přímo nahoru nebo dolů). Platí pro snímky přidané poté; projekt si volbu pamatuje. |

Značky v seznamu:

| Značka | Význam |
|---|---|
| modrý pruh | vybraný snímek; tmavší je aktuální snímek (pro zobrazení, jas a posouvání) |
| `R` | referenční snímek |
| `4345kp` | počet nalezených význačných bodů |
| `NEPROPOJENÝ` | snímek se nepodařilo připojit k panoramě (viz [4.3](#43-krok-2-párování-matching)) |

Výsledky párování zůstanou zachované, když snímky přeřadíte nebo odstraníte
jiné snímky. Párovat znovu tedy nemusíte.

**Předúpravy fotek** (oddíl pod seznamem snímků) upraví fotky před sešitím,
jako by to udělal RAW konvertor: velmi tmavé nebo nerovnoměrné snímky se lépe
spárují i prolnou, když je nejdřív zesvětlíte a vyčistíte (jako u Sequatoru, kde
často pomohlo upravit snímky nejdřív v Lightroomu). Úpravy platí pro všechny
fotky, nebo pro skupiny fotek s vlastním nastavením.

| Ovládací prvek | Co dělá |
|---|---|
| **Upravit** | Fotky, které nastavují prvky níže: **Všechny fotky** (když existují skupiny, **Ostatní fotky**: ty, které nejsou v žádné skupině) nebo skupina. **Vybrat její fotky** je vybere v seznamu. |
| **✚ Skupina z výběru** | Nová skupina z fotek vybraných v seznamu. Fotka je nanejvýš v jedné skupině. |
| **Skupiny podle řad** | Skupina pro každou řadu panoramatu, shora, zjištěná podle toho, kam spárované fotky míří (nejdřív spárujte). Řady u obzoru pak mohou dostat jinou expozici nebo vyvážení bílé než řada u zenitu. |
| **Smazat skupinu** | Její fotky se vrátí mezi ostatní. |
| **Expozice (EV)** | Světlejší nebo tmavší, v EV (na lineárním světle). |
| **Teplota**, **Odstín** | Vyvážení bílé jako v Dodatečných úpravách (v kelvinech se zaškrtávátkem **K**). |
| **Odstranit horké pixely** | (Noční režim) Odstraní horké pixely snímače: pixely, které vyčnívají na stejném místě alespoň v polovině fotek. Hvězdy se mezi fotkami panoramatu posouvají, takže se za horké pixely nepovažují. Pro všechny fotky; potřebuje aspoň tři fotky stejné velikosti a orientace. |
| **Použít na N fotek** | Předupraví fotky, jejichž předúprava se změnila. Samotná změna expozice nebo vyvážení bílé se udělá na fotkách v paměti (rychle); zapnutí nebo vypnutí horkých pixelů fotky načte znovu. Body i párování zůstanou. |

Dokud je oddíl otevřený, vybraná fotka ukazuje předúpravu ještě před použitím
(ve velikosti obrazovky). Předúpravy dostanou i fotky přidané později, otevřený
projekt a soubory RAW načtené znovu v plné velikosti pro uložení; projekt si
skupiny pamatuje. Kde předúprava mění expozici nebo vyvážení bílé fotky, její
korekce jasu začne znovu: pokud jste použil **◌ Vinětace**, klikněte na ni znovu.

**Stopy satelitů a letadel** (Noční režim, sekce pod Předúpravami fotek)
zakreslí stopy satelitů, letadel a meteorů oblohou vedle nich, se zachovaným
šumem a bez hvězd. Kde stejné místo ukazuje jiná fotka, panorama ho vezme
z ní, se skutečnými hvězdami.

| Ovládací prvek | Co dělá |
|---|---|
| **Najít stopy** | Hledá v každé fotce rovné čáry jasnější než obloha (několik desetin sekundy na fotku). Každý krátký kus čáry porovná s oblohou vedle něj, takže hvězdy, koruny stromů ani Mléčnou dráhu za stopy nepovažuje; krátká čárka musí být navíc jasná rovnoměrně po celé délce, na rozdíl od dvou tří hvězd v řadě. Krajinu, stromy a horizont vynechá. Velmi slabé stopy může minout: ty nakreslete. Nalezené stopy jsou zapnuté. |
| Seznam | Každá stopa: její fotka a délka. Zaškrtávací políčko ji zapne nebo vypne; kliknutí na název ukáže fotku; **✖** ji smaže. **Vše zapnout**, **Vše vypnout** pro všechny. **Zobrazit opravené** ukáže vybranou fotku bez značek, se zapnutými stopami zakreslenými: fotku, jak jde do panoramatu. |
| **✎ Nakreslit stopu** | Pro stopu, kterou hledání minulo: táhněte podél ní na vybrané fotce v zobrazení Obrázek. **Šířka (px)** nastaví, jak široký pás zakreslí. |

Zobrazení Obrázek ukazuje stopy fotky, dokud je sekce otevřená (zelené:
zapnuté; vypnuté: tenká čára po obou stranách, stopa sama zůstane volná) na fotce, jak byla načtena, takže zapnutá stopa je vidět pod průsvitnou značkou: to, co se zakreslí. **Zobrazit opravené** ukáže výsledek. Projekt si stopy nechá; při ukládání v plné velikosti
se zakreslí i ve fotkách plné velikosti.

### 4.2 Krok 1: Význačné body (Features)

Význačné body jsou výrazná místa, například rohy, hrany a hvězdy, která lze
rozpoznat na dvou překrývajících se snímcích.

Posuvníky jsou pod **Pokročilé** (potřeba jen zřídka: nastaví je předvolby).

| Posuvník | Výchozí | Význam |
|---|---|---|
| **Velikost pro detekci (px)** | 2000 | Před hledáním se snímek zmenší na tuto velikost (delší strana). Větší je přesnější, ale pomalejší. |
| **Max. počet bodů** | 5000 | Horní mez na snímek. Body se rozmístí rovnoměrně po celém snímku. |
| **Práh rohů** | 0,001 | Minimální síla rohu. Nižší najde i slabší rohy (užitečné u oblohy nebo mlhy), vyšší jen výrazné. |
| **Odšumění (σ px)** | 1,5 | Před hledáním rozmaže šum snímače. Pro **noční snímky** a zašuměné snímky s vysokým ISO ho zvyšte (2–3); pro hvězdná pole a čisté denní snímky s jemnými detaily ho snižte (0,5–1). |

Klikněte na **Najít význačné body**. Náhled ukáže aktuální snímek s body jako
**žlutými kroužky**. Měly by být rozložené po částech snímku, které se
překrývají s jinými snímky. Znovu se zpracují jen snímky, u kterých se změnilo
nastavení. Tmavé a lineární snímky (noční záběry, FITS) nevadí: detekce si
kontrast upraví sama.

### 4.3 Krok 2: Párování (Matching)

Párování najde stejné body na dvou snímcích. **RANSAC** pak ponechá jen páry
bodů, které odpovídají jednomu geometrickému modelu (tzv. *inliery*).

**Které dvojice se zkoušejí (nabídka Pairs):**

| Pairs | Kdy použít |
|---|---|
| **všechny páry** | Výchozí. Každý snímek se zkouší s každým, takže **na pořadí nezáleží** a i více řad funguje samo. U mnoha snímků trvá déle (74 fotek ≈ 35 s). |
| **postupně** | Jedna řada, snímky v pořadí pořízení. Každý snímek se páruje jen s následujícím. Nejrychlejší. |
| **mřížka** | Více řad ve známém pořadí: **Sloupce mřížky** snímků v řadě, řada za řadou. Zkoušejí se sousedé vpravo, dole a úhlopříčně. Pokud byla každá druhá řada fotografována opačným směrem, zapněte **had**. |

**Nastavení:**

| Prvek | Výchozí | Význam |
|---|---|---|
| **Sloupce mřížky** | 5 | Snímků v řadě (jen v režimu grid). |
| **Poměrový test** | 0,8 | O kolik lepší musí být nejlepší shoda než druhá nejlepší. Nižší je přísnější (méně, ale spolehlivějších shod), vyšší dá více shod. |
| **Max. vzdálenost** | 0,35 | Jak odlišně mohou dva body vypadat, aby se ještě spárovaly. |
| **Tolerance RANSAC (px)** | 5,0 | Jak daleko (v pixelech) smí shoda ležet od modelu, aby se ještě počítala jako inlier. |
| **Min. inlierů** | 20 | Nejmenší počet inlierů, aby se dvojice počítala jako skutečný překryv. |
| **Model** | homography | Jak se jeden snímek zobrazí na druhý, viz níže. |
| **zpřesnit** | zapnuto | Globální zpřesnění, viz níže. |
| **plate solving snímků oblohy** | zapnuto | Najde snímky oblohy ve hvězdném katalogu, viz níže. |
| **Zkreslení objektivu** | Soudek / poduška (k1) | Co ze zkreslení objektivu zpřesnění hledá, viz níže. |
| **každý snímek vlastní zkreslení** | vypnuto | Každá fotka dostane vlastní zkreslení objektivu, viz níže. |

**Kdy se dvojice počítá jako skutečný překryv:** potřebuje alespoň *Min.
inliers* inlierů, jasná většina jejích shod musí souhlasit a transformace musí
být věrohodná (nesmí snímek převrátit ani extrémně roztáhnout). Tím se
odfiltrují falešné shody mezi snímky, které se ve skutečnosti nepřekrývají.

**Modely:**

| Model | Kdy použít |
|---|---|
| **homografie** | Běžné panoramy: fotoaparát otáčený na místě. Výchozí. |
| **afinní** | Skeny nebo fotografie plochého předmětu z velké dálky. |
| **podobnost** | Jen posun, otočení a rovnoměrné zvětšení, např. mozaiky z dalekohledu s rotací pole. Stabilní i při malém počtu shod. |
| **posun** | Jen posun, např. skener nebo stolek mikroskopu. Nejrobustnější, nejméně pružný. |

**Umístění a globální zpřesnění (refine):** snímky se propojí přes své
nejsilnější dvojice, počínaje referenčním snímkem. Se zapnutým **zpřesnit** (jen
u modelu homography) se pak všechny dvojice řeší najednou jako jeden otáčející
se fotoaparát. Malé chyby se tak rozloží rovnoměrně, místo aby se sčítaly, a
uzavřou se smyčky mezi řadami; to odstraní většinu „duchů“. Zároveň se odhadne
soudkovité zkreslení objektivu (výrazné u širokoúhlých objektivů) a při
vykreslení se opraví. Dvojice, které do společného řešení nezapadají, se
**automaticky vyřadí**, protože jde obvykle o falešné shody nebo o něco, co se
pohnulo. Stavový řádek ukáže, kolik jich bylo vyřazeno, a **typickou chybu
dvojic** (1–3 px je dobré).

**Zkreslení objektivu.** **Zkreslení objektivu** určuje, co zpřesnění
hledá kromě natočení: **Vypnuto (jen natočení)** pro objektivy bez zkreslení
(nebo už opravené fotky); **Soudek / poduška (k1)**, výchozí, pro prosté
prohnutí rovných čar; **Polynomické, vlnité (k1, k2)** pro vlnité zkreslení
mnoha širokoúhlých objektivů („moustache“), kdy se čáry uprostřed prohýbají
na jednu stranu a v rozích na druhou (k1·r² + k2·r⁴, jako v Huginu a PTGui).
Se zapnutým **každý snímek vlastní zkreslení** dostane každá fotka vlastní
hodnoty, které se drží blízko společných tam, kde toho její body moc neřeknou:
pro zoom, který se mezi snímky posunul, nebo fotky ze dvou objektivů. Natočení
každé fotky se zpřesňuje vždy samostatně. Stavový řádek ukáže nalezené
hodnoty. Když typická chyba dvojic zřetelně klesne, bohatší model se vyplatí;
jinak nechte jednodušší.

**Noční obloha: párování podle hvězd.** Rohové body jen zřídka spárují snímky,
na kterých je jen obloha: každá hvězda vypadá jako každá jiná. Když body
dvojice selžou, porovnají se proto její **hvězdy**: trojúhelníky sousedních
hvězd podle úhlů mezi nimi. Ty se nemění, když se otočí fotoaparát ani když se
otočí obloha, takže se spárují i snímky pořízené minuty po sobě. Takové dvojice
mají v menu **Pár** poznámku *(hvězdy)* a stavový řádek je spočítá. Přijmou se
jen dvojice s dostatkem hvězd v překryvu, z nichž se velká část shoduje. Stačí
pár desítek hvězd, i v mezerách mezi mraky.
U fotoaparátů mířících daleko od sebe (řada nahoru a řada dolů) leží vzdálené
rohy snímku za druhým fotoaparátem; tam se posuzuje jen část, kterou pokrývají
shody.

**Noční obloha: plate solving.** Snímky, na kterých je (téměř) jen obloha
(95 % a víc, jak to program změří), se najdou ve hvězdném katalogu, který je
součástí programu (Hipparcos a Tycho-2, asi 42 000 hvězd do 8. magnitudy):
jejich hvězdy se identifikují, bez jakékoli nápovědy, kam fotoaparát mířil. Dva
takové snímky, které se překrývají, se pak propojí hvězdami identifikovanými
v obou, i když je překryv malý nebo párování selhalo, a pár, který párování
spojilo špatně, se opraví. Katalog také přesně změří ohnisko každého snímku,
takže se zohlední i zoom, který se mezi snímky se stejným ohniskem v EXIFu
posunul. Seznam snímků označí nalezené snímky ★; pohled na snímek ukáže střed
(rektascenze, deklinace), počet identifikovaných hvězd a pole a zakroužkuje
tyto hvězdy modře. Snímky s krajinou zůstávají na ostatním párování. Trvá to
méně než sekundu na snímek; vypíná se volbou **plate solving snímků oblohy**.

**Mřížka oblohy.** Když jsou snímky nalezené ve hvězdném katalogu, nakreslí
**Zobrazit ▾ → ⊕ Mřížka oblohy** nad náhledem do panoramatu souřadnice oblohy, jako mřížka v
Sirilu: čáry rektascenze a deklinace s čísly a kroužky se jmény nejjasnějších
hvězd, Messierových a dalších jasných objektů (při přiblížení přibývají; jen
tam, kde fotky ukazují oblohu). Vychází ze všech hvězd identifikovaných na
snímcích, takže sleduje projekci, sklon i naklonění panoramy; kde se obloha
mezi snímky pootočila, je jen přibližná (roh náhledu uvádí, jak přesně sedí).
Kreslí se jen v náhledu, do uložené panoramy se nedostane.

Šipka **▾** vedle tlačítka vybírá, co mřížka ukazuje: **Mřížka RA / Dec**,
**Mřížka výška / azimut** (kružnice po 10° od obzoru nahoru, směry S, SV, V …
a čáry azimutu až 5° pod obzor; nejdřív narovnejte obzor, výšky se počítají od
něj), **Obrazce souhvězdí** (čáry mezi jejich hlavními hvězdami), **Názvy
souhvězdí**, **Hranice souhvězdí** (západní souhvězdí, z KStars) a **Názvy
hvězd a objektů**; s volbou **Katalogové názvy** se místo Mirfak, Galaxie
v Andromedě a h Persei ukáže α Persei, M31 a NGC 869. Přes popředí (stromy, kopce, budovy) se mřížka nekreslí;
**I přes popředí** ji kreslí všude. Barvy mřížky, mřížky výška / azimut
a souhvězdí se nastavují ve **Vzhled ▾ → Barvy značek**.

**Souřadnice oblohy ve FITS.** Panorama uložená jako FITS (se snímky
nalezenými v katalogu hvězd) nese i nebeské souřadnice každého pixelu, ve
standardu FITS (WCS), v té projekci, kterou má. Siril, PixInsight, astropy
nebo DS9 pak ukážou rektascenzi a deklinaci a umí ji popsat. Přesnost je
stejná jako u mřížky oblohy (zhruba desetina stupně); hlášení po uložení
uvede *s nebeskými souřadnicemi (WCS)*. Dostanou je i soubory XISF (jako
klíčová slova FITS). Stejně tak výsledek Skládání hvězd uložený jako FITS nebo
XISF: hotový obrázek se vyřeší podle hvězd na obloze (ne u startrails) a
protokol uvede, jestli se to podařilo.

**Zoom, který se posunul.** Při míření nahoru nebo dolů se kroužek zoomu může
mezi snímky pootočit vlastní vahou. U souborů RAW je ohnisková vzdálenost
každého snímku známá: body se hledají ve všech snímcích ve stejném měřítku a
zpřesnění dopasuje každou ohniskovou vzdálenost zvlášť. Stavový řádek pak
napíše *Ohnisková vzdálenost se mezi snímky měnila (15–17 mm)*.

**Otáčející se obloha.** Obloha se otáčí o 15° za hodinu, takže řady pořízené
deset minut po sobě ji vidí posunutou o 2,5°. Když fotky
mají zapsaný čas pořízení (soubory RAW, a také JPEG, TIFF nebo PNG, kterým
zůstaly údaje z fotoaparátu), zpřesnění změří toto otáčení z dvojic podle hvězd spolu s dvojicemi
na zemi, takže fotoaparáty jsou umístěné správně. Stavový řádek napíše *obloha
se mezi snímky otáčela o 14,9°/h*: blízko 15 znamená, že se to povedlo. Při
vykreslení se hvězdy všech snímků ukážou tak, jak byly v jednom okamžiku
(uprostřed focení), zatímco země a světlo oblohy zůstanou na svém místě; u
stromů a jiných siluet zůstane každý snímek, jak byl pořízen.

**Tlačítka:**

- **Spárovat**: spáruje dvojice zvolené v nabídce Pairs (paralelně), potom
  snímky umístí a zpřesní.
- **Znovu spárovat**: znovu spáruje jen zobrazenou dvojici s aktuálním
  nastavením.
- **Zahodit pár**: přestane používat zobrazenou dvojici (pro shodu, která je
  zjevně špatná); umístění se přepočítá bez ní.
- **Spustit všechny kroky**: body, párování, umístění a náhled najednou.

Pohled **Shody párů** ukazuje dva snímky vedle sebe:

- **zelené čáry**: inliery (správné shody)
- **červené čáry**: outliery. Skryjete je přepínačem **odlehlé body**.

Nabídka **Pár** vypisuje přijaté dvojice s počtem inlierů. Dvojice označené
*rejected* neprošly některou kontrolou; text pod nabídkou uvádí proč.

**Jak vypadá dobrý výsledek:** desítky zelených čar nebo více, všechny
popisující stejný posun, a průměrná chyba 1–2 px.

**Nepropojené snímky:** snímek bez přijaté dvojice k ostatním je v seznamu
označen `NEPROPOJENÝ` a **do panoramy se nezahrne**, aby ji nepokazil. Zapněte
**ukázat nepropojené snímky** (nad obrázkem, objeví se, jen když takové snímky jsou), aby se takové snímky ukázaly v řadě
pod panoramou, a umístěte je ručně pomocí **Ctrl + tažení**.

**Kontrolní body ručně.** Když se dva snímky samy nespojí (málo kontrastní
obloha, tráva pod stativem, špatně spojený pár), zadejte odpovídající body sami,
jako v PTGui: **✚ Kontrolní body…** v panelu Párování otevře oba snímky
zobrazeného páru vedle sebe, každý s vlastním zoomem. Jiné snímky zvolíte
v **Vlevo** / **Vpravo**, nebo projděte páry jeden po druhém tlačítky **◀ Pár**
a **Pár ▶**. Klikněte na bod v jednom snímku, pak na stejný bod ve
druhém; **přichytit na hvězdy** posadí kliknutí na střed nejbližší hvězdy. Pro
obvyklý model (homografie) stačí dva body; zadejte jich 4–8 rozložených po
překryvu. Jakmile je bodů dost, čára od každého bodu ukazuje, kam ho klade
výpočet (dlouhá čára: špatný bod; pravé kliknutí ho smaže), a žlutý křížek
ukazuje, kde by měl být protějšek nového bodu. U bodů na obloze mezi snímky
focenými minuty po sobě zaškrtněte **body jsou hvězdy**. **✔ Použít body**
vytvoří pár: nahradí jiný výsledek pro tyto dva snímky, zůstane i při novém
párování (**Znovu spárovat** ho nahradí), zpřesnění ho nikdy neodmítne a uloží se
do projektu.

Můžete také nejdřív kliknout na několik bodů v jednom snímku a pak na stejné
body ve druhém, ve stejném pořadí: body bez protějšku jsou žluté a očíslované.
Zatím nepoužité body zůstanou, když editor zavřete nebo ukážete jiný pár (do
ukončení programu): otevřete znovu tytéž dva snímky a budou tam.

**Vaše body rozhodují.** Kde se zadané body neshodnou s páry nalezenými
automaticky, řídí se snímky vašimi body; automatické páry, které jsou pak daleko
mimo, zpřesnění odmítne (se zapnutým **zpřesnit**). Stavový řádek řekne, jak
přesně vaše body sedí. Když snímek leží na špatném místě a zůstane tam, nebo se
místo něj posune soused, zadejte body mezi tímto snímkem a **dvěma** jeho
sousedy: z jediného páru nelze poznat, který z jeho dvou snímků je špatně. Pokud
vaše body nesedí, i když každý označuje na obou snímcích totéž, použijte
**Zahodit pár** na špatný pár těchto snímků.

### 4.4 Krok 3: Projekce (Projection)

Jak jednotlivé projekce vypadají, popisuje kapitola [Projekce](#6-projekce).

| Prvek | Význam |
|---|---|
| **Nabídka projekce** | 14 projekcí, viz [Projekce](#6-projekce) |
| **Ohnisko (× auto)** | Ohnisková vzdálenost se odhadne ze shod. Tento posuvník ji násobí. Vypadá-li panorama do stran stlačená nebo roztažená, zkuste hodnoty 0,8 až 1,2. |
| **Natočení (°)** | Otočí celou panoramu doleva nebo doprava: určuje, který směr bude uprostřed. Hodí se u 360° panoram (např. aby jádro Mléčné dráhy bylo uprostřed, ne na okraji). Když panorama nejde dokola a jeden jeho konec by se uřízl a ukázal u druhého okraje, program natočení nastaví sám; hodnota, kterou nastavíte vy, zůstane. |
| **Sklon (°)** | Nakloní celou panoramu nahoru nebo dolů. Slouží k **narovnání prohnutého horizontu** (například když fotoaparát mířil dolů). |
| **Naklonění (°)** | Otočí celou panoramu. Slouží k vyrovnání šikmého horizontu. |
| *Jemné nastavení* | Yaw, pitch a roll mají posuvník, číselné pole a **◀ ▶**. Posuvníky pitch a roll jsou jemné u 0° (kde bývají opravy) a dál hrubší. Pomalým tažením číselného pole je to 0,02° na pixel, kliknutím do něj můžete hodnotu napsat; dvojklik nastaví 0°. **◀ ▶** krokují po 0,1° (se Shiftem po 1°). |
| **⟷ Auto obzor** | Najde obzor v náhledu a nastaví sklon a naklonění tak, aby byl rovný (natočení zůstane). Viz níže. |
| **✎ Obzor ručně** | Klikněte body podél obzoru sami, pak **✔ Srovnat obzor**. Viz níže. |
| **⊙ Vystředit bod** | Klikněte na bod panoramatu: yaw a pitch ho otočí doprostřed náhledu; roll zůstane. Viz níže. |
| **Vynulovat ohnisko / natočení / sklon / naklonění** | Vrátí tyto čtyři posuvníky na výchozí hodnoty. |

Titulek náhledu ukazuje velikost panoramy, ohniskovou vzdálenost v pixelech,
zorný úhel referenčního snímku a typickou chybu zarovnání.

Tyto prvky mění náhled okamžitě (jakmile náhled existuje).

**Automatické srovnání obzoru.** Panorama málokdy vyjde s rovným obzorem:
když referenční snímek mířil trochu nahoru nebo dolů, obzor se prohne do vlny
nebo do „U“, a nevyrovnaný stativ ho nakloní. **⟷ Auto obzor** najde v náhledu
okraj oblohy (kde se obloha potkává se zemí, sloupec po sloupci), vyhladí ho
křivkou 4. řádu (jednotlivé stromy, kopce a lampy se počítají méně) a natočí
pohled (**sklon** a **naklonění**; **natočení** zůstane) tak, aby byl každý jeho
bod ve stejné výšce. Na kouli je to přesné: vodorovný obzor je přímka přes
válcovou, sférickou, Mercatorovu, Hammerovu i Mollweideovu panoramu; u přímočaré
projekce se obzor dostane na středovou čáru, jediné místo, kde je tam rovný.
Nalezený obzor se vykreslí zelenou čarou (se zapnutými **překryvy**), takže je
vidět, jak se narovná; stavový řádek uvede, o kolik byl mimo. Zpět (Ctrl+Z)
vrátí původní úhly. Okraj oblohy je silueta krajiny, ne vždy skutečný obzor:
v panoramatu užším než 90° by svah vypadal jako náklon, proto se tam naklonění
větší než 8° nepoužije. V panoramatu širším než 200° je obzor kružnice kolem
fotoaparátu: tam program vezme kružnici, na které leží přechody ze světla do tmy
v největším počtu sloupců, takže ho nesplete světlá tráva ani cesta pod obzorem.

**Ruční označení obzoru.** Kde silueta není obzor (kopce, město, mlha),
**✎ Obzor ručně** ho dovolí označit: klikněte na panoramatu 2 nebo více bodů
podél obzoru, rozložených po jeho délce (pravé tlačítko odebere nejbližší).
Body se proloží křivka (4. řádu; přes 4 body 3. řádu); **✔ Srovnat obzor**
(nebo Enter) ho srovná jako výše, Esc zruší.

**Dva body stačí** pro obzor, který je rovný, ale nakloněný: přímka přes ně nastaví roll; 4 a více bodů sledují obzor, který se ohýbá. **⊙ Vystředit bod**: klikněte na bod panoramatu (na obzoru, vrcholu hory, budově) a yaw a pitch otočí náhled tak, aby se dostal doprostřed, ve válcovém nebo sférickém zobrazení do výšky obzoru. **▦ Mřížka** nad náhledem přes něj položí mřížku rovných čar (jen pro zobrazení), abyste posoudili, zda jsou obzor a svislice rovné.

Obojí je k dispozici jen tam, kde může být vodorovný obzor rovný: přímočará,
válcová, sférická, Mercatorova, Hammerova a Mollweideova projekce, ne little
planet, tunel, rybí oko, stereografická ani příčné projekce.

### 4.5 Krok 4: Skládání (Compose)

| Prvek | Význam |
|---|---|
| **Prolnutí** | *Pokročilé.* **chytré** (výchozí): vícepásmové prolínání s odstraněním duchů. Jemné detaily pocházejí v každém místě z jednoho snímku, takže nevzniknou dvojité obrazy lidí, světel ani blízkých předmětů. Rozdíly jasu se prolnou v širokém pásu, takže nevzniknou ostré spoje. Kde se překrývající snímky neshodují (něco se pohnulo), převezme se celá oblast z jednoho snímku. **prolnutí**: prosté plynulé míchání; kde se něco pohnulo, ukáže duchy. **šev**: každý pixel z nejvíce středového snímku; bez duchů, ale s ostrými spoji. **průměr**: prostý průměr; hlavně pro kontrolu zarovnání. |
| **Velikost náhledu (px)** | *Pokročilé.* Velikost náhledu (delší strana). Větší je ostřejší, ale pomalejší. Při přiblížení se detail stejně dopočítá (viz [Pohyb v náhledu](#5-pohyb-v-náhledu)). |
| **Expozice (EV)** | Zesvětlí nebo ztmaví celou panoramu, od −3 do +8 EV (+1 EV = dvakrát jasnější). Tmavé astro panoramy často potřebují +1,5 až +4. |
| **Jas (výběr)** | *Pokročilé → Oprava jednoho snímku.* Jasový faktor **vybraných** snímků. |
| **ukázat nepropojené snímky** | Nad obrázkem, jen když některé snímky nejsou propojené. Ukáže je v řadě pod panoramou, aby je šlo umístit ručně; dokud jsou ukázané, budou i v uloženém souboru. |
| **Automatická expozice** | Nastaví **Expozice** podle aktuálního náhledu: typický jas na střední šedou, aniž by se přepálilo víc než nejjasnějších 0,5 % (hvězdy, lampy). |
| **Vyrovnat** | Udělá fotky stejně jasné a stejné barvy tam, kde se překrývají: činitele jasu a barvy pro každou fotku, změřené po celých překryvech, i v hladké obloze (přepálená místa a pohyblivé mraky se nepočítají). Telefony mění expozici i vyvážení bílé snímek od snímku, což je vidět jako fleky na obloze. **po párování** (zpočátku zaškrtnuté) to udělá samo po každém párování, kromě fotek noční oblohy, kde to lépe udělá **◌ Vinětace**. **↺ Jak vyfoceno** činitele zruší. |
| **◌ Vinětace** | Změří v překryvech tmavší rohy snímků (vinětaci) spolu s jasem každého snímku a obojí odstraní: žádné pruhy na čisté modré nebo noční obloze tam, kde se snímky potkávají. Jeden průběh pro všechny snímky (jeden objektiv). Dalším kliknutím se vypne; ukládá se do projektu. **Vinětace: rohy tmavší (EV)** (Pokročilé) pod tím nastaví míru ručně, i bez měření (pak prostý pokles k rohům); **Vinětace ±** v *Opravit vybraný snímek* změní podíl jednoho snímku (−1 žádná, +1 dvojnásobná). **Přechody v každé fotce** (zapnuto) změří i vlastní přechod jasu každé fotky, jednu stranu jasnější než druhou, a odstraní ho: pro švy tam, kde obloha během focení na jedné straně zjasněla (město, svítání, Měsíc), pro odlesk nebo objektiv tmavší na jedné straně. Odstraní se jen to, v čem se fotky neshodují; přechod oblohy samotné zůstane (pro pozdější extrakci pozadí). Stavový řádek uvede největší nalezený přechod. |
| **Vynulovat posuny** | Zruší všechna ruční posunutí. |
| **Automatický ořez** | Ořízne panoramu na největší obdélník, který je celý pokrytý snímky, takže zmizí černé zubaté okraje. Náhled pak ukazuje oříznutý výsledek a **Uložit panorama…** ho uloží. Stavový řádek uvede, kolik panoramy zůstalo. Nejdřív narovnejte horizont (Pitch, Roll); z prohnuté panoramy zbude jen úzký pruh. |
| **Zrušit ořez** | Zruší ořez. Ořez se zruší i automaticky, když změníte cokoli, co snímky posune (projekci, ohnisko, yaw, pitch, roll, ruční posuny, párování). |
| **✂ Ořez** (nad náhledem) | Vyznačte na panoramatu část, která zůstane: natáhněte rámeček, jeho hrany a rohy ho upraví, tažením uvnitř ho posunete. Potvrďte **✂ Ořez: hotovo** (Esc zruší). Vykreslí a uloží se jen tato část, takže velké panorama potřebuje méně paměti a kvůli samotnému ořezu nemusíte do záložky Dodatečné úpravy. **Zrušit ořez** ho odstraní; stejně jako automatický ořez zmizí při změně geometrie. |
| **⬇ Uložit a upravit…** (rámeček vpravo dole) | Uloží panorama a pak ho otevře v záložce Dodatečné úpravy. |
| **◧ Doplnit prázdná místa** (krok 4) | Vyplní prázdné rohy a okraje vymyšlenou oblohou a zemí (automatické doplnění), viz níže. |
| **Nudge ← ↑ ↓ →** | *Pokročilé → Oprava jednoho snímku.* Posune aktuální snímek o jeden pixel náhledu (viz níže). |
| **Opravit vybraný snímek** | *Pokročilé → Oprava jednoho snímku.* Ručně pootočí vybraný snímek kolem jeho středu a přidá k jeho zkreslení objektivu (k1, k2), viz níže. |

V pohledu **Panorama** je obrys každého snímku vykreslen a očíslován:

- **silná oranžová čára**: aktuální snímek
- **světle modrá čárkovaná**: další vybrané snímky
- **azurová cikcak**: referenční snímek
- **tenká bílá**: ostatní snímky
- **žluté čáry** od středu ke středu: vazby použité k umístění snímků

Přepínačem **překryvy** v liště je vypnete a uvidíte samotnou panoramu.

**Kliknutím do obrysu** snímek vyberete (funguje i s vypnutými překryvy).

**Ruční posouvání snímků:** držte **Ctrl** a táhněte snímek, nebo použijte
šipky či tlačítka **Posunout vybraný**. Snímek se posune spolu se snímky, které jsou k
němu připojené dál od reference (podél žlutých vazeb). Referenční snímek se
nehýbe; celou panoramu posunete pomocí Pitch a Roll.

**Oprava jednoho snímku.** **Opravit vybraný snímek** (pod tlačítky Nudge)
pootočí vybraný snímek kolem jeho vlastního středu (**Pootočení (°)**), pro
fotku, která je proti sousedním trochu pootočená, a přidá k jeho zkreslení
objektivu: **Zkreslení k1 +** ohýbá rovné čáry (− soudek, + poduška),
**Zkreslení k2 +** působí hlavně v rozích; s opačným znaménkem než k1 opraví
vlnité zkreslení („moustache“). Pod tím jsou hodnoty, které našlo zpřesnění.
Opravy platí pro všechny vybrané snímky; **Zkreslení na všechny snímky** dá
všem snímkům stejné k1 a k2 (jeden objektiv), **Vynulovat** je odstraní. Dají
se vrátit zpět, ukládají se do projektu a nové zpřesnění je zachová.

**Masky snímků.** Kde spojení vybere špatnou fotku (strom nebo člověk, který se
pohnul, auto, duch), řekněte mu, kterou použít: **✐ Masky snímků** nad
náhledem. Shift+kliknutí do panoramatu vybere snímek pod kurzorem (další
Shift+kliknutí: další snímek v tom místě; jeho obrys se vykreslí jeho barvou),
nebo napište jeho číslo. Pak levým tlačítkem namalujte, kde se má ten snímek
použít; pravé tlačítko maže. Každý snímek má vlastní masku, takže namalujte
tolik snímků, kolik potřebujete (řádek pod tlačítky je vypíše; ✕ jednu
odstraní). Masky jsou zobrazené barevně a očíslované, náhled se po každém tahu
obnoví a okraj je měkký, takže změna nemá šev. Masky patří ke snímku (zůstanou
na místě i při změně projekce nebo ořezu), jdou vrátit přes Zpět a ukládají se
do projektu.

**Doplnění prázdných míst (autocomplete).** **◧ Doplnit prázdná místa** v
kroku 4 vyplní části obdélníku, které nepokrývá žádná fotka (prázdné rohy a
okraje; uvnitř ořezového rámečku, pokud je), vymyšleným obsahem, který navazuje
na okolí, jako to dělá Microsoft ICE: obloha pokračuje svým jasem a barvou,
s hvězdami a zrnem zkopírovanými z fotek, země svou trávou. Každá malá část
prázdného místa si vezme nejpodobnější kousek z fotek, od hrubého k jemnému, a
v plném rozlišení se dokopíruje vyfocený detail. Náhled to ukazuje a ukládání
to provede v plném rozlišení (hlášení řekne, jaký podíl byl doplněn). Hodí se
na oblohu, které je nahoře trochu málo, nebo na zubatý okraj; velké prázdné
místo se stane věrohodnou, ale vymyšlenou oblohou. Je to vymyšlené: před
zveřejněním to zkontrolujte a tam, kde na tom záleží (soutěže, věda), to uveďte. Dokud je zapnuté, říká to oranžový řádek nad náhledem a soubor FITS nebo XISF nedostane nebeské souřadnice (vymyšlené hvězdy nejsou skutečné).

### 4.6 Krok 5: Roztažení histogramu (Stretch)

Tento krok se ukazuje v režimu Noc (i se zapnutým **Jednoduchým**).

Astronomické snímky (a tmavé převody RAW) jsou obvykle **lineární**: zajímavé
detaily leží v nejtmavších několika procentech rozsahu jasu a snímek vypadá
skoro černě. Roztažení histogramu je zviditelní.

| Prvek | Význam |
|---|---|
| **Histogram** | Rozložení jasu v náhledu panoramy (v pohledu Panorama) nebo v aktuálním snímku (v ostatních pohledech), v logaritmickém měřítku. **Modrá čára** značí černý bod, **bílá čára** bílý bod a **oranžová křivka** ukazuje, jak se vstupní jas (zleva doprava) převádí na výstupní (zdola nahoru). |
| **Černý bod** | Vše s tímto nebo nižším jasem bude černé. Nastavte ho těsně pod pozadí oblohy (levý okraj hlavního vrcholu histogramu). |
| **Středy** | Zesvětlí (menší hodnoty) nebo ztmaví (větší hodnoty) střední tóny bez ořezání. 0,5 je neutrální. Snímky hlubokého vesmíru obvykle potřebují 0,005–0,05. |
| **Bílý bod** | Vše s tímto nebo vyšším jasem bude bílé. |
| **Automatické roztažení** | Nastaví všechny tři hodnoty podle aktuálního histogramu: černý bod těsně pod pozadím oblohy, střední tóny tak, aby pozadí vyšlo asi na 25 % šedi (stejný princip jako automatické roztažení v PixInsightu). |
| **Vynulovat roztažení** | Zpět bez roztažení (0 / 0,5 / 1). |

- Roztažení mění jen to, jak se snímky **zobrazují** a jak se panorama ukládá
  do TIFF, PNG nebo JPEG. Párování pracuje vždy s původními daty.
- **Soubory FITS** se při načtení automaticky roztáhnou pro zobrazení, a to
  podle všech načtených snímků FITS dohromady.
- Změna roztažení je okamžitá, nic se nepřepočítává.
- **Expozice** se uplatní před roztažením.

**Pohled: co vidíte a co se uloží.** **Pohled** nad náhledem volí, jak se
panorama ukazuje na obrazovce. **Jak se uloží** (výchozí) ukazuje to, co zapíše
**Uložit panorama…**: roztažený obraz, nebo, když soubor dostane lineární data, tato data
zesvětlená jen pro obrazovku. Ostatní položky jsou režimy zobrazení ze Sirilu:
*Lineární*, *Logaritmus*, *Odmocnina*, *Druhá mocnina*, *Asinh*, *AutoStretch*
nebo *Vyrovnání histogramu*, s posuvníky **Low** a **High**: hodnoty pod Low
jsou černé, nad High bílé (pro slabá lineární data zkuste High kolem 0,01–0,1;
↺ je vrátí). Mění jen obrazovku, nikdy soubor, a vedle nich zůstává oranžová
poznámka **jen pohled**; změny roztažení se v nich neukazují, takže roztažení
posuzujte v **Jak se uloží**. V Nočním režimu řádek pod lištou říká, co bude v souboru.
Když v něm budou lineární data, je **5 · Roztažení** zašedlé, protože roztažení by v
souboru nebylo: chcete-li ho uložit roztažené, zvolte nad **Uložit panorama…** **Roztažené (k prohlížení)**.
Viz *Co vidíte a co se uloží* v kapitole 13. Výsledek skládání hvězd a karta
Dokončení mají stejnou nabídku.

### 4.7 Zpět, znovu a projekty

**Zpět / znovu:** šipky **↶** a **↷** nad náhledem, nebo **Ctrl+Z** a
**Ctrl+Y** (také **Ctrl+Shift+Z**). Stavový řádek uvede, co se vrátilo, např.
*„Undone: Pitch (°) 0 → 10“*.

- Vrátit lze: každý posuvník, nabídku a přepínač nastavení; přidání,
  odstranění a přeřazení snímků; výsledky párování (Match, Re-match, Discard);
  referenční snímek; ruční posuny; jas; automatický ořez.
- Tažení posuvníku je **jeden** krok, ať táhnete jakkoli dlouho. Změny dvou
  různých prvků jsou vždy dva kroky.
- Odstraněné snímky zůstávají kvůli vrácení v paměti, takže se vrátí okamžitě
  i s výsledky párování.
- Pamatuje se posledních 100 kroků. Vrátit nelze: věci týkající se jen
  zobrazení (zoom, zvolený pohled, překryvy), *RAW přes* a *half size* a
  ukládání souborů.

**Projekty:** **Uložit projekt…** (nahoře v levém sloupci) uloží soubor projektu
s příponou **`.ppr`**. **Otevřít projekt…** ho znovu načte. Cestu k souboru
`.ppr` můžete také napsat do pole pro cestu a stisknout Enter, nebo s ním
program spustit: `panostitch moje_pano.ppr`. Projekty uložené staršími verzemi
(`.panoproj`) se otevírají dál a při uložení si ponechají svůj název.

Projekt obsahuje:

- snímky (úplnou cestu a cestu relativní k souboru projektu)
- všechna nastavení: posuvníky, nabídky, přepínače, včetně roztažení
- výsledky párování, takže se nic nemusí párovat znovu
- ruční posuny, jasové faktory, referenční snímek a ořez
- *RAW přes* a *half size*, aby se snímky načetly stejně

Samotné snímky v projektu **nejsou**; načítají se ze svých souborů. Přesunete-li
fotografie spolu se souborem projektu (např. celou složku), najdou se přes
relativní cestu. Chybějící soubory program ohlásí a vynechá.

Nastavení je v souboru jako čitelný text (formát TOML); shodné body jsou
zabalené a zaberou asi 15 kB na snímek. Projekty uložené před verzí 0.6 se
otevírají jako dřív a novým uložením se zmenší. Verze 0.5 projekt z verze 0.6
otevře, ale snímky páruje znovu.

---

## 5. Pohyb v náhledu

| Akce | Myš | Klávesnice | Tlačítko |
|---|---|---|---|
| Posun | tažení **levým** tlačítkem | šipky (pohledy Image a Pair) | |
| Přiblížení | kolečko nahoru | `+` | **Zobrazit ▾ +** |
| Oddálení | kolečko dolů | `-` | **Zobrazit ▾ −** |
| Zpět na celek | | `F`, `0` nebo `Home` | **Přizpůsobit** |
| Výběr snímku (pohled Panorama) | klik do jeho obrysu | | |
| Zobrazit / skrýt obrysy, čísla, vazby | | | přepínač **překryvy** |
| Posun snímku (pohled Panorama) | **Ctrl + tažení** | šipky (`Shift` = 10 kroků) | **← ↑ ↓ →** |
| Zpět | | `Ctrl+Z` | **↶** |
| Znovu | | `Ctrl+Y` nebo `Ctrl+Shift+Z` | **Znovu** |

Tlačítka **Obrázek + body**, **Shody párů** a **Panorama** přepínají mezi
třemi pohledy.

**Další zkratky** (zkratku tlačítka ukáže najetí myší):

| Klávesy | Skládání panoramat | Skládání hvězd |
|---|---|---|
| `Ctrl+Enter` | **Spustit všechny kroky** | **Start** |
| `P` / `Ctrl+P` | `P`: **Náhled** | `Ctrl+P`: **Rychlý náhled** |
| `Ctrl+S` | uloží projekt (do otevřeného souboru projektu hned; poprvé se zeptá na název) | totéž |
| `Ctrl+Shift+S` | **Uložit panorama…** | |
| `Ctrl+O` | **Otevřít projekt…** | totéž |
| `Esc` | | zruší běžící skládání |
| `F` | přizpůsobí obraz náhledu | totéž |

Na macOS místo `Ctrl` použijte `Cmd`.

**Zavření okna** se nejdřív zeptá, pokud běží skládání nebo pokud práce v
některé kartě není uložená v projektu. Pak můžete projekt uložit, přesto
skončit, nebo zrušit.

**Ostré přiblížení:** náhled je zmenšený obrázek. Když panoramu přiblížíte a
chvíli počkáte, viditelná oblast se znovu vykreslí v rozlišení obrazovky z
původních snímků. Můžete tak zkontrolovat jemné detaily a spoje.

---

## 6. Projekce

Panorama zabírá víc, než dokáže ukázat plochá fotografie, takže ji program musí
*promítnout* do roviny. Každá projekce něco zkresluje:

| Projekce | Vypadá jako | Nejlepší pro | Omezení |
|---|---|---|---|
| **přímočará** | běžná fotografie: rovné čáry zůstanou rovné | úzké panoramy (do ~100°), architektura, mozaiky z dalekohledu | se šířkou záběru se okraje extrémně roztahují |
| **válcová** | vodorovné čáry se ohýbají, svislé zůstanou svislé | většina vodorovných panoram | ne pro vysoké záběry (horní a dolní okraj se roztahují) |
| **sférická** (sférická, ekvidistantní válcová) | jako válcová, ale méně roztažená svisle | velmi široké a 360° panoramy, prohlížeče panoram | rovné čáry se ohýbají |
| **Mercator** (Mercatorova) | mezi válcovou a sférickou | široké panoramy s určitou výškou | roztahuje se u horního a dolního okraje |
| **stereografická** | podobná rybímu oku, tvary zůstávají kulaté | velmi široké zorné úhly, kreativní záběry | silné zakřivení |
| **příčná válcová** | válcová položená na bok: svislé čáry se ohýbají, vodorovné zůstávají rovné | **svislé panoramy** (od horizontu k zenitu), vztyčený oblouk Mléčné dráhy | ne pro široké vodorovné záběry (přetečou přes horní a dolní okraj) |
| **příčný Mercator** (příčná Mercatorova) | jako příčná válcová, do stran méně roztažená | svislé panoramy s určitou šířkou | jako výše |
| **fisheye** (rybí oko, ekvidistantní) | kulatý obraz, vzdálenost od středu úměrná úhlu | **celooblohové pohledy**: Pitch nakloňte tak, aby byl zenit uprostřed | okraje stlačené |
| **fisheye ekvisolidní** (rybí oko, plochojevné) | kulatý obraz zachovávající poměr ploch | celooblohové pohledy, jak vypadá většina objektivů typu rybí oko | okraje stlačené ještě víc |
| **malá planeta** | země uprostřed, obloha kolem ní jako prstenec | 360° panoramy se zemí, kreativní | panorama musí sahat hodně dolů |
| **tunel** | obloha uprostřed, horizont kolem ní | 360° noční obloha, stopy hvězd, stromy zespodu | panorama musí sahat hodně nahoru |
| **ortografická** | zeměkoule viděná zvenku | kreativní; ukazuje polovinu koule | okraje jsou velmi stlačené |
| **Hammer** (Hammerova–Aitoffova) | oválná mapa celé koule se správným poměrem ploch | panoramy celé koule jako jeden obraz, celooblohové hvězdné mapy | tvary u okrajů zkreslené |
| **Mollweide** (Mollweideova) | oválná plochojevná mapa, u pólů plošší | jako Hammerova; klasická celooblohová mapa v astronomii | tvary u okrajů zkreslené |

Vypadá-li horizont jako úsměv nebo zamračení, upravte **Sklon**. Je-li šikmý,
upravte **Naklonění**. **Natočení** otáčí pohled do stran. U rybího oka, malé planety a
tunelu určuje Pitch, co bude uprostřed.

---

## 7. Tipy pro dobré panoramy

- **Překryv** sousedních snímků 30–50 %, i mezi řadami. U mozaik z dalekohledu
  obvykle stačí 15–25 %.
- **Otáčejte fotoaparátem** kolem objektivu, ne kolem sebe. Pokud to jde,
  použijte stativ, ideálně s panoramatickou hlavou.
- **Zamkněte expozici, vyvážení bílé a ostření** (ruční režim), aby si všechny
  snímky odpovídaly.
- **Přelepte kroužek zoomu** u nočních panoramat: při míření nahoru se zoom
  může posunout. PanoStitch si s tím poradí, ale pevná ohnisková vzdálenost se
  páruje nejlépe.
- Vyhněte se pohyblivým předmětům v překryvech, nebo je zachyťte jen na jednom
  snímku.
- **Držte fotoaparát vodorovně.** Nakloněný fotoaparát ohne horizont (oprava
  pomocí Pitch a Roll).
- U dlouhých sérií nejdřív zkontrolujte výsledek se zapnutým **poloviční velikost**.
- Pokud načítáte snímky po složkách, neukládejte výsledek do složky se
  zdrojovými snímky. Soubory pojmenované `panorama…` se přeskakují, jiné názvy
  ale ne.

---

## 8. Skládání hvězd

Karta **Skládání hvězd (krajina / stopy)** (v režimu Noc) spojí mnoho snímků téže
scény do jednoho obrázku: oblohy s nízkým šumem a ostrými hvězdami, nebo
hvězdných stop. Je určená pro krajinářskou astrofotografii: fotoaparát stojí
na stativu, obloha se mezi snímky pohybuje, popředí ne.

Funguje jako Sequator, ale s tím, co Sequatoru chybí: bias a flat-dark snímky,
32bitový lineární výstup, samostatný snímek popředí, hvězdné stopy bez mezer,
automatické rozpoznání oblohy a žádná černá skříňka: každý snímek se změří a
ohodnotí, graf ukáže naměřené hodnoty a protokol vypíše každý krok, co udělal a
jak dlouho trval.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Fotky                │ [Základní snímek] [Výsledek]      │ Po skládání             │
│  Snímky oblohy       │ [Report snímků]                   │  Pozadí, Barvy          │
│  Základní snímek     │                                   │  Barevný šum            │
│  ▸ Darky, flaty …    │   základní snímek (tu se kreslí   │  Světelné znečištění    │
│  Přidat Odebrat      │   obloha), výsledek, jak se uloží,│  Jas, Tón …             │
│  volby skupiny       │   nebo report snímků              │                         │
│                      │                                   │ ── stále vidět ──────   │
│ Co vytvořit          │                                   │ Uložit jako název typ   │
│  Předvolba           │                                   │ [Složka…]               │
│  Kompozice           │                                   │ co bude v souboru       │
│  Oblast oblohy       │                                   │ [Rychlý náhled] [Start] │
│  ▸ Pokročilé         │ stavový řádek                     │ [Uložit výsledek…]      │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Klikněte na položku** v seznamu vstupů nebo v seznamu nastavení: pod
seznamy se objeví její volby a vysvětlení.

**Předvolby** (nad seznamem nastavení) nastaví vše pro typický námět jedním
kliknutím: **Krajina s Mléčnou dráhou** (zmrazené popředí, oblast oblohy
detekovaná automaticky, korekce zkreslení, světelné znečištění), **Star
trails** (vyplněné mezery) a **Deep sky (telescope)** (celý snímek je obloha,
extrakce pozadí, kalibrace barev, automatické roztažení). Každé nastavení lze
dál měnit. Během skládání ukazuje ukazatel průběhu pod náhledem krok, uplynulý
čas a odhadovaný zbývající čas. Po skončení se nahoře v pravém panelu objeví
krátký **přehled**: kolik snímků se složilo z kolika (včetně vynechaných a
vyřazených), kalibrační snímky, jak dlouho to trvalo, velikost výsledku a
uložený soubor s jeho velikostí, nebo co se pokazilo. × ho zavře.

### 8.1 Rychlý start

1. Zvýrazněte **Snímky oblohy**, klikněte na **Přidat…** a vyberte snímky oblohy
   (nebo zadejte cestu k souboru či složce do pole pro cestu a stiskněte Enter).
2. Zvýrazněte **Oblast oblohy**, zvolte **Hraniční čára** a v náhledu základního
   snímku táhněte čáru podél horizontu, nebo klikněte na **Rozpoznat oblohu** a
   masku opravte štětcem. Hvězdy se hledají jen na obloze.
3. Klikněte na **Rychlý náhled**: malý, rychlý výsledek z nejvýše 10 snímků
   pro kontrolu nastavení. Nic se neukládá.
4. Podívejte se na rámeček vpravo dole, který je stále vidět: do **Uložit jako**
   napište název souboru (nebo celou cestu), nebo vyberte navržený název v
   rozbalovacím seznamu vedle, ve druhém seznamu zvolte typ souboru a tlačítkem
   **Složka…** složku (výchozí: `stacked.tif` vedle prvního snímku oblohy).
   Pokud soubor už existuje, nový se bude jmenovat `stacked_2.tif` a rámeček
   to oznámí (**nahradit ho** přepíše ten starý). Název, který sami napíšete
   nebo vyberete, zůstane, s upozorněním, pokud už existuje; **další volný
   název** přidá číslo. Ve všech záložkách je to stejné. Jedna věta říká, co v souboru bude. Když na snímky nestačí místo,
   objeví se oranžový řádek (⚠); kolik ho potřebují, ukáže myš podržená nad
   **▶ Start**. Potom klikněte na **▶ Start**.
5. Upravte dodatečné zpracování vpravo; výsledek se hned aktualizuje.
   **Uložit výsledek…** ho uloží znovu s novým nastavením. Když už výsledek není
   to, co je v souboru, objeví se vedle tlačítka *od uložení změněno*.

### 8.2 Vstupní soubory

| Položka | Co nafotit |
|---|---|
| **Snímky oblohy** (*Snímky hvězd* v jednoduchém režimu) | Snímky oblohy: stejná ohnisková vzdálenost, clona a expozice. Nejlepší je RAW; TIFF, FITS nebo XISF jen pokud jsou data stále lineární (neupravená). **Normalizace** a **Odstranit gradient každého snímku**: viz pod tabulkou. |
| **Základní snímek** (*Základní snímek* v jednoduchém režimu) | Snímek, ke kterému se ostatní zarovnají. Prázdné = prostřední světlý snímek. Jiný zvolíte v rozbalovacím seznamu vedle **Základní snímek**, nebo vyberte snímek v seznamu světlých snímků a klikněte na **Použít jako základní**. |
| **Tmavé snímky** (*Tmavé snímky* v jednoduchém režimu) | Tmavé snímky (darky): krytka na objektivu, stejné ISO a čas, pořízené těsně před snímky oblohy nebo po nich. Odstraní tepelný šum a horké pixely. |
| **Bias snímky** (*Bias snímky* v jednoduchém režimu) | Nejkratší čas, krytka na objektivu, stejné ISO. |
| **Flaty** (*Snímky vinětace* v jednoduchém režimu) | Flaty: rovnoměrně osvětlená bílá plocha, stejná ohnisková vzdálenost a clona. Opraví tmavší rohy a stíny prachu. |
| **Flat darky** (*Flat darky* v jednoduchém režimu) | Darky k flatům: stejné ISO a čas jako vinětační snímky. |
| **Snímek popředí** | Nepovinné: jeden snímek země ze stejného místa stativu – za modré hodinky, s dlouhou expozicí nebo nízkým ISO. Pod oblastí oblohy nahradí (zašuměné, tmavé) složené popředí. **Přizpůsobit jas** ho přizpůsobí jasu složeného popředí; **Expozice (EV)** ho odtud zesvětlí nebo ztmaví. Potřebuje oblast oblohy. |
| **Výstup** | Nastavuje se v řádku **Uložit jako**: název, typ a složka. `.tif` / `.png` (16 bitů), `.jpg` (8 bitů) nebo `.fits` / `.xisf` (32bitová čísla s plovoucí čárkou, lineární, k dalšímu zpracování v Siril, PixInsight apod.). |

**Snímky na výšku** (fotoaparát otočený na výšku) se skládají na výšku: po
odečtení darků a flatů (ty potřebují orientaci senzoru) se každý snímek otočí
podle záznamu fotoaparátu u základního snímku. Náhled, hranice oblohy, kterou
kreslíte, i uložený výsledek jsou na výšku. Projekt nebo nastavení uložené před
verzí 0.4.1 s ručně nakreslenou oblastí oblohy si ponechá starou (otočenou na
bok) orientaci, aby nakreslená čára dál seděla.

Všechny kalibrační snímky jsou nepovinné. Při vysokém ISO hodně pomůže i
několik tmavých snímků.

**Normalizace** srovná oblohu každého snímku se základním snímkem, než se
snímky složí: *Aditivní* posune úroveň každého snímku (pro pozadí, které se
mění: světelné znečištění, Měsíc, soumrak), *Multiplikativní* ji vynásobí (pro
jiné expozice nebo noci; dřívější *Sjednotit expozici*), *Aditivní se
škálováním* ji posune a přeškáluje na rozptyl základního snímku, jako to Siril
dělá ve výchozím nastavení pro skládání s odmítáním. **Odstranit gradient
každého snímku** před skládáním proloží obloze každého snímku rovinu (gradient
1. řádu, jako *subsky 1* v Sirilu) a odečte ji, úroveň zůstane: pro světelné
znečištění, které se mění snímek od snímku a které by už složený obraz
neztratil. Hvězdy a objekty se do proložení nepočítají; u krajinek se opravuje
jen oblast oblohy.

**Seznamy souborů:** každá skupina má své soubory v rozbalovacím seznamu
vedle svého názvu, takže ani stovky světlých snímků není třeba procházet.
Vyberte v něm soubor a uvidíte ho v náhledu; **Odebrat** a **Použít jako základní**
pracují s tímto souborem, **Vymazat** vyprázdní celou skupinu.

**Zašuměné flaty** (málo snímků, nebo příliš tmavé v jedné barvě, např. při
modrém zdroji světla) se automaticky vyhladí; záznam postupu to uvede i s
tím, jak byly zašuměné. Jinak by se jejich šum otiskl do každého snímku a při
posunu hvězd by z něj vznikly jemné pruhy.

**Dočasné soubory:** mezivýsledky se na disk neukládají. Snímky se drží v
paměti, nebo – zabírají-li víc než polovinu volné paměti – v jednom dočasném
souboru ve složce výstupu, který se smaže hned po skončení (za běhu není ani
vidět). Záznam postupu uvede, co platí. Pokud na něj není místo, běh se
ještě před začátkem zastaví se zprávou: zapněte **Poloviční velikost** (čtvrtina
místa) nebo ukládejte výstup na disk s víc volného místa. Ani mastery (dark,
bias, flat) se neukládají.

**Darky, flaty, biasy a snímek popředí** jsou sbalené pod **Darky, flaty,
popředí**, s počtem souborů v názvu; skupina se sama otevře, když takové
soubory přidáte. **Normalizace** a **Odstranit gradient každého snímku** jsou
sbalené pod **Sjednocení snímků**, pod snímky oblohy.

### 8.3 Nastavení

**Kompozice** a **Oblast oblohy** jsou vidět vždy; ostatní nastavení jsou v sekci **Pokročilé ▸**.

| Nastavení | Co dělá |
|---|---|
| **Kompozice** | **Zarovnat hvězdy**: snímky se zarovnají podle hvězd a spojí. **Akumulace** je průměruje; **Vybrat nejlepší pixely** (výchozí) vynechá odlehlé hodnoty (letadla, satelity); **Zmrazit zemi** zarovná jen oblohu, takže obloha i popředí zůstanou ostré (potřebuje oblast oblohy); **Jen zarovnat** jen zapíše zarovnané snímky. **Hvězdné stopy**: bez zarovnání, obloha si ponechá nejjasnější hodnotu každého pixelu. **Stmívání stop**: **Náběh** (stopy začínají slabě, efekt pohybu ze Sequatoru), **Doběh** nebo **Oba konce** (zúžení na obou koncích jako u komety). **Vyplnit mezery mezi snímky**: krátké přestávky intervalu fotoaparátu se vyplní podle změřeného pohybu hvězd, takže stopy jsou souvislé čáry, ne čárkované. |
| **Oblast oblohy** | Kde je obloha. **Celá obloha**: celý snímek je obloha (bez popředí, např. snímky dalekohledem). **Hraniční čára**: táhněte čáru podél horizontu. **Přechod**: čára s plynulým přechodem. **Nepravidelná maska**: oblohu malujte levým tlačítkem myši, mažte pravým; **Velikost štětce** (posuvník nebo kolečko myši). **Rozpoznat oblohu** namaluje první masku podle jasu a hvězd – přibližně, proto ji zkontrolujte a opravte štětcem. Okraj masky je mírně změkčený, jen směrem do oblohy, takže popředí nedostane nic z oblohy (žádné svatozáře podél horizontu). **Ukázat nalezené hvězdy** zakroužkuje hvězdy, které poslední běh našel v zobrazeném snímku. |
| **Sigma clipping** | Jak přísně se odstraňují odlehlé hodnoty (dolní / horní × σ). Obvykle 2–3; nižší odstraní víc, ale nechá víc šumu. Potřebuje aspoň 4 snímky, nejlépe 10 a více. |
| **Vyřazování snímků** | Vynechá snímky zřetelně horší než typický: mraky nebo rosa (slabší hvězdy), málo hvězd, rozmazané nebo protáhlé hvězdy (zaostření, vítr, ťuknutí do stativu). |
| **Převod RAW** | Vyvážení bílé (fotoaparát, průměr snímku, denní světlo), demozaikování (výchozí AHD; DHT nebo AAHD mají při vysokém ISO často méně barevného šumu) a **poloviční velikost** (4× méně pixelů, mnohem rychlejší). **Ignorovat orientaci z EXIF** složí snímky tak, jak je zaznamenal snímač, místo otočení podle značky základního snímku: jen pro sadu se špatnými nebo smíšenými značkami (např. fotoaparát mířil přímo nahoru), a před nakreslením oblasti oblohy. |
| **Omezit dynamický šum** | Najde a odstraní horké pixely i bez tmavých snímků. |
| **Odstranit horké pixely** | Pod seznamem světlých snímků, jen dokud nejsou načtené žádné darky (zapnuto). Nouzové řešení pro snímky bez darků, biasů a flatů: zarovnání snímků udělá z každého horkého pixelu krátkou barevnou čárku. Co vyčnívá na stejném místě ve většině snímků (hvězdy se mezi nimi posouvají), se před skládáním ze všech snímků odstraní; záznam uvede kolik. S darky to potřeba není a nepoužije se. `panocli stack --no-hot-pixels` to vypne. |
| **Omezit zkreslení** | Opraví zkreslení objektivu, které v rozích dlouhých sérií zanechává krátké stopy: **Objektiv**, **Složitá** (ultraširokoúhlé objektivy, refrakce u horizontu) nebo **Automaticky**. |
| **Sloučit 4 pixely** | Sečte 2×2 pixely: jasnější a méně zašuměné, poloviční šířka i výška. |
| **Timelapse** | Složí vždy N po sobě jdoucích snímků do jednoho; vznikne očíslovaná řada snímků s nízkým šumem ve složce vedle výstupu. |

### 8.4 Zobrazení

Obrázek se vždy ukazuje **tak, jak bude v souboru**, a řádek pod tlačítky to
říká. Lineární data (snímek FITS nebo XISF, nebo výsledek ukládaný jako
**Lineární**) by byla černá, proto se zesvětlí: zaškrtávátko **Zesvětlit jen na
obrazovce** to vypíná a zapíná. Soubor se tím nikdy nezmění.

- **Základní snímek**: snímek, ke kterému se ostatní zarovnávají; zde se kreslí
  oblast oblohy. Kliknutím na soubor v seznamu vstupů ho zobrazíte.
- **Výsledek**: výsledek po dodatečném zpracování. Tažením posouváte, kolečkem
  myši zvětšujete, **Přizpůsobit** ukáže celý.
- **Report snímků**: graf všech měření pro každý snímek, vždy vydělených
  mediánem, takže špatný snímek vyčnívá (červeně = vynechaný, modře =
  základní snímek); pod ním řádek pro každý snímek oblohy: nalezené hvězdy,
  velikost hvězd (FWHM), protažení, úroveň oblohy, světlo (jas hvězd proti
  základnímu snímku), chyba zarovnání, zda byl snímek použit a proč ne. Pod
  tabulkou je **protokol zpracování**: každý krok běhu, co udělal (kalibrace,
  oblast oblohy, použité snímky, zkreslení, vyplnění mezer, popředí, dodatečné
  zpracování) a jak dlouho trval. **Kliknutím na snímek** v grafu nebo v
  tabulce ho vyřadíte (nebo znovu zařadíte); potom znovu klikněte na **Start**.

### 8.5 Dodatečné zpracování

Pravý panel má nadpis **Po skládání**: jeho kroky proběhnou v pořadí,
v jakém jsou pod sebou. **Zpracovat stack** je použije; **Uložit jen holé stacky**
uloží jen kalibrovaná složená data, lineárně, pro Siril nebo PixInsight
(s filtry stack každého filtru zvlášť).

Použije se na výsledek hned; **Start** ukládá s tímto nastavením, **Save
result…** uloží znovu.

Po celém běhu se nahoře v pravém panelu objeví **✎ Použít v Dodatečných úpravách** a **⇄ Použít ve skládání panoramat**.

| Nastavení | Co dělá |
|---|---|
| **Extrakce pozadí** | Odečte hladký model pozadí oblohy (přechody od světelného znečištění, Měsíce, vinětace); obloha si ponechá průměrnou úroveň. Pro **Celou oblohu** (deep sky) může být **Model** **RBF**: pružná plocha proložená vzorkovacími čtverci oblohy, která zvládne několik září nebo jasný roh, na což polynom nestačí; **Vzorků na řádek** (čtverce podél delší strany) a **Vyhlazení** určují, jak těsně plocha sleduje pozadí; **Tolerance mřížky** určuje, jak moc smí čtverec vyčnívat, než se počítá za objekt (vyšší ponechá víc), a **Zobrazit vzorky** je vyznačí na výsledku (zelená použito, červená vynecháno). Hvězdy, galaxie, mlhoviny a Mléčná dráha i okolí kolem nich se ze vzorků vynechají samy. Krajinky (ostatní oblasti oblohy) používají **Polynom** zvoleného **Stupně**. **Síla** (také v Dodatečných úpravách) určuje, kolik z nalezeného přechodu se odebere: u velké mlhoviny nebo galaxie přes celý snímek vezme model její část za pozadí a ztmaví ji; nižší síla (např. 50 %) jí víc zachová. **Fisheye: jen uvnitř obrazového kruhu** (pro kruhové rybí oko) měří model jen uvnitř osvětleného obrazového kruhu, který se najde sám, a tmavé okolí nechá, jak je, takže ho černé rohy neohnou. |
| **Kalibrace barev** | **Auto**: pozadí oblohy bude neutrálně šedé a průměrná hvězda bílá. **Ruční**: na výsledku natáhněte **▭ Oblast pozadí** přes prázdnou oblohu a **▭ Bílá reference** přes něco, co má být v průměru bílé (pole hvězd, galaxie, hvězda podobná Slunci); **Teplota** a **Odstín** doladí navíc. Bez oblastí platí jen teplota a odstín. |
| **Snížit barevný šum** | Odstraní barevné tečky a skvrny: vlnková redukce šumu jen na barevných složkách, jas zůstane přesně jako byl. |
| **Světelné znečištění** | **Deep sky**: odstraní hladkou záři. **Nerovnoměrné**: sleduje záři po dlaždicích (kopule světla měst na širokoúhlých snímcích). **Síla** určuje, kolik se odstraní. Nejdřív opravte vinětaci (vinětační snímky), jinak se zhorší. |
| **Zesílit světlo hvězd** | Zvýrazní hvězdy nad pozadím oblohy, aniž by zesílilo jeho šum. |
| **Automatický jas** | Nastaví oblohu na příjemný jas, aniž by se přepálily nejjasnější hvězdy. |
| **Vysoký dynamický rozsah** | Jasné hvězdy a světla stlačí místo přepálení. |
| **Tón** | **křivka sRGB** (jako fotoaparát), **MTF roztažení** (černý bod, střední tóny, bílý bod; automaticky nebo ručně), **Arcsinh roztažení** (faktor roztažení; zachová barvy hvězd), **GHS roztažení** (generalizované hyperbolické: síla, lokální intenzita, bod symetrie) nebo **Lineární** (bez křivky). U Arcsinh a GHS se černý bod (a u GHS bod symetrie) měří na pozadí oblohy, pokud neodškrtnete **Černý bod z pozadí**. |
| **Barevný prostor** | sRGB nebo Adobe RGB pro výstup TIFF a JPEG, s odpovídajícím barevným profilem (ICC) v souboru. |
| **Uložit: Lineární / Roztažené** | **Lineární (ke zpracování)**: do souboru jde světlo tak, jak bylo naměřeno (po extrakci pozadí, kalibraci barev a jasu), pro záložku Dodatečné úpravy, Siril nebo PixInsight; v běžných prohlížečích vypadá tmavě, proto FITS, XISF nebo TIFF. **Roztažené (k prohlížení)**: do souboru jde obrázek tak, jak je zobrazen, připravený k prohlížení a sdílení. Dokud nevyberete, FITS / XISF dostanou lineární data a TIFF / PNG / JPEG roztažený obrázek. Když soubor dostane lineární data, jsou **Vysoký dynamický rozsah**, **Tón** a **Barevný prostor** zašedlé: tvarují jen roztažený soubor. |
| **Použít ve skládání panoramat** | Přidá uložený výsledek do karty Skládání panoramat jako jeden díl panoramatu (viz 8.7). |

### 8.6 Projekty

**Uložit projekt…** zapíše soubor `.stackproj` se seznamy souborů, oblastí
oblohy a všemi nastaveními. **Otevřít projekt…** (nebo `panostitch
noc.stackproj`) ho znovu otevře. Soubory se hledají podle plné cesty, nebo
relativně k souboru projektu, pokud byla složka přesunuta.

### 8.7 Panoramata ze složených dílů

Panorama Mléčné dráhy s nízkým šumem: na každé pozici panoramatu pořiďte
několik snímků (pozice se překrývají), potom:

1. Složte snímky první pozice (Start) a klikněte na **Použít ve skládání panoramat**.
2. Nahraďte snímky oblohy snímky další pozice, dejte výstupu nový název,
   Start, znovu **Použít ve skládání panoramat**; a tak dále.
3. Na kartě Panorama stitcher spojí **Spustit všechny kroky** složené díly.

Každý díl ukládejte jako `.tif`; stejné dodatečné zpracování všech dílů
udrží jejich jas a barvy stejné.

### 8.8 Tipy

- Pořiďte aspoň 10–20 snímků oblohy se stejným nastavením a hned potom
  10–20 tmavých snímků, aniž byste pohnuli fotoaparátem.
- Oblast oblohy nastavte pečlivě: stromy a budovy započtené do oblohy zarovnání
  rozmaže. **Rozpoznat oblohu** je rychlý začátek, ne poslední slovo.
- Po Quick preview se podívejte do Frame report: graf hned ukáže, které
  snímky jsou horší (mraky, vítr, rosa).
- Když záleží na popředí, použijte **Zmrazit zemi**; když ne, **Select best
  pixels**.
- Pro zpracování v jiných programech ukládejte do `.fits` a zapněte **Linear
  (for processing)**.
- Z terminálu skládá bez okna `panocli stack`; `panocli stack --help` vypíše
  jeho volby (viz [Použití bez okna](#15-použití-bez-okna)).

### 8.9 Filtry a úzkopásmové snímky (mono kamery)

Mono kamera snímá barvu přes filtry: L, R, G, B, nebo úzkopásmové Hα, OIII
a SII. Přidejte celou noc jako snímky oblohy (stačí složka):

- **Třídění:** soubory, jejichž hlavička FITS (IMAGETYP) nebo název říká
  *dark*, *flat*, *bias* nebo *flat dark*, se samy přesunou do svých skupin.
- **Filtry:** každý snímek oblohy a flat dostane filtr z hlavičky (FILTER)
  nebo z názvu souboru (…_OIII_…, …FILTER-Ha…). Pod seznamem vstupů ukazuje
  řádek pro každý filtr jeho snímky a které flaty a darky dostane. Filtr
  ručně nastavíte tak, že soubor zvolíte v rozbalovacím seznamu jeho skupiny
  a pak níže **Filtr snímku** (a **… pro ostatních … bez filtru**).
- **Názvy filtrů, které program nezná:** hlavička jako *Ha 7nm* nebo
  *Antlia SII 3nm* se přečte; filtrové kolo, které zapisuje jen svou pozici
  (*FILTER = '1'*), ukáže oranžový řádek pro každou pozici, *FILTER „1“: 42
  snímků*, kde jí jednou zvolíte filtr pro všechny.
- **Kalibrace po filtrech:** řádek každého filtru ukazuje, odkud se berou jeho
  flaty, darky, bias a flat darky, a každá položka je volba: **Auto** (jeho
  vlastní, pořízené přes něj, jinak ty bez filtru), **Vlastní**, **Společné**
  (ty bez filtru), **ty od jiného filtru** (např. jedna sada flatů přes L pro
  všechny filtry), nebo **Žádné**. Fungují tak obě sestavy: flaty pro každý
  filtr, nebo jedna sada pro všechny. Filtr, který zůstane bez flatů nebo
  darků, je oranžově. Darky několika expozic se vyberou podle expozice snímků
  oblohy.
- **Málo snímků jednoho filtru:** filtr jen se 2 nebo 3 snímky se zprůměruje
  (vyřazování odlehlých hodnot potřebuje aspoň 4 snímky), ostatní se skládají
  podle nastavení.

Se dvěma a více filtry **Start** složí každý filtr zvlášť (mono: třetina
paměti a času), stacky navzájem zarovná podle hvězd (na Hα, jinak L), ořízne
na plochu, kterou pokrývají všechny (okraje by jinak ukázaly barevné pruhy),
a spojí je. Jak, nastavuje krok **Spojit filtry** vpravo:

| Ovládací prvek | Co dělá |
|---|---|
| **Paleta** | **SHO** (paleta Hubble: SII červená, Hα zelená, OIII modrá), **HOO** (dva filtry, blízko skutečným barvám), **HSO**, **HOS**, **OHS**; **RGB**, **LRGB** (jas z L), **HaRGB** (Hα přidané do červené), **HaLRGB**. Nabízí se jen palety, které filtry dovolí; paleta, která nesedí, se nahradí takovou, která sedí. |
| **Vyrovnat úrovně filtrů** | SII a OIII bývají několikrát slabší než Hα; každý filtr se upraví tak, aby jeho jasný signál odpovídal. Nalezený činitel je vedle filtru (*auto ×2,40*). |
| **Síla** každého filtru | Navíc k tomu: slabý filtr zesílíte, silný zkrotíte. |
| **Ubrat zelenou** | Silné Hα z SHO padne do zelené; její ubrání změní obrázek ve zlatou a modrou. |
| **Ubrat purpurovou** | Vyčistí purpurové hvězdy SHO. |
| **Pokročilé** | **Kód**: libovolná tři písmena pro červenou, zelenou a modrou (H, O, S, L, R, G, B); **Jas**: z barev, ze stacku L, nebo syntetický (všechny filtry); **Hα do červené**, **Hα do jasu**; **Oříznout na plochu, kterou pokrývají všechny filtry**; **Vlastní směs**: červená, zelená a modrá každá jako vážená směs filtrů. |

Výsledek se mění s každou změnou hned, bez nového skládání. Extrakce pozadí
proběhne na každém filtru před spojením; kalibrace barev je pro úzkopásmové
palety vypnutá (bojovala by s paletou) a pro RGB zapnutá. Kromě barevného
obrázku se uloží i stack každého filtru, mono, zarovnaný a oříznutý stejně
(*název_Ha.fits*, *název_OIII.fits* …). Stacky udělané jinde spojíte na kartě
Dodatečné úpravy ([Spojit kanály](#9-dodatečné-úpravy)).

**Mono data a filtry.** Předvolba **Úzkopásmové / mono (dalekohled)**
nastaví celý snímek jako oblohu, snímky, které se jen posouvají a otáčejí
(normalizované navzájem), extrakci pozadí RBF, bez kalibrace barev,
automatické roztažení a paletu, která sedí filtrům. Jakmile jsou snímky oblohy
mono nebo mají filtry, nastavení, která se nehodí, se skryjí: kalibrace barev,
barevný šum a barevný prostor u jednoho mono filtru (výsledek je šedý),
světelné znečištění, snímek popředí a timelapse (nástroje pro krajinu)
a vyvážení bílé a demozaikování, když snímky nejsou RAW z fotoaparátu.
Skrytím se nic nevypíná a použité nastavení zůstane vidět; **Ukázat vše**
(nahoře v pravém panelu) vrátí vše.

---

## 9. Dodatečné úpravy

Karta **Dodatečné úpravy** provede
poslední kroky se složeným nebo spojeným snímkem, takže na ně nepotřebujete
jiný program: otočení a ořez, roztažení lineárních dat, vyvážení bílé, světla,
křivky, barvy, šum, hvězdy, doostření a uložení v požadované velikosti.

**Jak dostat snímek dovnitř:** **Otevřít…** (Ctrl+O) nebo napište cestu a
stiskněte Enter; tlačítko **✎ Použít v Dodatečných úpravách** na kartě skládání
hvězd; nebo **✎ Dodatečně upravit** ve spojování po uložení panoramy. Soubory FITS
a XISF se berou jako lineární data a začínají automatickým roztažením; JPEG,
TIFF a PNG jako hotové snímky (bez roztažení). Ručně to přepíná **Linear data
(needs stretching)**.

Náhled pracuje s kopií o nejvýše 2000 px, takže na posuvníky reaguje téměř
hned. **Uložit** zpracuje celý snímek na pozadí přesně se stejným nastavením;
hodnoty, které program měří (automatické roztažení, neutrální pozadí), se
převezmou z náhledu, takže uložený soubor vypadá jako náhled.

Kroky běží vždy v tomto pořadí, vlevo shora dolů:

| Oddíl | Co dělá |
|---|---|
| **Otočit a oříznout** | ⟲ ⟳ otočení o 90°, **Zrcadlit** (zrcadlení), **Otočit** o libovolný úhel (jemné u 0°, jako Yaw/Pitch/Roll ve spojování), **Odříznout prázdné rohy** (odříznout prázdné rohy po otočení), ořez z každé strany nebo na tvar (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Fisheye** | Pro kruhové rybí oko. **◯ Najít kruh** najde osvětlený obrazový kruh (tmavé rohy kolem); **✎ Nakreslit kruh**: stiskněte ve středu kruhu a táhněte k jeho okraji. Ukáže ho žlutý obrys. Mimo kruh neplatí žádná maska ani vzhled a extrakce pozadí, kalibrace barev i automatické roztažení měří jen uvnitř, takže je černé rohy nepokazí. **Černá mimo kruh** udělá zbytek černým (šum, záře, okraj objektivu). **Vypnuto** vrátí vše na celý snímek. |
| **Roztažení** (lineární data) | Nejdřív **Extrakce pozadí** a **Kalibrace barev** (obojí volitelné, na lineárních datech), potom metoda roztažení (viz níže). Extrakce pozadí má dva modely: **Polynom**, hladkou plochu pro krajiny, a **RBF**, pružnou plochu vedenou vzorky po celém snímku, která sleduje nerovnoměrný světelný smog; pro snímky, které jsou celé obloha (deep sky nebo fisheye v režimu fisheye). |
| **Vyvážení bílé** | Na lineárním světle, před roztažením. **◎ Vzorek šedé**, potom táhněte obdélník přes něco, co má být neutrální (pozadí oblohy, mrak): podle něj se nastaví násobitele barev. **Neutrální pozadí** udělá tmavší polovinu šedou. **Teplota** a **Odstín** (−100 … 100) opraví nádech od slabého po silný: teplota sleduje barvy světla od 2 000 K (sodíkové lampy, na −100) po 25 000 K (na 100). Zaškrtnutím **K** ji nastavíte v kelvinech: barva světla, na kterou se snímek opraví, např. 3200 K zneutralizuje světlo žárovek a 6500 K nic nemění (volba platí pro všechny karty). Hotové snímky se kvůli tomu vyjmou z křivky sRGB a pak do ní vrátí, takže vyvážení sedí v každém jasu. |
| **Světlo** | **Expozice** (EV), **Kontrast**, **Světla** (kolem 75 %), **Středy** (50 %), **Stíny** (25 %), **Bílé** a **Černé** (krajní body), jako ve fotoeditorech. **Textura** zvýrazní jemné struktury (skála, tráva, zrnitost Mléčné dráhy), nebo je vyhladí; **Čistota** nastaví kontrast větších tvarů ve středních tónech (prachové pásy, mraky); **Odstranit opar** odstraní opar a záři světelného smogu, nebo opar přidá, když ho snížíte. Silné hodnoty slabý opar hodně ztmaví, pak zkontrolujte barvu oblohy. **Textura**, **Čistota** a **Odstranit opar** jsou sbalené pod *Textura, čistota, odstranit opar* (• když se používají). |
| **Křivky** | Jedna křivka pro všechny barvy (**RGB**) a po jedné pro **Červená**, **Zelená**, **Modrá**. Kliknutím přidáte bod, tažením ho posunete, pravým tlačítkem odeberete. Histogram za křivkou je histogram toho, co do ní vstupuje. • označuje změněné křivky. |
| **Barvy** | **Sytost** (0 = černobílé) a **Živost** (mdlé barvy víc než sytré). |
| **Mixér barev** (v sekci Barvy) | **Odstín**, **Sytost** a **Jas** osmi barev, každé zvlášť: červená, oranžová, žlutá, zelená, tyrkysová, modrá, fialová, purpurová; **Vše** ukáže všechny tři pod sebou. Drážka každého posuvníku ukazuje, co z barvy udělá. Sousední barvy do sebe plynule přecházejí, takže na obloze nevznikají hrany. **◎ Vybrat v obrázku** a pak táhněte v obrázku na nějaké barvě nahoru nebo dolů: posouvají se posuvníky barev, které tam jsou. Téměř šedá místa zůstávají beze změny, protože barva tmavé oblohy je většinou jen šum. Se **Sytostí** na 0 určují posuvníky jasu, jak světlá bude která barva v černobílém obrázku. Tmavší a sytější modrá prohloubí denní oblohu, méně sytá oranžová zklidní záři pouličních lamp. |
| **Detaily** | **Redukce šumu** (vyhladí plochá místa, zachová hrany a hvězdy), **Barevný šum**, **Zmenšení hvězd** (menší hvězdy), **Doostřit** (0–5) a jeho poloměr (0,5–10 px). Poloměry jsou v pixelech celého snímku, takže náhled odpovídá uloženému výsledku. |
| **Obloha a popředí** | Vlastní vzhled pro oblohu a pro popředí, navíc ke všemu výše, přes masku (viz níže). **Maska 3**, **4** a **5** přidají vlastní vzhledy tam, kde je namalujete. **✚ Maska** je přidává po jedné (používaná je vidět vždy). |

**Metody roztažení:**

| Metoda | Použití |
|---|---|
| **Vypnuto** | Snímek je už hotový. |
| **křivka sRGB** | Jako fotoaparát: pro lineární data, kterým stačí běžná gama. |
| **MTF, automaticky** | Černý bod těsně pod pozadím oblohy, střední tóny tak, aby pozadí mělo jas **Pozadí** (jako AutoStretch v Sirilu / STF v PixInsightu). **Každá barva zvlášť** (výchozí) měří červenou, zelenou a modrou zvlášť, takže barevný nádech složeného snímku obraz neschová; data se přitom nemění. **Automaticky → ručně** pokračuje ručně od naměřených hodnot. |
| **MTF, ručně** | Černý bod, střední tóny a bílý bod (midtones transfer function). |
| **Arcsinh** | Inverzní hyperbolický sinus: silné roztažení, které zachová barvy hvězd. **Faktor roztažení** 1–10000; hluboké snímky se slabým pozadím potřebují několik tisíc. |
| **Zobecněná hyperbolická (GHS)** | **Roztažení ln(D+1)** (síla), **Lokální intenzita b** (jak úzce se roztažení soustředí kolem bodu symetrie), **Bod symetrie** (kde je roztažení nejsilnější: dejte ho na pozadí oblohy), **Chránit stíny** a **Chránit světla** (pod / nad nimi přímka). |

U Arcsinh a GHS: **Inverzní** použije inverzní křivku (stlačuje místo
roztahování, např. když je roztažení příliš silné); **Zachovat barvy hvězd**
roztahuje jas a zachová barvu každého pixelu (vypnuto: každá barva zvlášť,
sytější obloha, bledší hvězdy); **Body z pozadí** nastaví černý
bod těsně pod pozadí nejtmavší barvy a u GHS bod symetrie na pozadí.

**Pohled** (nad náhledem) mění jen zobrazení náhledu, nikdy uložený snímek,
jako režimy zobrazení v Sirilu: **Lineární (jak je uloženo)**, **Logaritmus**,
**Odmocnina**, **Druhá mocnina**, **Asinh**, **AutoStretch**, **Histogram
equalisation**. Hodí se k nahlédnutí do stínů nebo kontrole pozadí, aniž byste
cokoli měnili. Dokud není zvoleno Linear, svítí „view only". Když v Nočním režimu soubor dostane lineární data (**Lineární (ke zpracování)** a FITS, XISF nebo TIFF), řekne to oranžový řádek pod stavem: soubor dostane jen otočení a ořez, pozadí, kalibraci barev a vyvážení bílé, náhled přitom ukazuje hotový vzhled.

**◐ Porovnat** (podržte ho, nebo podržte B) ukáže výchozí bod: otočeno,
oříznuto a roztaženo, nic víc.

**Uložit** (vpravo dole, stále vidět): název souboru (lze napsat i celou cestu),
typ a **Složka…**, jedna věta o tom, co bude v souboru, s velikostí v pixelech,
**⬇ Uložit** a **Uložit jako…**. Když se obrázek od uložení změnil, objeví se tam
*od uložení změněno*. Nad tím je **Velikost souboru**: **Velikost** (plná
velikost, nebo delší strana např. 2048 px pro fóra), **Kvalita JPEG** a údaje
fotoaparátu. Kolik paměti uložení potřebuje, ukáže myš podržená nad **⬇
Uložit**; když jí není dost, řekne to oranžový řádek. FITS / XISF dostanou
hotový (roztažený) snímek jako 32bitová desetinná čísla.

**Ponechat nastavení pro další obrázek** (vlevo) dá několika snímkům stejný
vzhled, např. dílům panoramy.

| Klávesa | Akce |
|---|---|
| Ctrl+O | Otevřít snímek |
| Ctrl+S | Uložit (do zobrazeného souboru) |
| Ctrl+Shift+S | Uložit jako… |
| F | Celý náhled do okna |
| B (držet) | Porovnat s výchozím bodem |
| Ctrl+Z, Ctrl+Y | Zpět, znovu |

**Obloha a popředí** (obloha a popředí; na začátku zavřené): krajina pod
hvězdami často potřebuje obě části upravit jinak, např. méně šumu a menší
hvězdy na obloze, světlejší a teplejší popředí. Maska funguje jako maska vrstvy
v GIMPu nebo Photoshopu: každé místo může být cokoli od popředí (0) přes šedou
(oba vzhledy smíchané) po oblohu (1). Namalujte ji pomocí **✎ Malovat** (levé
tlačítko = k obloze, pravé = k popředí, kolečko myši = velikost štětce) nebo ji
nechte najít **◎ Rozpoznat oblohu** (obloha nahoře; opravte ji štětcem; pro
kruhové rybí oko **◯ Kruh fisheye**, kapitola 10); **Celá obloha**,
**Invertovat** a **Vymazat** začnou znovu. Štětec má **velikost**, **měkkost**
(jaká část poloměru slábne: 0 = tvrdý okraj, 100 = měkký už od středu; vnitřní
kruh obrysu ukazuje tvrdé jádro) a **sílu** (jak daleko jeden tah masku posune:
při 50 % udělá tah z popředí napůl oblohu; opakované přejetí v jednom tahu se
nesčítá, nový tah ano). Měkkými, slabými tahy prolnete vzhledy tam, kde obloha
a krajina přecházejí pozvolna, např. záře nad obzorem. Pak zvolte **Obloha**
nebo **Popředí** a nastavte jejich světla, teplotu, barvy a detail. **Ukázat
masku** obarví oblohu modře, popředí oranžově a šedé mezi nimi (při malování
vždy). Maska leží na samotném
snímku, takže při otočení nebo ořezu zůstane na místě. Uložený soubor dostane
stejné úpravy; • za názvem oddílu ukazuje, že se používají.

**Masky 3, 4 a 5** (ve stejné sekci, vedle Oblohy a Popředí) jsou zprvu prázdné a nepokrývají nic, dokud je nenamalujete. **✚ Maska** je přidává po jedné (používaná je vidět vždy). Každá má vlastní vzhled, který platí navíc ke vzhledům celého snímku, oblohy a popředí, jen tam, kde je namalovaná: např. pro opravu špatného přechodu u obzoru nebo zesvětlení jednoho stromu. Masku vyberte u **Upravit:**, namalujte ji stejným štětcem (levé tlačítko = kde platí její vzhled, pravé = gumovat) a nastavte její vzhled; **Vyplnit** pokryje celý snímek, **Vymazat** ji vyprázdní. **Ukázat masku** obarví masku 3 purpurově, masku 4 zeleně a masku 5 červeně. V režimu fisheye neplatí mimo kruh žádná maska.

**↶** (zpět) a **↷** (znovu) (Ctrl+Z, Ctrl+Y nebo Ctrl+Shift+Z) vracejí a
opakují změny; tažení posuvníku nebo tah štětcem je jeden krok a popisek
tlačítka říká, co vrátí.

**✂ Ořez** ořízne přímo v obraze: ukáže se celý snímek s rámečkem; tažením
nakreslíte nový rámeček, tažením za hrany nebo rohy ho upravíte, tažením
uvnitř ho posunete. **✂ Ořez: hotovo** ukáže výsledek. Tlačítka tvarů a
posuvníky ořezu v **Otočit a oříznout** nastavují tentýž rámeček.

**Předvolby** (nahoře, pod snímkem): napište název a **Uložit** uloží současný
vzhled: roztažení, vyvážení bílé, světla, křivky, barvy, detail a vzhled oblohy
a popředí, ale ne otočení, ořez a velikost exportu (ty patří k jednomu
snímku). **Předvolba** použije uložený vzhled na otevřený snímek (Ctrl+Z ho
vrátí); **Smazat** smaže předvolbu s napsaným názvem. Předvolby jsou ve složce
nastavení (`presets`).

**Redukce šumu** pracuje s vlnkami: obrázek se rozloží na vrstvy jemných až
hrubých detailů a v každé se zmenší drobné kmitání, které tvoří šum, zatímco
hvězdy, hrany a struktura zůstanou. Šum se měří oblast po oblasti, takže to
funguje na lineárních i roztažených obrázcích. **Redukce šumu** upravuje jas,
**Barevný šum** jen barvu (jas zůstane přesně jako byl).

**Lineární uložení.** Když je obrázek lineární (je zvolené roztažení), volba
**Lineární (ke zpracování)** pod názvem souboru uloží jen lineární kroky:
otočení a ořez, extrakci pozadí, kalibraci barev a vyvážení bílé, pro další
zpracování jinde. **Roztažené (k prohlížení)** uloží vše, jak je zobrazeno.

**Spojit kanály** (režim Noc, nahoře vlevo) spojí mono stacky několika
filtrů udělané zde nebo v jiném programu (FITS, XISF, TIFF): **Přidat
stacky…**, zkontrolujte filtr každého (načte se z hlavičky nebo z názvu),
pak **◐ Spojit**. Zarovnají se podle hvězd, oříznou na společnou plochu
a barevný obrázek se otevře jako lineární data, takže na něm fungují všechny
kroky níže. Paleta, síly a Pokročilé jsou stejné jako na kartě Skládání
hvězd ([8.9](#89-filtry-a-úzkopásmové-snímky-mono-kamery)); změna obrázek
znovu spojí a ostatní úpravy zachová.

---

## 10. Timelapse

Karta **Timelapse** dělá ze série snímků
video: krajinu pod noční oblohou fotografovanou ze stativu, kde se obloha
otáčí nad nehybným popředím. Pomalý zoom nebo posun přes snímek, jako by
fotoaparát jel na slideru, dodá pohyb kamery.

**Projekty:** **⬇ Uložit projekt…** uloží snímky, vzhledy, masku (i kruh
fisheye) a všechna nastavení videa do souboru `.tlproj`;
**⇪ Otevřít projekt…** (Ctrl+O) vše vrátí, i když se složka mezitím
přesunula. Ctrl+S uloží rovnou do otevřeného projektu. „Start from the
Post-processing tab's look“ se ukládá jen jako přepínač: použije obrázek,
který je právě otevřený v Dodatečných úpravách.

**Snímky:** přidejte soubory nebo složku; přehrávají se v pořadí názvů
souborů (číslování fotoaparátu). Kliknutím se snímek zobrazí uprostřed;
◀ ▶ listují. U snímků RAW volba **RAW přes** určuje, jak se načtou:
**vestavěný** (výchozí) je rychlý a zachází se všemi snímky stejně;
**rawtherapee** použije úpravy uložené v souborech `.pp3` programu
RawTherapee vedle snímků, ale trvá několik sekund na snímek (asi desetkrát
déle); **auto** použije RawTherapee jen u snímků, které soubor `.pp3` mají.
Karta ukazuje, kolik snímků ho má. RawTherapee zapisuje `.pp3` ke každé
fotce otevřené v jeho prohlížeči souborů, takže soubor neznamená, že fotka
byla upravena.

**Snímek a Náhled videa** (nad obrázkem): **Snímek** ukazuje vybraný snímek, pro
vzhled, masku a vyčištění. **Náhled videa** ukazuje video tak, jak bude
vypadat: tvar, pohyb kamery, odstranění blikání a vzhled (bez vyčištění).
**▶ Přehrát** (mezerník) ho přehraje. Snímky se nejdřív jednou zmenšené načtou
na pozadí: asi 45 sekund pro 300 snímků RAW (24 MP) na stolním PC. Potom jsou
změny vzhledu, odstranění blikání i pohybu kamery vidět hned.

**Odříznutí konců a vynechání snímků** (pod obrázkem): pruh ukazuje všechny
snímky série; kliknutím nebo tažením na některý přejdete. **⇤ Začátek zde** a
**Konec zde ⇥** vynechají všechno před vybraným snímkem nebo za ním, např. vás
při nastavování fotoaparátu. **Vynechat** vyřadí jeden snímek, např. s lampou,
a **Použít všechny** je všechny vrátí. Vynechané snímky jsou v seznamu
přeškrtnuté a v pruhu stínované; jejich soubory se nemění a projekt si je
pamatuje. Tenká čára v pruhu je jas snímků, jak byly vyfoceny, silná po
odstranění blikání, takže vidíte, co dělá.

| Klávesa | |
|---|---|
| Mezerník | Přehrát nebo pozastavit |
| ← → | Předchozí, další snímek |
| Home, End | První, poslední snímek |
| I, O | Začátek zde, konec zde |
| X | Tento snímek vynechat, nebo ho vrátit |
| F | Celý snímek v okně |

**Look (vzhled):** stejné posuvníky světla a barev jako v Dodatečných úpravách
(expozice, kontrast, světla, střední tóny, stíny, bílé, černé, teplota,
odstín, sytost, živost, mixér barev), zvlášť pro **Celý snímek**, **Obloha**
(oblohu) a **Popředí**. Obloha a popředí se přidávají k vzhledu
celého snímku, jen ve své části masky; • označuje změněné části. Vybraný
snímek ukazuje vzhled (**Ukázat vzhled**; vypnuto = snímek tak, jak je).
Odstranění blikání a pohyb kamery ukáže **Náhled videa**. **Maska 3**, **4** a **5** přidají vlastní vzhledy tam, kde je namalujete (zprvu prázdné), např. pro opravu přechodu u obzoru; **Ukázat masku** je obarví purpurově, zeleně a červeně. **✚ Maska** je přidává po jedné (používaná je vidět vždy).

**Maska:** jako v Dodatečných úpravách (kapitola 9): **✎ Malovat**,
**◎ Rozpoznat oblohu**, **Celá obloha**, **Invertovat**, **Vymazat**, velikost,
měkkost a síla štětce, **Ukázat masku**. Jedna maska platí pro všechny snímky, protože na stativu se
popředí nehýbe.

Pro celooblohový timelapse s kruhovým rybím okem namířeným nahoru najde
**◯ Kruh fisheye** osvětlený obrazový kruh a oblohou udělá kotouč uprostřed;
prstenec kolem (obzor, stromy, světla) je popředí. **Kruh oblohy** nastaví,
kolik poloměru kruhu je obloha, a **Okraj kruhu** (% jeho poloměru) udělá
z hranice radiální přechod. Zbytek opravte štětcem, např. dalekohled nebo
člověka, který zasahuje do oblohy.

**Video:**

| Nastavení | Co dělá |
|---|---|
| **Odstranění blikání** | Vyrovná skoky jasu i barvy mezi snímky (kroky expozice, měnící se světlo, vyvážení bílé fotoaparátu). **Mírné** porovná každý snímek se sousedy (**Vyhlazení**, ve snímcích); **Silné** jich použije třikrát víc. Pomalé změny, jako soumrak, zůstanou. **I barvy** vyrovná každou barvu zvlášť; **Po oblastech** to dělá na hrubé mřížce přes snímek, takže změny ve velkém měřítku v jedné části (světelné znečištění, projíždějící světlo, svítání na jedné straně) se vyrovnají tam, kde vznikly. Obojí funguje pro běžné objektivy i rybí oko. Měření přečte každý snímek ještě jednou. |
| **Začít od vzhledu z karty Dodatečné úpravy** | Každý snímek nejdřív dostane nastavení snímku otevřeného v Dodatečných úpravách (roztažení, vyvážení bílé, světla, křivky, barvy, detail; ne jeho otočení a ořez), potom vzhled nastavený zde. Hodnoty měřené automatickým roztažením se vezmou z prvního snímku a platí pro všechny, takže video nebliká. |
| **Posun jako na slideru** | Jako by fotoaparát jel na motorizovaném slideru: video ukazuje část snímku o tolik procent menší (až 20 %) a posouvá ji přes snímek, **Zleva doprava**, **Zprava doleva**, **Nahoru** nebo **Dolů**. Posun je plynulý, ne po celých pixelech. |
| **Pomalý zoom** | Pomalé přiblížení během celého videa; lze kombinovat s posunem. |
| **Plynulý rozjezd a dojezd** | Posun i zoom se na začátku rozjedou a na konci zpomalí; vypnuto: stále stejnou rychlostí. Náhled ukáže obrys začátku (jasný) a konce (slabý) videa. |

**Vyčištění** (pod Video, v režimu Noc): každý snímek se porovná se sousedními,
snímky proto musí jít za sebou v pravidelných rozestupech.

| Nastavení | Co dělá |
|---|---|
| **Odstranit horké pixely** | Jasné body na stejném místě v každém snímku. Hvězdy se pohybují, takže zůstanou. |
| **Odstranit satelity, letadla a meteory** | Co je na obloze jasné jen v jednom snímku, nahradí se ze snímků před ním a za ním, zarovnaných podle hvězd. Stopy, které jsou v dalším snímku na stejném místě, mohou zůstat. Odstraní i meteory: chcete-li je zachovat, nezapínejte. |
| **Vyhladit oblohu** | Zprůměruje oblohu ze 3–9 snímků zarovnaných podle hvězd: méně šumu, méně blikání hvězd. |
| **Vyhladit popředí** | Zprůměruje nehybné popředí ze 3–9 snímků: méně šumu. |

**Ukázat na vybraném snímku** načte sousední snímky a za několik sekund ukáže
výsledek; pro porovnání zrušte zaškrtnutí. Obloha a popředí se berou z masky;
bez ní se najdou samy. S vyčištěním trvá výroba videa déle.

**Výstup:**

| Nastavení | Co dělá |
|---|---|
| **Formát** | **MP4** (H.264) a **WebM** (VP9) vyrábí ffmpeg. Nainstalujte ho (ffmpeg.org; Windows: `winget install ffmpeg`; Linux: správce balíčků; macOS: Homebrew) nebo ho dejte vedle programu; karta ukáže, kde ho našla. **Animovaný GIF** a **Číslované obrázky** (číslované snímky TIFF nebo PNG 16 bitů, JPEG) nic dalšího nepotřebují. GIFy hvězdných polí jsou velké (asi 1 MB na snímek při 720p; MP4 je 5–10× menší), hodí se tedy na krátké ukázky. |
| **Snímková frekvence** | 12–60 snímků za sekundu. |
| **Rozlišení** | Jako snímky, 4K, 1440p, 1080p nebo 720p; nikdy se nezvětšuje. Do 1080p se snímky RAW čtou v poloviční velikosti, což je rychlejší a stále dost ostré. |
| **Tvar** | Tvar videa; snímek se na něj ořízne a náhled ukáže obrys ořezu. **Jako snímky** (bez ořezu), **16:9**, **3:2** a **4:3** (řídí se orientací snímků), **1:1 čtverec** (celý kruh celooblohového fisheye) nebo **9:16 na výšku** (telefony). V 1080p: 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 a 1080 × 1920. S kruhem fisheye karta upozorní, když tvar odřízne část oblohy. U snímků z kruhového rybího oka se tvar sám nastaví na 1:1, dokud si nějaký nevyberete. |
| **Kvalita** | Pro MP4, WebM a snímky JPEG: vyšší = lepší obraz, větší soubor. |
| **Přehrát dopředu, pak zpět** | Na konci snímky ještě jednou pozpátku, takže video plynule navazuje ve smyčce. |
| **Podržet poslední snímek** | Nechá poslední snímek pár sekund stát. |

Pod nastavením: kolik je snímků, jak dlouho video poběží a jeho velikost v
pixelech. **▶ Vytvořit video** zůstává vidět vpravo dole. Pracuje na pozadí, nejvýš po osmi snímcích
(po méně, když chybí paměť), s
ukazatelem průběhu (uplynulý a zbývající čas) a **✖ Zrušit** (nic se
neponechá). Potom zpráva ukáže snímky, velikost, snímkovou frekvenci a délku
videa, jak dlouho to trvalo a soubor s jeho velikostí, případně co se
nepovedlo. Například z 69 snímků RAW (24 MP) vzniklo video MP4 1080p s
odstraněním blikání asi za půl minuty na stolním PC.

---

## 11. Soubory RAW

Podporováno: **Canon CR2 a CR3, Nikon NEF a NRW, Sony ARW a SRF, DNG, Fuji RAF,
Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW** a další. Přesná podpora
fotoaparátů závisí na dekodéru; vestavěný zná většinu fotoaparátů posledních
dvou desetiletí, LibRaw (je-li nainstalované) asi 1250 fotoaparátů.

**RAW přes** volí dekodér:

| Volba | Dekodér | Charakter |
|---|---|---|
| **auto** | první, který uspěje, v pořadí níže; má-li snímek soubor `.pp3`, nejdřív RawTherapee | doporučeno |
| **vestavěný** | vlastní dekodér programu | vždy k dispozici, rychlý; neutrální převod s barvami a vyvážením bílé fotoaparátu, bez automatického zesvětlení, takže všechny snímky mají stejnou expozici |
| **libraw** | `dcraw_emu` (LibRaw) | podobný vestavěnému; pro fotoaparáty, které vestavěný dekodér nezná |
| **rawtherapee** | `rawtherapee-cli` | **použije vaše úpravy z RawTherapee** uložené v `snimek.NEF.pp3`; jinak výchozí vzhled RawTherapee |
| **darktable** | `darktable-cli` | výchozí převod darktable (včetně korekce objektivu, kde je dostupná); nejpomalejší |
| **dcraw** | `dcraw` | záloha; neumí CR3 |

Vždy je k dispozici jen built-in; ostatní se objeví, pokud je daný program
nainstalovaný v počítači. Skládání hvězd potřebuje lineární data, proto
používá jen built-in, libraw nebo dcraw.

Vnější dekodéry zapisují 16bitový obraz do dočasné složky, která se potom
smaže. Vedle vašich fotografií se nic nezapisuje.

**Tip:** pro jednotné barvy v celé panoramě použijte pro všechny snímky stejné
úpravy (stejný profil `.pp3`), nebo použijte **vestavěný** a barvy opravte až
nakonec.

---

## 12. Soubory FITS (astronomie)

Soubory s příponou **`.fits`, `.fit` nebo `.fts`** se čtou přímo, bez dalšího
softwaru. Podporováno:

| Obsah | Příklady | Jak se čte |
|---|---|---|
| **8-, 16-, 32- a 64bitová celá čísla, 32- a 64bitová desetinná čísla** | záznamy z kamer, výsledky skládání | převede se na 0…1 (16 bitů bez znaménka: 0…65535) |
| **Barevné (3 roviny)** | složené výsledky ze Sirilu, PixInsightu, DSS | jako RGB |
| **Černobílé** | černobílé kamery, jednotlivé filtry | jako šedá |
| **Surová data barevné kamery (Bayer)** | snímky ze ZWO, ToupTek, QHY… s hlavičkou `BAYERPAT` (RGGB, BGGR, GRBG, GBRG) | rozloží se na barvy (debayer); s **poloviční velikost** jeden barevný pixel na buňku 2×2 (rychlé, čisté), jinak interpolace v plné velikosti |
| **Pořadí řádků** | `ROWORDER` = `TOP-DOWN` nebo `BOTTOM-UP` (výchozí ve FITS) | snímek se zobrazí správně otočený |

Nepodporováno: **dlaždicově komprimované soubory (`.fz`)**. Nejdřív je
rozbalte, např. programem `funpack`. Další části souboru (tabulky, profily ICC)
se ignorují; použije se první obrázek.

**Poznámky k mozaikám hlubokého vesmíru:**

- Použijte předvolbu **deep-sky mozaika**. Dlaždice z dalekohledu se jen
  posouvají a otáčejí (rotace pole), což přesně popisuje model *similarity*.
- Nejlépe se spojují **složené a kalibrované dlaždice**. Jednotlivé krátké
  snímky mají málo viditelných hvězd a hodně šumu.
- Surová data barevné kamery nemají vyvážení bílé, takže vypadají zeleně;
  roztažení histogramu vyvážení barev nemění.
- Uložte jako **FITS**, pokud chcete pokračovat ve zpracování (odstranění
  gradientu, kalibrace barev, finální roztažení) v Sirilu nebo PixInsightu.
  Výstup FITS zachovává lineární hodnoty.

**Barevná maska.** Snímky barevných astrokamer se debayerují podle vzoru,
který uvádí jejich hlavička (BAYERPAT). Ve Skládání hvězd ho nastaví ručně
**Převod RAW** (Pokročilé) → **Barevná maska (FITS / XISF)**: **Ze souboru**,
vzor (RGGB, BGGR, GRBG, GBRG) pro soubory bez něj, nebo **Mono (bez
debayeru)** pro mono kameru, jejíž soubory vzor uvádějí. **Poloviční
velikost** debayeruje jako superpixely: jeden barevný pixel na 2×2, bez
interpolace. Mono obrázky se ve FITS a XISF ukládají jako jedna rovina.

---

## 13. Ukládání

Klikněte na **Uložit panorama…** a zvolte název souboru. Typ souboru se
řídí příponou:

| Přípona | Výsledek |
|---|---|
| `.tif` / `.tiff` | 16 bitů na kanál, nejlepší pro další úpravy; uloží se **tak, jak to vidíte** (s expozicí a roztažením) |
| `.png` | 16 bitů na kanál; tak, jak to vidíte |
| `.jpg` | 8 bitů na kanál, menší soubor; tak, jak to vidíte |
| `.fits` / `.fit` / `.fts` | 32bitová desetinná čísla, tři barevné roviny; **lineárně** (expozice a jasové faktory se uplatní, ale **bez roztažení** a bez ořezu), pro astronomický software |

**Formát** (nad **Výstupní velikostí**) volí typ. **automaticky** se řídí
fotkami a ukazuje, co zvolí: JPEG, když jsou všechny fotky JPEG (mobily), FITS
nebo XISF, když jsou takové všechny snímky, jinak 16bitový TIFF. Dialog
ukládání nabízí stejné typy (ve Windows pod *Uložit jako typ*); název napsaný
bez typu dostane ten zvolený.

**Výstupní velikost** (nad tlačítkem pro uložení) určuje velikost uložené panoramy
v % plného rozlišení fotoaparátu; řádek pod ním ukazuje velikost v pixelech
(po náhledu). Tlačítka ¼, ½ a full jsou rychlá volba (**2× výstupní velikost** je v kroku 4 pod **Pokročilé**). 100 % zachová
všechen detail; soubory RAW načtené s **poloviční velikost** se při ukládání načtou
znovu v plné velikosti, takže to trvá déle a potřebuje víc paměti. 50 % nebo
25 % dají rychle menší soubor, nad 100 % se zvětšuje (bez nového detailu). Pod 100 % je každý pixel panoramy průměrem pixelů snímku, které pokrývá, takže menší panorama má i méně šumu, není jen menší. Mercator nebo válcové zobrazení ale oblohu směrem nahoru zvětšuje: vysoko jsou snímky i při 25–50 % ve své velikosti nebo větší, takže tam obloha hladší nebude.

Když by se části panoramatu zvětšily nad pixely fotoaparátu (více než 1,25×,
ve více než 2 % plochy), oranžový řádek ⚠ pod velikostí řekne o kolik: tam
měkčí a se zrnem a větší soubor bez dalších detailů. Pomůže menší velikost;
u panoramatu až k zenitu zvětšuje projekce stereografická nebo fisheye vrchol
oblohy mnohem méně než Mercatorova, válcová nebo sférická.

Pod velikostí je odhad, kolik paměti uložení potřebuje a jak velký může být
soubor, vedle volného místa. Když se nevejde, zbarví se oranžově (⚠); po
najetí myší ukáže, co dělat. Uložení pak odmítne se stejnou radou, místo aby
zaplnilo paměť a celý počítač přestal reagovat. Načítání se při téměř plné
paměti zastaví dřív a ohlásí to.

Velká panorama, která se do paměti nevejde najednou, se vykreslí po pásech
řádků; stavový řádek pak pásy počítá. Celé se drží jen hotové panorama, a to
ve formátu souboru (3 bajty na pixel pro JPEG, 6 pro 16bitový TIFF a PNG), a
snímky znovu načtené v plné velikosti se drží v poloviční přesnosti. 16bitový
TIFF o 20 000 × 8 000 px tak potřebuje asi 1 GB plus jeden pás a snímky, kde
dřív potřeboval asi 8 GB. Při prolínání **Smart** se každý pás vykreslí s
přesahem, takže na sebe pásy navazují bez viditelného schodu. Uložení nikdy
nepoužije víc než 85 % paměti.

Panoramy širší nebo vyšší než 60 000 px se odmítnou. Téměř vždy to znamená, že
je některá dvojice spárovaná špatně nebo že projekce není vhodná; zkuste
cylindrical nebo spherical.

Během práce ukazuje stavový řádek uplynulý čas. Po uložení shrne vše krátký
**přehled** pod tlačítkem Save: kolik fotek je v panoramě (a kolik se
nespárovalo), čas spojování (načtení, párování a náhledy od přidání první
fotky), čas ukládání, velikost v pixelech a soubor s jeho velikostí, nebo
chyba, pokud se uložení nepovedlo. × ho zavře.

**Lineární, nebo roztažené.** Nad **Uložit panorama…** volba **Lineární (ke
zpracování)** uloží panorama bez roztažení (s expozicí a faktory jasu), pro
astronomický software, a **Roztažené (k prohlížení)** tak, jak je zobrazeno.
Dokud nevyberete, FITS a XISF jsou lineární a TIFF, PNG a JPEG roztažené.
Lineární data potřebují hodně úrovní: ukládejte je jako FITS, XISF nebo TIFF,
ne JPEG nebo PNG. U JPEG a PNG se volba nezobrazuje: ukládají se vždy tak, jak je vidíte.

**Co vidíte a co se uloží.** Lineární soubor obsahuje světlo tak, jak bylo
naměřeno: vhodné k dalšímu zpracování, ale v běžných prohlížečích skoro černé.
Aby obrazovka neklamala:

- **Pohled: Jak se uloží** (výchozí v Panoramě; Skládání hvězd ho ukazuje vždy) ukazuje to, co bude v
  souboru. Lineární soubor se ukazuje zesvětlený jen pro obrazovku; soubor
  zůstane lineární.
- Řádek pod obrazem říká, co bude v souboru: roztažený obraz, nebo lineární
  data.
- Ostatní položky **Pohled** (režimy zobrazení ze Sirilu) mění jen obrazovku. Dokud
  je některá zvolená, zůstává vedle ní oranžová poznámka **jen pohled**.
- Když soubor dostane lineární data, je zašedlé to, co by v něm nebylo:
  **5 · Roztažení** v Panoramě, **Vysoký dynamický rozsah**, **Tón** a **Barevný prostor** ve Skládání hvězd. Dokončení
  místo toho ukáže oranžový řádek, protože jeho náhled ukazuje hotový vzhled.
- Chcete-li uložit obraz tak, jak ho vidíte, zvolte **Roztažené (k prohlížení)**.

**Barevný profil a údaje fotoaparátu.** Soubory TIFF, PNG a JPEG nesou
barevný profil (ICC), takže je editory a prohlížeče jako darktable, GIMP nebo
Lightroom zobrazí se správnými barvami. Obrázek zachová barevný prostor toho,
z čeho vznikl: stack v Adobe RGB zůstane Adobe RGB (viz 8), fotka z telefonu
v Display P3 zůstane Display P3. Fotky RAW a fotky bez profilu dají sRGB,
lineární data z fotek FITS nebo XISF lineární sRGB (po roztažení sRGB);
panorama z fotek s různými profily je sRGB. Obrázky nesou i údaje fotoaparátu
(EXIF) z referenční fotky: fotoaparát, objektiv, expoziční čas, clonu, ISO,
ohniskovou vzdálenost, datum a čas; panorama je označené jako nepootočené
a vytvořené programem PanoStitch. Postprocessing zachová barevný prostor
i údaje fotoaparátu ze souboru, který otevřel. Stacky nesou jen profil. FITS
a XISF mají svá vlastní astronomická klíčová slova.

Zrušte zaškrtnutí **Údaje fotoaparátu (EXIF)** nad tlačítkem Uložit (Panorama
a Dodatečné úpravy), chcete-li ukládat bez nich. **Poloha GPS**, kterou
fotoaparát nebo telefon zaznamenal, se přidá jen se zaškrtnutím vlastního
políčka, aby sdílený obrázek neprozradil místo. Obě volby se pamatují.

---

## 14. Řešení problémů

| Problém | Co zkusit |
|---|---|
| **Okno se neobjeví** | Na Windows se objeví zpráva s důvodem; na Linuxu a macOS spusťte program z terminálu a přečtěte si chybu tam. Okno potřebuje OpenGL 2.0 nebo novější: aktualizujte grafický ovladač (na starých PC ten od výrobce grafického čipu). |
| **Program se nečekaně zavřel** | Při dalším spuštění to oznámí stavový řádek. Podrobnosti jsou v `crash.log` ve složce nastavení (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`); přiložte ho prosím k hlášení problému. |
| **Ovládací prvky jsou na okraji useknuté** | Rozšiřte boční panel tažením jeho okraje. |
| **„Busy – wait…“** | Krok ještě běží; počkejte, až se stavový řádek změní. |
| **Snímek se při načítání přeskočí** | Stavový řádek uvede soubor a důvod. U RAW zkuste jiný převodník v **RAW přes**. Soubory FITS `.fz` nejdřív rozbalte. |
| **Panorama je skoro černá** | Fotografie: klikněte na **Automatická expozice** nebo zvyšte **Expozice (EV)** (noční záběry často potřebují +1,5 až +4), nebo snímky upravte v RawTherapee (jejich soubory `.pp3` se pak použijí). FITS a jiná lineární data: klikněte na **Automatické roztažení**. |
| **Snímky FITS jsou po načtení černé nebo bílé** | Automatické roztažení při načtení vychází ze všech snímků FITS; jeden silně pře- nebo podexponovaný snímek ho může rozhodit. Takové snímky odstraňte a klikněte na **Automatické roztažení** (nebo na **Vynulovat roztažení** a nastavte ho ručně). |
| **Snímky FITS jsou zelené** | Surová data barevných kamer nemají vyvážení bílé. Nejdřív je složte a barevně zkalibrujte, nebo barvy výsledku upravte v astronomickém softwaru. |
| **Málo žlutých bodů** | Snižte **Práh rohů**; zvyšte **Max. počet bodů**; zvyšte **Velikost pro detekci**. |
| **Body hlavně na trávě, obloze nebo šumu** | Zvyšte **Odšumění** na 2–3. |
| **Snímky označené `NEPROPOJENÝ`** | Prohlédněte si je: opravdu se překrývají s jiným snímkem? Fotky z ruky (mobil): zvolte předvolbu **z ruky / mobil / interiér** a znovu **Spárovat**. Zvyšte **Poměrový test** (0,85–0,9) a **Max. vzdálenost** (0,4), snižte **Min. inlierů**, zvyšte **Odšumění** a znovu klikněte na **Spárovat**. Pokud to nepomůže, zapněte **ukázat nepropojené snímky** a umístěte je pomocí **Ctrl + tažení**. |
| **Díra v zenitu nebo snímky jen s oblohou nepropojené** | Použijte soubory RAW (je potřeba jejich ohnisková vzdálenost a čas pořízení), nechte **všechny páry** a znovu **Spárovat**: snímky jen s oblohou se pak spárují podle hvězd. Každý snímek oblohy potřebuje pár desítek hvězd a dobrý překryv se sousedy. |
| **Řady mířící dolů (nebo nadir) nepropojené** | Země fotografovaná zblízka se posune při sebemenším pohybu fotoaparátu (paralaxa) a tráva v noci je tmavá a hlavně šum. Vynechané fotky se samy zkusí ještě jednou podle slabých detailů v tmavých místech. Pokud některé stejně zůstanou stranou, foťte řady se zemí z panoramatické hlavy, která se otáčí kolem objektivu, nebo nadir dodatečně zakryjte. |
| **Mraky, voda nebo jiné pohyblivé věci** | Mezi snímky se mění, takže je nelze spolehlivě spárovat (snímky jen s mraky obvykle zůstanou nepropojené). Takové části foťte rychle po sobě, nebo je umístěte ručně. |
| **Použila se špatná dvojice** (čáry všemi směry, snímky na špatném místě) | Vyberte ji v nabídce **Pár** a klikněte na **Zahodit pár**. Se zapnutým **zpřesnit** se většina takových dvojic vyřadí automaticky. |
| **Duchové (zdvojené předměty)** | Nechte zapnuté **zpřesnit** a použijte **Blend → smart** (výchozí). Zbývající problémy pocházejí z věcí, které se mezi snímky změnily (např. svítilna rozsvícená jen na jednom snímku), nebo z **paralaxy**: blízké předměty se vůči pozadí posunou, když se fotoaparát neotáčí kolem objektivu (tzv. nodálního bodu). |
| **Viditelné jasové skoky** | **◌ Vinětace** (pruhy na čisté obloze) nebo **Vyrovnat**, potom jednotlivé snímky dolaďte pomocí **Jas (výběr)**. Fleky různé barvy: **Vyrovnat** (vyrovná i barvu). |
| **Šev, kde je jedna fotka na jedné straně jasnější** | **◌ Vinětace** se zapnutými **Přechody v každé fotce**: obloha během focení zjasněla (světla města, svítání, Měsíc), nebo odlesk. |
| **Prohnutý horizont** | Upravte **Sklon** (a **Naklonění**, je-li šikmý). |
| **Silně roztažený horní nebo dolní okraj** | Použijte projekci **sférická**; stavový řádek ji navrhne, když panorama sahá hodně nahoru nebo dolů. |
| **Panorama stlačená nebo roztažená** | Upravte **Ohnisko (× auto)**. |
| **Obrovská, zkreslená panorama** | Špatná dvojice (zkontrolujte dvojice), nebo použijte **sférická** / **válcová** místo rectilinear. |
| **Pomalé nebo dochází paměť** | Před načtením zapněte **poloviční velikost**; snižte **Velikost náhledu**. Snímky v plném rozlišení potřebují zhruba 12 bajtů na pixel, asi 300 MB na 24MP snímek (75 MB v poloviční velikosti). U mnoha snímků trvá párování *all pairs* déle; *grid* je rychlejší, když rozložení znáte. Když uložení potřebuje víc paměti, než je volné, zpráva řekne, jaká **Výstupní velikost** se vejde. |
| **Auto crop ponechá jen úzký pruh** | Panorama je prohnutá. Nejdřív ji narovnejte pomocí **Sklon** a **Naklonění** (a zvolte vhodnou projekci), potom znovu **Automatický ořez**. |
| **Projekt se otevře bez některých snímků** | Stavový řádek vypíše chybějící soubory. Byly přesunuty nebo přejmenovány, a ne spolu se souborem projektu. Vraťte je zpět, nebo je přidejte znovu a spárujte. |
| **Zpět nic neudělá** | Zpět pracuje s ustálenými změnami; po poslední změně chvíli počkejte. Zatímco běží krok (*Busy*), čeká. |
| **Všechno je pomalé** | Před načtením zapněte **poloviční velikost** (RAW a FITS z barevných kamer); snižte **Velikost náhledu**. Na kartě skládání **Poloviční velikost** v RAW conversion. |

---

## 15. Použití bez okna

`panocli` (`panocli.exe`) dělá to, co karty, ale bez okna: na serveru, přes
SSH, ve skriptu nebo pro dávku panoramat přes noc. Běží na něm vlastní kód
okna, takže výsledky jsou stejné, a nastavení okna nikdy nemění.
`panocli --help` vypíše příkazy, `panocli PŘÍKAZ --help` volby jednoho z nich.
Průběh se vypisuje do terminálu (`--quiet` nic); návratový kód je 0, když se
soubor zapsal, jinak 1 se zprávou o chybě.

| Příkaz | Co dělá |
|---|---|
| `panocli pano SNÍMKY…` | Panorama, jako karta Panorama (snímky, složka nebo `.ppr`). |
| `panocli stack SVĚTLA…` | Skládání hvězd, jako karta Skládání hvězd (také `panostack`). |
| `panocli combine STACKY…` | Mono stacky několika filtrů spojené do barvy (Dodatečné úpravy, Spojit kanály). |
| `panocli finish SNÍMEK` | Dodatečné úpravy: uložená předvolba, roztažení, světlo, barvy, velikost. |
| `panocli timelapse SNÍMKY…` | Video timelapse (MP4, WebM, GIF) nebo číslované obrázky. |
| `panocli run PROJEKT` | Uložený projekt, udělaný jako v okně (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramata:**

```
panocli pano snimky/ -o pano.tif                          # všechny snímky ze složky
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o mlecna_draha.tif
panocli pano snimky/ --size 50 --save-project pano.ppr -o male.jpg
panocli run pano.ppr -o pano.tif                     # projekt připravený v okně
```

`--preset` day, handheld, astro, deep-sky, macro nebo scan; `--projection` kterákoli
z [Projekcí](#6-projekce) (např. `cylindrical`, `fisheye`, `little_planet`);
`--blend` smart, feather, seam nebo average; `--yaw`, `--pitch`, `--roll`
ve stupních; `--auto-horizon`; `--no-even-out` (nechat jas a barvu fotek, jak byly vyfoceny); `--vignetting` (s přechody v každé fotce,
`--no-gradients` bez nich), nebo `--corners EV` ručně; `--crop`
(automatický ořez); `--fill` (vyplnit prázdná místa); `--size PROCENTA`;
`--no-solve` (bez astrometrie). `--pairs` vypíše každou dvojici snímků: spárované body, inliery a zda byla přijata, nebo proč ne. Projekt si ponechá svá párování i nastavení (zadaná volba změní jen to své); `--rematch`
páruje znovu. Do panoramatu jdou údaje fotoaparátu (EXIF) ze snímků: `--no-exif` je vynechá, `--gps` ponechá i polohu GPS (`finish` má tytéž dvě volby; zaškrtávací políčka okna tu neplatí).

`--pre-ev EV`, `--pre-temperature X` (−100…100, nebo v kelvinech: `5500K`) a `--pre-tint X` předupraví každou
fotku před sešitím (viz [Předúpravy fotek](#41-snímky-images)); skupiny projektu si nechají své. `--ignore-orientation`: jako **Ignorovat orientaci z EXIF** (projekt si nechá svou volbu). `--pre-hot-pixels` odstraní horké pixely, `--remove-trails` najde stopy satelitů a letadel a zakreslí je; výstupní velikost se ohlásí, když části panoramatu zvětšuje.

**Skládání hvězd:**

```
panocli stack --preset milky-way --darks darks/ -o noc.tif svetla/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o stopy.jpg svetla/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits svetla/
panocli stack --preview svetla/                           # rychlá kontrola, nic se neukládá
```

Všechna nastavení karty mají svou volbu: předvolby (`milky-way`, `trails`,
`deep-sky`, `narrowband`), kalibrační snímky, oblast oblohy (`--horizon`,
`--auto-sky`, `--all-sky`), vyřazování, normalizace, extrakce pozadí
(`--bgx`, `--bg-model rbf`, `--bg-strength`), kalibrace barev, roztažení,
a pro filtry: `--filter 1=Ha` (filtrové kolo, které zapisuje jen pozici),
`--palette SHO`, `--strength SII=2`, `--green`, `--magenta`,
`--cal OIII:flats=Ha` (kalibrace filtru od jiného), `--plain` (jen stacky,
bez barevného obrázku). `--ignore-orientation` skládá snímky tak, jak je zaznamenal snímač. Volby zadané s `--preset` předvolbu mění, v libovolném pořadí (`--preset milky-way --mode accumulation` sčítá). Na konci se vypíše přehled snímků a záznam postupu.
`panostack` je tentýž příkaz (`panostack VOLBY SVĚTLA…`).

**Spojení kanálů, dodatečné úpravy, timelapse:**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine cervena.fits=R zelena.fits=G modra.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "Můj noční vzhled" --long-edge 2048 -o forum.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o vysledek.tif
panocli timelapse snimky/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o noc.mp4
```

Filtr stacku se vezme z klíčového slova FILTER nebo z názvu, nebo se zadá
za `=`. `--preset` použije předvolbu uloženou v kartě Dodatečné úpravy;
`--look SOUBOR` načte soubor předvolby. Formát timelapse se řídí názvem
výstupu (`.mp4`, `.webm`, `.gif`, jinak číslované obrázky); MP4 a WebM
potřebují ffmpeg.

Další volby `finish`: `--texture`, `--clarity` a `--dehaze` (−1 … 1), `--temperature` (−100 … 100, nebo v kelvinech, např. `3200K`) a `--tint` (−100 … 100), `--mix BARVA=ODSTÍN,SYTOST,JAS` (mixér barev, každé −100 … 100; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` nebo `magenta`; pro víc barev zopakujte), `--sharpen` (0 … 5) s `--sharpen-radius`, `--bg-rbf` (model RBF pro `--bgx`) a `--fisheye` pro režim fisheye: bez hodnoty se obrazový kruh najde ve snímku, nebo ho zadejte jako `CX,CY,R` (zlomky šířky); `--fisheye-black` udělá okolí černým. Při skládání `--bg-fisheye` měří pozadí jen uvnitř obrazového kruhu.

**Pohyb kamery a odříznuté konce timelapse:** `--zoom` a `--pan` jsou v procentech jako na kartě (`--zoom 10`; hodnota do 0.5 se bere jako podíl, takže `0.1` je také 10 %). `--skip-first N` a `--skip-last N` vynechají prvních a posledních N snímků.

**Vyčištění timelapse pomocí sousedních snímků** (na kartě Timelapse: **Vyčištění**, kapitola 10): `--hot-pixels` odstraní horké pixely (světlé body na stejném místě v každém snímku); `--remove-trails` odstraní z oblohy stopy letadel, satelitů a meteorů; `--sky-frames N` zprůměruje oblohu přes N snímků zarovnaných na hvězdy (3, 5, 7 nebo 9: méně blikání hvězd a šumu oblohy), `--foreground-frames N` popředí přes N snímků (méně šumu). `--sky-mask SOUBOR` k tomu určí oblohu (bílá = obloha, černá = popředí, šedá = směs; libovolná velikost); bez ní se obloha najde sama.

**Méně paměti:** server, sdílený počítač nebo kontejner může programu dát
méně paměti, než stroj má. Limity kontejnerů (cgroups na Linuxu) se dodrží
samy; `PANOSTITCH_MAX_MEMORY=6` omezí program na 6 GB na každém systému
(i v okně). Snímky se pak načítají po menším počtu a soubor příliš velký pro
uložení řekne, jaká výstupní velikost se vejde.

**Spojování z vlastního programu v Rustu:** přidejte PanoStitch jako závislost
(`panostitch = { path = "…/PanoStitch" }` v souboru `Cargo.toml`), potom:

```rust
use panostitch::io;
use panostitch::stitcher::{self, Projection, StitchParams};

fn main() -> Result<(), String> {
    let paths = vec!["a.NEF".to_string(), "b.NEF".into(), "c.NEF".into()];
    let p = StitchParams { projection: Projection::Spherical, ..Default::default() };
    let pano = stitcher::stitch_files(&paths, &p, true, &mut |m| println!("{m}"))?;
    io::save_panorama("pano.tif", &pano)
}
```

Úplný příklad je v `examples/scripted.rs`
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(cesty, parametry, raw_half, log)` snímky načte a spojí;
`stitch(snímky, parametry, log)` spojí snímky, které už jsou v paměti.
Položky `StitchParams` a jejich výchozí hodnoty:

| Položka | Výchozí | Význam |
|---|---|---|
| `layout` | Layout::All | které dvojice párovat: `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (all images), `false` | rozložení do mřížky |
| `refine` | `true` | globální zpřesnění |
| `feature_scale` | `0.5` | měřítko hledání bodů |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | libovolná z kapitoly [Projekce](#6-projekce), např. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | režim feather: vyšší = užší přechody |

**Mozaika FITS s roztaženým TIFF a lineárním výsledkem FITS:**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // linear
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Skládání hvězd z kódu: vyplňte `stacker::StackConfig` (začněte od
`StackConfig::default()`) a zavolejte `stacker::stack(&config, false, &progress, None)`.

---

## 16. Soubory

| Soubor | Účel |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | Program (okno). |
| `panocli` (`panocli.exe`) | Vše z příkazové řádky, bez okna (`panocli --help`). |
| `panostack` (`panostack.exe`) | Skládání hvězd z příkazové řádky (`panostack --help`, totéž co `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Vaše soubory projektů (kamkoli je uložíte). |
| `ui.toml` ve složce nastavení | Přepínače vzhledu (viz [Spuštění programu](#12-spuštění-programu)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` ve složce nastavení | Nastavení pro příští spuštění, nedávné projekty, složka, ve které začínají dialogy. Smazáním začnete načisto. |
| `docs/manual_cs.md` | Tato příručka (česky). |
| `docs/manual_en.md`, `docs/manual_de.md`, `docs/manual_es.md`, `docs/manual_fr.md`, `docs/manual_pl.md` | Příručka v angličtině, němčině, španělštině, francouzštině a polštině. |

Zdrojový kód (pro vlastní sestavení programu):

| Cesta | Obsah |
|---|---|
| `Cargo.toml` | Projekt a knihovny, které používá. |
| `src/image.rs`, `src/io/` | Obrazy; načítání a ukládání (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Spojování: body, párování, umístění, zpřesnění, projekce, prolínání. |
| `src/stacker/` | Skládání hvězd. |
| `src/finish.rs` | Dodatečné úpravy: geometrie, roztažení (MTF, arcsinh, GHS), vyvážení bílé, světla, křivky, barvy, detail. |
| `src/gui/` | Okno: čtyři karty, dialogy souborů, vestavěná příručka a texty okna v šesti jazycích (`i18n_*.rs`). |
| `src/cli.rs` | Příkazová řádka (`panocli`). |
| `src/bin/` | Programy: `panostitch` (okno), `panocli` a `panostack`. |
| `tests/` | Testy: skládání na umělých nočních scénách, spojování, dodatečné úpravy, formáty souborů, karty okna (také proklikané jako uživatel) a příkazová řádka. Spustíte je příkazem `cargo test --release`. |
| `examples/scripted.rs` | Použití spojování z vlastního kódu v Rustu. |

---

## 17. Časté otázky

**Je zdarma? Posílá moje fotky někam?**
Je zdarma a s otevřeným kódem (GNU GPL 3 nebo novější): bez účtu, bez reklam, bez předplatného. Nikdy se nepřipojuje k internetu; fotky zůstávají ve vašem počítači.

**Windows nebo macOS při spuštění varuje.**
Stažené soubory zatím nejsou podepsané (podpisové certifikáty stojí peníze). Varování se týká chybějícího podpisu, ne něčeho nalezeného v programu. Jak ho přesto spustit: [Spuštění programu](#12-spuštění-programu).

**Kde je karta Skládání hvězd (nebo určení polohy na obloze, FITS)?**
V režimu **☀ Den** jsou nástroje pro noční oblohu skryté. Klikněte vpravo nahoře na **★ Noc**. Skrytí nemění žádné nastavení.

**Výsledek je černý, šedý nebo mdlý.**
Noční fotky a astronomické snímky jsou *lineární*: světlo tak, jak bylo naměřeno, a dokud se neroztáhne, vypadá tmavě. Klikněte na **Automatické roztažení** (v kartě Panorama také **Automatická expozice**). Soubor uložený jako **Lineární (ke zpracování)** (FITS, XISF, TIFF) vypadá v běžných prohlížečích tmavě; to je v pořádku, je určený k dalšímu zpracování. Obrázek k prohlížení uložte jako **Roztažené (k prohlížení)** nebo JPEG / PNG. **Pohled** → **Jak se uloží** ukáže, co soubor bude obsahovat; viz [Ukládání](#13-ukládání).

**Některé fotky zůstávají `NEPROPOJENÝ`.**
Zkontrolujte, že se každá opravdu překrývá se sousední (o třetinu nebo víc). Fotky z ruky nebo z mobilu: zvolte předvolbu **z ruky / mobil / interiér** a znovu **Spárovat**. Snímky jen s oblohou potřebují soubory RAW a **všechny páry**: pak se spárují podle hvězd. Zem blízko fotoaparátu se mezi snímky posouvá (paralaxa) a spárovat se nemusí vůbec. Víc v [Řešení problémů](#14-řešení-problémů); jako poslední možnost zapněte **ukázat nepropojené snímky** a umístěte je pomocí **Ctrl+tažení**.

**Ve složeném snímku jsou malé barevné čárky nebo tečky.**
Horké pixely snímače: zarovnání snímků podle hvězd z každého udělá krátkou červenou, zelenou nebo modrou čárku. Nejlepší je nafotit darky (stejná expozice, ISO a teplota, s krytkou na objektivu) a přidat je. Bez darků je odstraní **Odstranit horké pixely** (Skládání hvězd, pod světlými snímky).

**Je to pomalé, nebo dochází paměť.**
Před načtením zapněte **poloviční velikost** (Panorama: **Pokročilé** v levém sloupci; Skládání hvězd: **Poloviční velikost**): 4× rychlejší, čtvrtina paměti. V kartě Panorama se soubory RAW pro uložení načtou znovu v plné velikosti. Když uložení potřebuje víc paměti, než je volné, hlášení řekne, která **Výstupní velikost** se vejde.

**Soubory RAW z mého fotoaparátu se nenačtou, nebo jsou otočené.**
Zkuste jiný převodník v **RAW přes**; pro fotoaparát, který vestavěný dekodér nezná, nainstalujte LibRaw a zvolte **libraw**. Fotky otočené špatně (focené přímo vzhůru, smíšené značky orientace): **Ignorovat orientaci z EXIF**. Viz [Soubory RAW](#11-soubory-raw).

**Do jakého formátu ukládat?**
Ke sdílení nebo tisku: JPEG (malý) nebo 16bitový TIFF (nejlepší kvalita). K dalšímu zpracování v kartě Dodatečné úpravy, v Sirilu nebo PixInsightu: FITS nebo XISF, **Lineární (ke zpracování)**. Viz [Ukládání](#13-ukládání).

**Dá se používat bez okna?**
Ano: `panocli` dělá z terminálu to, co karty (`panocli --help`), a `panocli run` znovu spustí projekt uložený v okně, třeba na jiných fotkách. Viz [Použití bez okna](#15-použití-bez-okna).

**Něco nefunguje, nebo máte nápad?**
Nahlaste to na [stránce s hlášeními (issues)](https://github.com/AstroGibbon363/panostitch/issues): co jste dělal, co se stalo, verzi PanoStitch a svůj systém. Pomůžou snímky obrazovky; pokud se program zavřel, přiložte `crash.log` (viz [Řešení problémů](#14-řešení-problémů)). Je potřeba bezplatný účet na GitHubu.
