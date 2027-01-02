# PanoStitch: podręcznik użytkownika

*Inne języki: [English](manual_en.md) · [Česky](manual_cs.md) · [Deutsch](manual_de.md) · [Español](manual_es.md) · [Français](manual_fr.md)*

PanoStitch to program na komputer do fotografii krajobrazu i nocnego nieba,
z czterema kartami: łączy nakładające się zdjęcia w panoramę, stackuje zdjęcia
gwiazd w niebo o niskim szumie albo w ślady gwiazd, wykańcza obraz (kadrowanie,
rozciąganie, kolory, szum) i tworzy filmy timelapse. Czyta JPEG, TIFF, PNG, RAW
z aparatu, FITS i XISF. Każdy krok rusza dopiero po naciśnięciu jego przycisku,
a każdy wynik można sprawdzić i poprawić przed pójściem dalej.

**Pierwszy raz?** Przeczytaj [Pierwsze kroki](#1-pierwsze-kroki), a potem
rozdziały potrzebnej karty. W programie **F1** otwiera rozdział karty, na
której jesteś.

Elementy sterujące są w tym podręczniku **pogrubione**, tak jak widzisz je na
ekranie po polsku. Język okna zmienia się w prawym górnym rogu; ten podręcznik
jest też w programie pod **? Pomoc** (F1).

---

## Spis treści

**Program**

1. [Pierwsze kroki](#1-pierwsze-kroki)

**Łączenie panoram**

2. [Karta Panorama](#2-karta-panorama)
3. [Szybki start](#3-szybki-start)
4. [Krok po kroku](#4-krok-po-kroku)
5. [Poruszanie się w widoku](#5-poruszanie-się-w-widoku)
6. [Projekcje](#6-projekcje)
7. [Wskazówki dla dobrych panoram](#7-wskazówki-dla-dobrych-panoram)

**Pozostałe karty**

8. [Stackowanie gwiazd](#8-stackowanie-gwiazd)
9. [Obróbka](#9-obróbka)
10. [Timelapse](#10-timelapse)

**Dla wszystkich kart**

11. [Pliki RAW](#11-pliki-raw)
12. [Pliki FITS (astronomia)](#12-pliki-fits-astronomia)
13. [Zapisywanie](#13-zapisywanie)
14. [Rozwiązywanie problemów](#14-rozwiązywanie-problemów)
15. [Użycie bez okna](#15-użycie-bez-okna)
16. [Pliki](#16-pliki)
17. [Częste pytania](#17-częste-pytania)

---

## 1. Pierwsze kroki

### 1.1 Wymagania

- **Nic nie trzeba instalować.** Program to jeden plik, `panostitch`
  (`panostitch.exe` w Windows, `PanoStitch.app` w macOS), plus `panocli`, który robi to samo z wiersza
  poleceń, bez okna (zob. [Użycie bez okna](#15-użycie-bez-okna)). W Linuksie potrzebny jest sterownik grafiki z OpenGL oraz X11
  lub Wayland, jak w każdym środowisku graficznym.
- **Pliki RAW z aparatu** nie wymagają niczego więcej: dekoder RAW jest
  wbudowany. Używane są też `dcraw_emu` z LibRaw, RawTherapee, darktable lub
  dcraw, jeśli są zainstalowane (zob. [Pliki RAW](#11-pliki-raw)).
- **Pliki FITS i XISF** nie wymagają niczego więcej.
- **Okna wyboru plików** nie wymagają niczego w Windows i macOS. W Linuksie
  używają `zenity`, `kdialog` lub `yad`, zależnie od tego, co jest
  zainstalowane (większość środowisk ma któryś). Bez nich wpisuje się ścieżki
  w pole ścieżki.

Aby zbudować program z kodu źródłowego, potrzebny jest Rust
(<https://rustup.rs>): `cargo build --release` tworzy
`target/release/panostitch`, `target/release/panocli` i
`target/release/panostack`.

### 1.2 Uruchamianie programu

Kliknij dwukrotnie `panostitch` albo uruchom go z terminala:

```
panostitch
```

**W macOS** program to `PanoStitch.app`, dla Maców z Apple Silicon i z Intelem
(można go przeciągnąć do Aplikacji). Nie jest podpisany przez Apple, więc
macOS blokuje pierwsze uruchomienie: otwórz **Ustawienia systemowe →
Prywatność i ochrona** i kliknij **Otwórz mimo to** (w macOS 14 i starszych:
kliknij aplikację prawym przyciskiem i wybierz **Otwórz**). Albo jednorazowo w
Terminalu: `xattr -dr com.apple.quarantine`, a za tym rozpakowany folder. Z
terminala uruchom `PanoStitch.app/Contents/MacOS/panostitch`.

Możesz też od razu podać zdjęcia lub plik projektu do otwarcia:

```
panostitch ~/Obrazy/pano/*.NEF
panostitch moja_pano.ppr
panostitch noc.stackproj            # otwiera się w karcie Stackowanie gwiazd
panostitch noc.tlproj               # otwiera się w karcie Timelapse
```

- Okno otwiera się w sekundę lub dwie. Jeśli się nie pojawi, uruchom program
  z terminala: tam wyświetlą się komunikaty o błędach.
- Długie zadania używają najwyżej 85 % rdzeni procesora i zostawiają 15 %
  pamięci wolnej, więc komputer da się dalej używać. Zdjęcia są wczytywane
  po tyle naraz, ile pozwala wolna pamięć: komputer z małą ilością pamięci
  wczytuje mniej naraz, zamiast ją wyczerpać.

**Pierwsze uruchomienie** otwiera **okno powitalne**: wybierz język (angielski,
jeśli nie wybierzesz innego), wygląd (ciemny lub jasny, nowoczesny lub
klasyczny) i to, co fotografujesz: **☀ Zdjęcia dzienne** albo **★ Nocne
niebo**. Potem pokazuje karty i jak zacząć. Po odznaczeniu **Pokazuj przy
starcie** już się nie pojawi; **Przewodnik ▾** w prawym górnym rogu otworzy je
w każdej chwili. Każda karta ma też **krótki przewodnik**, pokazywany przy
pierwszym otwarciu karty (można go w nim wyłączyć) i z menu **Przewodnik ▾ → Ta
karta**.

### 1.3 Cztery karty

| Karta | Co robi | Rozdziały |
|---|---|---|
| **Łączenie panoram** | Łączy nakładające się zdjęcia w jedną panoramę lub mozaikę: krajobrazy, miasta, wnętrza, panoramy Drogi Mlecznej aż do zenitu, mozaiki z teleskopu. | [2–7](#2-karta-panorama) |
| **Stackowanie gwiazd (krajobraz / ślady)** | Stackuje wiele ekspozycji ze statywu lub teleskopu: niebo o niskim szumie nad ostrym krajobrazem, ślady gwiazd, obrazy głębokiego nieba. Widoczna w trybie Noc. | [8](#8-stackowanie-gwiazd) |
| **Obróbka** | Ostatnie kroki na dowolnym obrazie: obrót i kadrowanie, rozciąganie danych liniowych, balans bieli, światło, krzywe, kolor, szum, niebo i pierwszy plan osobno, zapis w wybranym rozmiarze. | [9](#9-obróbka) |
| **Timelapse** | Tworzy film z serii klatek: jeden wygląd dla wszystkich, usuwanie migotania i łagodny ruch kamery. | [10](#10-timelapse) |

Karty przekazują sobie pracę: stos trafia do Obróbki (**✎ Użyj w Obróbce**)
albo do panoramy jako jeden fragment (**⇄ Użyj w Łączeniu panoram**); zapisana
panorama trafia do Obróbki (**✎ Obróbka**); a wygląd z Obróbki może być
punktem wyjścia każdej klatki timelapse.

### 1.4 Górny pasek

| Element | Co robi |
|---|---|
| **☀ Dzień / ★ Noc** | **Dzień** pokazuje tylko to, czego potrzebują zdjęcia dzienne (krajobrazy, miasta, wnętrza, dzienne timelapse), i ukrywa narzędzia do nocnego nieba: kartę Stackowanie gwiazd, astrometrię (plate solving) i siatkę nieba, tryby wyświetlania, rozciąganie danych liniowych, neutralne tło, zmniejszanie gwiazd, FITS / XISF i zapis liniowy. **Noc** pokazuje wszystko. Ukrycie nie zmienia żadnego ustawienia: to, co ukryte, działa dalej tak, jak ustawiono, a wiersz pod kontrolkami wymienia takie używane ustawienia (**★ Pokaż (Noc)** przełącza). Zdjęcia nocnego nieba otwarte w trybie Dzień proponują przełączenie; otwarcie projektu stackowania przełącza na Noc. Ukryte jest też **Gradienty w każdym zdjęciu**, a zdjęcia JPEG i z telefonu dostają **Automatyczna ekspozycja** przy pierwszym podglądzie (odznacz obok **przy pierwszym podglądzie**, by zostawić je takie, jak zrobione). |
| **Prosty** | Pomija zaawansowane kontrolki. Bez niego każdy krok ma zwiniętą sekcję **Zaawansowane ▸** z rzadko potrzebnymi ustawieniami: odczyt RAW i parametry dopasowania (Panorama), opcje stackowania poza kompozycją i obszarem nieba, kadrowanie w liczbach i krzywe (Obróbka), ruch kamery (Timelapse). Ukryte wartości dalej działają. Na karcie Panorama pomija też grupy wstępnej edycji, **✐ Maski zdjęć**, **Resetuj przesunięcia**, **Gradienty w każdym zdjęciu** i **Ogniskowa (× auto)** (każde wraca, gdy jest używane), a w trybie Nocnym sam rozciąga pierwszy podgląd. |
| **Wygląd ▾** | **☼ Jasny**, **☾ Ciemny** lub **● Czerwona noc**: wszystko w odcieniach czerwieni na czarnym tle, także obrazy, aby oczy pozostały przyzwyczajone do ciemności podczas pracy nocą na zewnątrz (tylko na ekranie: zapisane pliki się nie zmieniają; obraz pokazuje swój kanał czerwony). **◆ Nowoczesny**: bardziej zaokrąglone, przestronniejsze kontrolki. **Kolor akcentu**: kolor przycisków, zaznaczenia i szyn suwaków, 8 do wyboru (niebieski to dotychczasowy wygląd); tło pozostaje jasne lub ciemne. **Kolory oznaczeń**: kolor linii horyzontu, punktów kluczowych i gwiazd, dopasowanych punktów, zaznaczonego zdjęcia, ramki kadrowania, siatki nieba i śladów satelitów, po 8 do wyboru: 5 jasnych do nocnego nieba, 3 ciemne do jasnych, prześwietlonych zdjęć (zieloną linię słabo widać na zielonej zorzy lub trawie); **↺ Jak były** je przywraca. **Rozmiar tekstu**: tekst, przyciski i wszystko inne w oknie od 80 do 200 %, także klawiszami **Ctrl** i **+** lub **−** (**Ctrl+0**: powrót do 100 %). Gdy górny pasek się nie mieści, zajmuje dwa wiersze. **Widoczne sekcje**: ukryj sekcje, których nie używasz (zob. [Wygodna praca](#15-wygodna-praca)). |
| **Przewodnik ▾** | Krótki przewodnik po pokazanej karcie i okno powitalne. |
| **Język** | Angielski, czeski, niemiecki, hiszpański, francuski lub polski; zmienia się od razu. Dziennik procesu stackowania zostaje po angielsku. |
| **? Pomoc** (F1) | Ten podręcznik, ze spisem treści, wyszukiwaniem, linkami i Wstecz. F1 otwiera rozdział pokazanej karty. |
| **Ostatnie projekty** | Ostatnio otwarte lub zapisane projekty każdego rodzaju; kliknięcie otwiera projekt na jego karcie. |

Wybory są zapisywane w `ui.toml` w folderze ustawień: `~/.config/panostitch`
w Linuksie, `~/Library/Application Support/panostitch` w macOS,
`%APPDATA%\panostitch` w Windows.

### 1.5 Wygodna praca

- **Wpisywanie wartości:** każdy suwak ma obok pole liczbowe. Kliknij je,
  wpisz wartość i naciśnij **Enter**. **Dwukrotne kliknięcie** suwaka przywraca jego wartość domyślną.
- **Ukrywanie sekcji:** kliknij prawym przyciskiem nagłówek sekcji (np. *Krzywe*
  lub *Rybie oko*) i wybierz **Ukryj tę sekcję**. Wiersz na końcu kolumny podaje,
  co jest ukryte, a obok jest **Pokaż**; wszystkie są w **Wygląd ▾ → Widoczne
  sekcje**. Ukryte sekcje działają dalej tak, jak je ustawiono (• = coś jest w nich
  ustawione). Numerowane kroki panoramy, kroki składania gwiazd i pola zapisu
  zawsze pozostają.
- **Przeciągnij i upuść:** upuść zdjęcia lub folder na okno, aby dodać je do
  pokazanej karty (Obróbka otwiera pierwsze zdjęcie). Upuszczony plik projektu
  otwiera się na swojej karcie.
- **Zapamiętywane między sesjami:** karta, na której byłeś, ustawienia
  stackowania, ustawienia filmu timelapse i ustawienia RAW łączenia panoram.
  Pliki, maski i wyglądy nie są zapamiętywane; przechowuje je plik projektu.
- Okna wyboru plików zaczynają w ostatnio używanym folderze. Po zapisie
  **Pokaż w folderze** otwiera go w menedżerze plików.
- **Zamknięcie okna** najpierw pyta, gdy trwa zadanie lub praca nie jest
  zapisana w pliku projektu.

---

## 2. Karta Panorama

```
┌──────────────────────┬──────────────────────────────────────┬─────────────────────┐
│ [Otwórz…] [Zapisz…]  │ [Obraz + punkty] [Dopasowania par]   │ 3 · Projekcja       │
│ Zdjęcia              │ [Panorama] [Dopasuj]                 │  projekcja, Focal,  │
│  Dodaj Usuń ▲▼       │ Widok, Kadruj, Cofnij…               │  Yaw, Pitch, Roll   │
│  pole ścieżki        │                                      │ 4 · Składanie       │
│  lista zdjęć         │                                      │  mieszanie,         │
│  Odniesienie,        │                                      │  ekspozycja, auto-  │
│  Ustawienie          │            główny widok              │  ekspozycja, wyrów- │
│  Zaawansowane ▸ (RAW)│                                      │  nanie, ← ↑ ↓ →     │
│ 1 · Punkty           │                                      │ 5 · Rozciąganie, Noc│
│ 2 · Dopasowanie      │                                      │ format, rozmiar     │
│  Zaawansowane ▸, Para│ stan (czerwony tekst)                │ podgląd, zapis      │
└──────────────────────┴──────────────────────────────────────┴─────────────────────┘
```

- **Lewa kolumna:** otwieranie i zapis projektów, zdjęcia, zdjęcie
  **Odniesienie** i **Ustawienie**, potem krok 1 (punkty) i krok 2
  (dopasowanie). Odczyt RAW (**RAW przez**, **RAW w połowie rozmiaru**)
  i parametry dopasowania są w **Zaawansowane ▸**.
- **Środek:** widok (**Obraz + punkty**, **Dopasowania par**, **Panorama**)
  z **nakładkami**, **✂ Kadruj**, **✐ Maski zdjęć**, cofnij (**↶**) i ponów
  (**↷**). W **Pokaż ▾** jest to, co jest rysowane na obrazie (**▦ Siatka**,
  **⊕ Siatka nieba** i co ona pokazuje), oraz przyciski powiększenia.
- **Prawa kolumna:** krok 3 (projekcja), krok 4 (składanie), krok 5
  (rozciąganie; w trybie Noc) i rozmiar pliku. Pod nimi zawsze widoczna jest
  **ramka zapisu**: format, jedno zdanie o tym, co będzie w pliku, z jego
  rozmiarem w pikselach, **◐ Podgląd** i **⬇ Zapisz panoramę…**.
- **Czerwony wiersz stanu** (pod widokiem): co program robi, wyniki i
  komunikaty o błędach.

**▶ Wykonaj wszystkie kroki** wykonuje kroki 1 i 2 oraz podgląd za jednym
razem; ponumerowane kroki służą do sprawdzenia i poprawienia każdej części.
W trybie **Dzień** ukryte są rozciąganie, tryby wyświetlania, astrometria
i siatka nieba, a FITS / XISF nie są oferowane; **Prosty** pomija też sekcje
**Zaawansowane ▸**.

---

## 3. Szybki start

**Panorama fotograficzna:**

1. Zostaw włączone **RAW w połowie rozmiaru** (lewa kolumna, **Zaawansowane ▸**). To szybsze i wystarcza do
   sprawdzenia wyniku.
2. Wybierz **Ustawienie** pasujące do tematu (zob. [Ustawienia](#40-ustawienia)).
3. Wpisz folder ze zdjęciami w pole ścieżki i naciśnij **Enter** albo kliknij
   **Dodaj…** i wybierz zdjęcia. **Kolejność nie ma znaczenia.**
4. Kliknij **Wykonaj wszystkie kroki** i poczekaj, aż pasek stanu pokaże
   *Gotowe*.
5. Wybierz **projekcję** po prawej: **cylindryczna** dla jednego rzędu,
   **sferyczna** dla kilku rzędów lub tego, co sięga daleko w górę lub w dół.
   Kliknij **Automatyczna ekspozycja**, jeśli jest za ciemno, i ustaw
   **Pochylenie (°)**, jeśli horyzont jest wygięty. Kliknij **Automatyczne
   kadrowanie**, by odciąć postrzępione brzegi.
6. Kliknij **⬇ Zapisz panoramę…**. Kliknij **⬇ Zapisz projekt…**, jeśli chcesz
   do niej później wrócić.

**Mozaika deep-sky z plików FITS:**

1. Wybierz ustawienie **mozaika deep-sky**.
2. Wczytaj kafelki FITS (stackowane lub pojedyncze klatki). Do podglądu są
   rozciągane automatycznie.
3. Kliknij **Wykonaj wszystkie kroki**, potem **Automatyczne rozciągnięcie**,
   by dopasować rozciąganie do całej mozaiki, i popraw je według uznania.
4. Zapisz jako **`.fits`**, by zachować dane liniowe do dalszej obróbki, albo
   jako **`.tif`**, by dostać rozciągnięty obraz, który widzisz.

---

## 4. Krok po kroku

**Wpisywanie wartości:** każdy suwak ma obok pole liczbowe. Kliknij pole,
wpisz wartość i naciśnij **Enter**. Wartość dopasuje się do kroku i zakresu
suwaka.

### 4.0 Ustawienia

Menu **Ustawienie** (lewa kolumna, pod **Odniesienie**) ustawia naraz wszystkie
parametry dopasowania i składania dla rodzaju tematu. Każdą wartość można
potem zmienić.

| Ustawienie | Do czego | Główne parametry |
|---|---|---|
| **krajobraz dzienny** | panoramy dzienne, aparat obracany w miejscu | lekkie odszumianie, homografia, cylindryczna |
| **z ręki / telefon / wnętrza** | zdjęcia z ręki (telefon, aparat bez statywu), wnętrza, bliskie obiekty | więcej narożników, luźniejsze dopasowanie, które znosi drobne przesunięcia ręki, homografia, cylindryczna |
| **astro / krajobraz nocny** | nocne niebo, Droga Mleczna nad krajobrazem | mocne odszumianie, luźniejsze dopasowanie, sferyczna, wyższy próg narożników (mniej fałszywych narożników w szumie). Jasność: **Automatyczna ekspozycja** lub **Ekspozycja (EV)**; ustawienia wstępne jej nie zmieniają |
| **mozaika deep-sky** | mozaiki pól gwiazdowych z teleskopu, np. FITS | małe odszumianie (gwiazdy są malutkie), model podobieństwa (przesunięcie + obrót pola), bez dopracowania, prostoliniowa; użyj **Automatyczne rozciągnięcie** |
| **makro / mikroskop** | szkiełko lub stolik przesuwany pod nieruchomym aparatem | model przesunięcia (klatki tylko się przesuwają), bez dopracowania, prostoliniowa |
| **skan / płaski dokument** | mapy, obrazy, dokumenty fotografowane częściami | model afiniczny, bez dopracowania, prostoliniowa |

Zdjęcia pionowe są obracane według znacznika orientacji (JPEG, TIFF i PNG z telefonów i aparatów, a także pliki RAW), tak jak pokazują je inne programy.

### 4.1 Zdjęcia

**RAW przez** i **RAW w połowie rozmiaru** są w **Zaawansowane ▸** w lewej kolumnie.

| Element | Co robi |
|---|---|
| **Dodaj…** | Otwiera okno wyboru plików. Można wybrać kilka plików (Ctrl/Shift-klik). |
| **Pole ścieżki** | Wpisz ścieżkę pliku lub **folderu** i naciśnij Enter. Folder wczytuje wszystkie zdjęcia, posortowane według nazwy. Pliki o nazwie `panorama…` (wcześniejsze wyniki) są pomijane. |
| **Lista zdjęć** | Kliknij zdjęcie, by je zaznaczyć i pokazać. **Ctrl-klik** dodaje lub usuwa zdjęcie z zaznaczenia, **Shift-klik** zaznacza zakres, a **Ctrl+A** (z myszą nad listą) zaznacza wszystko. Przewijaj kółkiem myszy. |
| **Usuń** | Usuwa zaznaczone zdjęcia. Klawisz **Delete** robi to samo, gdy mysz jest nad listą. |
| **Wyczyść wszystko** | Usuwa wszystkie zdjęcia. |
| **▲ / ▼** | Przesuwa zaznaczone zdjęcia w górę lub w dół listy. Kolejność ma znaczenie tylko w trybach par *po kolei* i *siatka*. |
| **Odniesienie** | Zdjęcie, wokół którego rozmieszczane są pozostałe; pozostaje niezniekształcone. **auto (środek)** wybiera zdjęcie ze środka grupy, co zwykle daje najrówniejszy wynik. |
| **RAW przez** | Którego konwertera RAW użyć; zob. [Pliki RAW](#11-pliki-raw). Dotyczy zdjęć dodanych później. |
| **RAW w połowie rozmiaru** | Dekoduje pliki RAW i pliki FITS z kolorowych kamer w połowie rozdzielczości: około 4× szybciej i ¼ pamięci. Dotyczy zdjęć dodanych później. Pliki RAW są odczytywane ponownie w pełnym rozmiarze, gdy zapisujesz z **Rozmiarem wyniku** powyżej 50 %. |
| **Ignoruj orientację EXIF** | Wczytuje zdjęcia tak, jak zapisała je matryca aparatu, bez obracania według znacznika orientacji: dla zdjęć z błędnymi lub mieszanymi znacznikami (np. robionych prosto w górę lub w dół). Dotyczy obrazów dodanych później; projekt pamięta ten wybór. |

Lista oznacza każdy wpis:

| Znak | Znaczenie |
|---|---|
| niebieska linia | zaznaczone; ciemniejsze to bieżące zdjęcie (do oglądania, jasności i przesuwania) |
| `R` | zdjęcie odniesienia |
| `4345kp` | liczba znalezionych punktów |
| `NIEPOŁĄCZONE` | zdjęcia nie udało się połączyć z panoramą (zob. [4.3](#43-krok-2-dopasowanie)) |

Wyniki dopasowania są zachowywane, gdy zmieniasz kolejność lub usuwasz inne
zdjęcia, więc nie trzeba dopasowywać od nowa.

**Wstępna edycja zdjęć** (sekcja pod listą obrazów) poprawia zdjęcia przed
sklejeniem, jak zrobiłaby to wywoływarka RAW: bardzo ciemne lub nierówne klatki
lepiej się dopasowują i przenikają, gdy najpierw je rozjaśnisz i oczyścisz (jak w
Sequatorze, gdzie często pomagała wcześniejsza edycja klatek w Lightroomie).
Korekty dotyczą wszystkich zdjęć albo grup zdjęć z własnymi ustawieniami.

| Element | Działanie |
|---|---|
| **Edytuj** | Zdjęcia, które ustawiają elementy poniżej: **Wszystkie zdjęcia** (gdy istnieją grupy, **Pozostałe zdjęcia**: te spoza grup) albo grupa. **Zaznacz jej zdjęcia** zaznacza je na liście. |
| **✚ Grupa z zaznaczenia** | Nowa grupa ze zdjęć zaznaczonych na liście. Zdjęcie należy najwyżej do jednej grupy. |
| **Grupy według rzędów** | Grupa dla każdego rzędu panoramy, od góry, ustalona na podstawie kierunku dopasowanych zdjęć (najpierw dopasuj). Rzędy przy horyzoncie mogą wtedy dostać inną ekspozycję lub balans bieli niż rząd w zenicie. |
| **Usuń grupę** | Jej zdjęcia wracają do pozostałych. |
| **Ekspozycja (EV)** | Jaśniej lub ciemniej, w EV (na świetle liniowym). |
| **Temperatura**, **Odcień** | Balans bieli jak w Obróbce (w kelwinach z polem **K**). |
| **Usuń gorące piksele** | (Tryb nocny) Usuwa gorące piksele matrycy: piksele, które wyróżniają się w tym samym miejscu na co najmniej połowie zdjęć. Gwiazdy przesuwają się między zdjęciami panoramy, więc nie są brane za gorące piksele. Dla wszystkich zdjęć; potrzeba co najmniej trzech zdjęć o tym samym rozmiarze i orientacji. |
| **Zastosuj do N zdjęć** | Wstępnie edytuje zdjęcia, których wstępna edycja się zmieniła. Sama zmiana ekspozycji lub balansu bieli odbywa się na zdjęciach w pamięci (szybko); włączenie lub wyłączenie gorących pikseli wczytuje zdjęcia ponownie. Punkty i dopasowania zostają. |

Dopóki sekcja jest otwarta, zaznaczone zdjęcie pokazuje wstępną edycję jeszcze
przed jej zastosowaniem (w rozmiarze ekranu). Wstępną edycję dostają też zdjęcia
dodane później, otwarty projekt i pliki RAW wczytywane ponownie w pełnym rozmiarze
do zapisu; projekt pamięta grupy. Gdy wstępna edycja zmienia ekspozycję lub
balans bieli zdjęcia, jego korekta jasności zaczyna się od nowa: kliknij ponownie
**◌ Winietowanie**, jeśli go używałeś.

**Ślady satelitów i samolotów** (tryb nocny, sekcja pod Wstępną edycją zdjęć)
zamalowuje ślady satelitów, samolotów i meteorów niebem obok nich, z
zachowaniem szumu i bez gwiazd. Tam, gdzie inne zdjęcie pokazuje to samo
miejsce, panorama bierze je z niego, z prawdziwymi gwiazdami.

| Element | Działanie |
|---|---|
| **Znajdź ślady** | Szuka na każdym zdjęciu prostych linii jaśniejszych od nieba (kilka dziesiątych sekundy na zdjęcie). Każdy krótki odcinek linii jest porównywany z niebem obok, więc gwiazdy, korony drzew i Droga Mleczna nie są brane za ślady; krótka kreska musi też być równomiernie jasna na całej długości, w odróżnieniu od dwóch, trzech gwiazd w rzędzie. Krajobraz, drzewa i horyzont są pomijane. Bardzo słabe ślady mogą zostać pominięte: narysuj je. Znalezione ślady są włączone. |
| Lista | Każdy ślad: jego zdjęcie i długość. Pole wyboru go włącza lub wyłącza; kliknięcie nazwy pokazuje zdjęcie; **✖** go usuwa. **Włącz wszystkie**, **Wyłącz wszystkie** dla wszystkich. **Pokaż poprawione** pokazuje wybrane zdjęcie bez oznaczeń, z zamalowanymi włączonymi śladami: zdjęcie tak, jak trafia do panoramy. |
| **✎ Narysuj ślad** | Dla śladu pominiętego przez wyszukiwanie: przeciągnij wzdłuż niego na wybranym zdjęciu w widoku Obraz. **Szerokość (px)** ustawia, jak szeroki pas jest zamalowywany. |

Widok Obraz pokazuje ślady zdjęcia, dopóki sekcja jest otwarta (zielone:
włączone; wyłączone: cienka linia po obu stronach, sam ślad pozostaje odsłonięty) na zdjęciu takim, jak zostało wczytane, więc włączony ślad widać pod półprzezroczystym oznaczeniem: to, co zostanie zamalowane. **Pokaż poprawione** pokazuje wynik. Projekt zachowuje ślady; zapis w pełnym rozmiarze
zamalowuje je też na zdjęciach w pełnym rozmiarze.

### 4.2 Krok 1: punkty

Punkty charakterystyczne to wyraźne miejsca, takie jak narożniki, krawędzie i
gwiazdy, które da się rozpoznać na dwóch zachodzących zdjęciach.

Suwaki są w **Zaawansowane** (rzadko potrzebne: ustawiają je presety).

| Suwak | Domyślnie | Znaczenie |
|---|---|---|
| **Rozmiar wykrywania (px)** | 2000 | Przed szukaniem zdjęcie jest zmniejszane do tego rozmiaru (dłuższy bok). Większy jest dokładniejszy, ale wolniejszy. |
| **Maks. punktów** | 5000 | Górny limit na zdjęcie. Punkty są rozkładane równo po całym zdjęciu. |
| **Próg narożników** | 0.001 | Minimalna siła narożnika. Niżej znajduje słabsze narożniki (przydatne dla nieba lub mgły); wyżej zostawia tylko mocne. |
| **Odszumianie (σ px)** | 1.5 | Rozmywa szum matrycy przed szukaniem. Zwiększ (2–3) dla **zdjęć nocnych** lub zaszumionych zdjęć z wysokim ISO; zmniejsz (0,5–1) dla pól gwiazd i czystych zdjęć dziennych z drobnymi szczegółami. |

Kliknij **Wykryj punkty**. Widok pokazuje bieżące zdjęcie z punktami jako
**żółte kółka**. Powinny być rozłożone po tych częściach zdjęcia, które
zachodzą na inne zdjęcia. Ponownie przetwarzane są tylko zdjęcia, których
ustawienia się zmieniły. Ciemne i liniowe zdjęcia (nocne, FITS) są obsługiwane:
wykrywanie samo dostosowuje kontrast.

### 4.3 Krok 2: dopasowanie

Dopasowanie znajduje te same punkty na dwóch zdjęciach. Potem **RANSAC**
zostawia tylko dopasowania zgodne z jednym modelem geometrycznym (*inliery*).

**Które pary są sprawdzane (menu Pary):**

| Pary | Kiedy |
|---|---|
| **wszystkie pary** | Domyślnie. Każde zdjęcie jest sprawdzane z każdym innym, więc **kolejność nie ma znaczenia**, a kilka rzędów działa samo. Dłużej trwa przy wielu zdjęciach (74 zdjęcia ≈ 35 s). |
| **po kolei** | Jeden rząd, zdjęcia w kolejności robienia. Każde zdjęcie jest dopasowywane tylko z następnym na liście. Najszybsze. |
| **siatka** | Kilka rzędów w znanej kolejności: **Kolumny siatki** zdjęć na rząd, rząd po rzędzie. Sprawdzani są sąsiedzi po prawej, poniżej i po przekątnej. Włącz **wąż**, jeśli co drugi rząd był robiony w przeciwnym kierunku. |

**Ustawienia:**

| Element | Domyślnie | Znaczenie |
|---|---|---|
| **Kolumny siatki** | 5 | Zdjęć na rząd (tylko tryb siatki). |
| **Test proporcji** | 0.8 | O ile najlepsze dopasowanie musi być lepsze od drugiego. Niżej jest surowiej (mniej, ale pewniejszych dopasowań); wyżej daje więcej dopasowań. |
| **Maks. odległość** | 0.35 | Jak bardzo dwa punkty mogą się różnić i nadal pasować. |
| **Tol. RANSAC (px)** | 5.0 | Jak daleko (w pikselach) dopasowanie może być od modelu i nadal liczyć się jako inlier. |
| **Min. inlierów** | 20 | Najmniejsza liczba inlierów, by para liczyła się jako prawdziwa zakładka. |
| **Model** | homografia | Jak jedno zdjęcie przechodzi na drugie, zob. niżej. |
| **dopracuj** | wł. | Globalne dopracowanie, zob. niżej. |
| **plate solving zdjęć nieba** | włączone | Odnajduje zdjęcia nieba w katalogu gwiazd, zob. niżej. |
| **Dystorsja obiektywu** | Beczka / poduszka (k1) | Co z dystorsji obiektywu dopasowuje dopracowanie, zob. niżej. |
| **każde zdjęcie własna dystorsja** | wyłączone | Każde zdjęcie ma własną dystorsję obiektywu, zob. niżej. |

**Kiedy para liczy się jako prawdziwa zakładka:** potrzebuje co najmniej
*Min. inlierów* inlierów, wyraźna większość jej dopasowań musi się zgadzać, a
przekształcenie musi być wiarygodne (nie może zginać ani skrajnie rozciągać
zdjęcia). To odsiewa fałszywe dopasowania między zdjęciami, które w ogóle na
siebie nie zachodzą.

**Modele:**

| Model | Kiedy |
|---|---|
| **homografia** | Zwykłe panoramy: aparat obracany w miejscu. Domyślny. |
| **afiniczna** | Skany lub zdjęcia płaskiego obiektu z daleka. |
| **podobieństwo** | Tylko przesunięcie, obrót i jednolite skalowanie, np. mozaiki z teleskopu z obrotem pola. Stabilny przy niewielu dopasowaniach. |
| **przesunięcie** | Tylko przesunięcie, np. skaner lub stolik mikroskopu. Najodporniejszy, najmniej elastyczny. |

**Rozmieszczenie i globalne dopracowanie (dopracuj):** zdjęcia są łączone przez
ich najsilniejsze pary, zaczynając od zdjęcia odniesienia. Gdy **dopracuj**
jest włączone (tylko model homografii), wszystkie pary są potem rozwiązywane
razem jako jeden obracający się aparat. Małe błędy rozkładają się równo zamiast
się sumować, a pętle między rzędami się zamykają; to usuwa większość duchów.
Dopracowanie szacuje też beczkowatą dystorsję obiektywu (silną w
szerokokątnych) i koryguje ją przy renderowaniu. Pary, które nie pasują do
wspólnego rozwiązania, są **odrzucane automatycznie**, bo to zwykle fałszywe
dopasowania lub coś, co się poruszyło. Pasek stanu podaje, ile odrzucono, i
**typowy błąd pary** (1–3 px to dobrze).

**Dystorsja obiektywu.** **Dystorsja obiektywu** określa, co dopracowanie
dopasowuje oprócz obrotów: **Wyłączone (tylko obroty)** dla obiektywów bez
dystorsji (lub już poprawionych zdjęć); **Beczka / poduszka (k1)**, domyślnie,
dla zwykłego wygięcia prostych linii; **Wielomianowa, falista (k1, k2)** dla
falistej dystorsji wielu obiektywów szerokokątnych („wąsy”), gdy linie wyginają
się w środku w jedną stronę, a w rogach w drugą (k1·r² + k2·r⁴, jak w Huginie
i PTGui). Z **każde zdjęcie własna dystorsja** każde zdjęcie dostaje własne
wartości, trzymane blisko wspólnych tam, gdzie jego punkty mówią niewiele: dla
zoomu, który przesunął się między ujęciami, lub zdjęć z dwóch obiektywów.
Obrót każdego zdjęcia jest zawsze dopracowywany osobno. Pasek stanu pokazuje
znalezione wartości. Gdy typowy błąd pary wyraźnie spada, bogatszy model się
opłaca; w przeciwnym razie zostaw prostszy.

**Nocne niebo: dopasowanie po gwiazdach.** Punkty narożne rzadko dopasowują
klatki, na których jest tylko niebo: każda gwiazda wygląda jak każda inna. Gdy
punkty pary zawiodą, porównywane są więc jej **gwiazdy**: trójkąty sąsiednich
gwiazd, według kątów między nimi. Te kąty nie zmieniają się, gdy obraca się
aparat ani gdy obraca się niebo, więc dopasowują się nawet klatki zrobione w
odstępie minut. Takie pary mają w menu **Para** dopisek *(gwiazdy)*, a pasek
stanu je liczy. Akceptowane są tylko pary z wystarczającą liczbą gwiazd w
części wspólnej, z których spora część pasuje. Wystarczy kilkadziesiąt gwiazd,
także w przerwach między chmurami. Gdy aparaty celują daleko od
siebie (rząd w górę i rząd w dół), dalekie rogi zdjęcia leżą za drugim
aparatem; wtedy oceniana jest tylko część pokryta dopasowaniami.

**Nocne niebo: plate solving.** Zdjęcia, które są (prawie) samym niebem (95 %
lub więcej, tak jak mierzy to program), odnajduje się w katalogu gwiazd
dołączonym do programu (Hipparcos i Tycho-2, około 42 000 gwiazd do 8
magnitudo): ich gwiazdy są identyfikowane, bez żadnej wskazówki, gdzie
celował aparat. Dwa takie zdjęcia, które się nakładają, łączy się następnie
gwiazdami zidentyfikowanymi w obu, nawet gdy nakładanie jest małe lub
dopasowanie zawiodło, a źle dopasowana para jest poprawiana. Katalog mierzy też
dokładnie ogniskową każdego zdjęcia, więc uwzględniony zostaje także zoom,
który przesunął się między ujęciami z tą samą ogniskową w EXIF. Lista obrazów
oznacza znalezione zdjęcia znakiem ★; widok obrazu podaje środek (rektascensja,
deklinacja), liczbę zidentyfikowanych gwiazd i pole oraz zakreśla te gwiazdy na
niebiesko. Zdjęcia z krajobrazem zostają dla zwykłego dopasowania. Trwa poniżej
sekundy na zdjęcie; wyłącza się je opcją **plate solving zdjęć nieba**.

**Siatka nieba.** Gdy zdjęcia zostały odnalezione w katalogu gwiazd,
**Pokaż ▾ → ⊕ Siatka nieba** nad podglądem rysuje na panoramie współrzędne nieba, jak
siatka niebieska w Sirilu: linie rektascensji i deklinacji z wartościami oraz
okręgi z nazwami najjaśniejszych gwiazd, obiektów Messiera i innych jasnych
obiektów głębokiego nieba (więcej po przybliżeniu; tylko tam, gdzie zdjęcie
pokazuje niebo). Opiera się na wszystkich gwiazdach zidentyfikowanych na
zdjęciach, więc podąża za odwzorowaniem, pochyleniem i przechyłem panoramy;
tam, gdzie niebo obróciło się między ujęciami, jest przybliżona (róg podglądu
podaje dokładność). Jest rysowana tylko w podglądzie, nie zapisuje się.

**▾** obok wybiera, co pokazuje siatka: **Siatka RA / Dec**, **Siatka
wysokość / azymut** (okręgi co 10° od horyzontu w górę, kierunki N, NE, E …
i linie azymutu do 5° pod horyzontem; najpierw wyrównaj horyzont, wysokości
liczone są od niego), **Linie gwiazdozbiorów** między ich głównymi gwiazdami,
**Nazwy gwiazdozbiorów**, **Granice gwiazdozbiorów** (gwiazdozbiory zachodnie,
z KStars) oraz **Nazwy gwiazd i obiektów**;
z **Nazwami katalogowymi** zamiast Mirfak, Galaktyki Andromedy i gromady
h Persei pojawia się α Persei, M31 i NGC 869. Siatka nie jest rysowana na
pierwszym planie (drzewa, wzgórza, budynki); **Także na pierwszym planie**
rysuje ją wszędzie. Kolory siatki, siatki wysokość / azymut i gwiazdozbiorów
ustawia się w **Wygląd ▾ → Kolory oznaczeń**.

**Współrzędne nieba w FITS.** Panorama zapisana jako FITS (ze zdjęciami
znalezionymi w katalogu gwiazd) zawiera też współrzędne niebieskie każdego
piksela, w standardzie FITS (WCS), w swojej projekcji. Siril, PixInsight,
astropy czy DS9 pokażą wtedy rektascensję i deklinację i mogą ją opisać.
Dokładność jest taka jak siatki nieba (około jednej dziesiątej stopnia);
komunikat po zapisie podaje *ze współrzędnymi nieba (WCS)*. Pliki XISF też je
dostają (jako słowa kluczowe FITS). Tak samo stack zapisany jako FITS lub XISF
w Stackowaniu gwiazd: gotowy obraz jest rozwiązywany na swoim niebie (nie dla
śladów gwiazd), a dziennik podaje, czy się udało.

**Zoom, który się przesunął.** Skierowany w górę lub w dół pierścień zoomu może
się obrócić pod własnym ciężarem między ujęciami. W plikach RAW ogniskowa
każdego zdjęcia jest znana: punkty są szukane we wszystkich w tej samej skali,
a dopracowanie dopasowuje każdą ogniskową osobno. Pasek stanu pisze wtedy *Zoom
zmieniał się między zdjęciami (15–17 mm)*.

**Obracające się niebo.** Niebo obraca się o 15° na godzinę, więc rzędy
zrobione w odstępie dziesięciu minut widzą je przesunięte o 2,5°. Gdy zdjęcia
mają zapisany czas wykonania (pliki RAW, a także JPEG, TIFF lub PNG, które
zachowały dane aparatu), dopracowanie mierzy ten obrót z par gwiazd
razem z parami na ziemi, więc aparaty są rozmieszczone poprawnie. Pasek stanu
pisze *niebo obracało się między zdjęciami o 14,9°/godz.*: blisko 15 znaczy, że
się udało. Przy renderowaniu gwiazdy wszystkich zdjęć są pokazane tak, jak były
w jednej chwili (w środku sesji), a ziemia i poświata nieba zostają na swoim
miejscu; przy drzewach i innych sylwetkach każde zdjęcie zostaje takie, jak
zostało zrobione.

**Przyciski:**

- **Dopasuj**: dopasowuje pary wybrane w menu Pary (równolegle), potem
  rozmieszcza i dopracowuje.
- **Dopasuj parę ponownie**: dopasowuje tylko pokazaną parę, z bieżącymi
  ustawieniami.
- **Odrzuć parę**: przestaje używać pokazanej pary (dla dopasowania, które
  widocznie jest złe); rozmieszczenie jest liczone od nowa bez niej.
- **Wykonaj wszystkie kroki**: punkty, dopasowanie, rozmieszczenie i podgląd
  za jednym razem.

Widok **Dopasowania par** pokazuje dwa zdjęcia obok siebie:

- **zielone linie**: inliery (poprawne dopasowania)
- **czerwone linie**: odstające. Ukryj je przełącznikiem **odstające**.

Menu **Para** wymienia zaakceptowane pary z liczbą inlierów. Pary oznaczone
*odrzucona* nie przeszły któregoś sprawdzenia; tekst pod menu mówi dlaczego.

**Jak wygląda dobry wynik:** dziesiątki zielonych linii lub więcej, wszystkie
opisujące to samo przesunięcie, i średni błąd 1–2 px.

**Niepołączone zdjęcia:** zdjęcie bez żadnej zaakceptowanej pary z resztą jest
oznaczone `NIEPOŁĄCZONE` na liście i **pominięte w panoramie**, żeby jej nie
zepsuło. Włącz **pokaż niepołączone zdjęcia** (nad obrazem; widać je tylko, gdy są takie zdjęcia), by pokazać takie
zdjęcia w rzędzie pod panoramą i rozmieścić je ręcznie przez
**Ctrl+przeciąganie**.

**Punkty kontrolne ręcznie.** Gdy dwa zdjęcia nie dopasują się same (mało
kontrastowe niebo, trawa pod statywem, źle dopasowana para), ustaw odpowiadające
sobie punkty sam, jak w PTGui: **✚ Punkty kontrolne…** w panelu dopasowania
otwiera oba zdjęcia pokazanej pary obok siebie, każde z własnym powiększeniem.
Inne zdjęcia wybierzesz w **Lewe** / **Prawe**, możesz też przejść przez pary po
kolei przyciskami **◀ Para** i **Para ▶**. Kliknij punkt na jednym
zdjęciu, potem ten sam punkt na drugim; **przyciągaj do gwiazd** stawia
kliknięcie w środku najbliższej gwiazdy. Dla zwykłego modelu (homografia)
wystarczą dwa punkty; ustaw 4–8 rozłożonych na części wspólnej. Gdy jest ich
dość, linia przy każdym punkcie pokazuje, gdzie stawia go obliczenie (długa
linia: zły punkt; prawy klik go usuwa), a żółty krzyżyk pokazuje, gdzie powinien
być partner nowego punktu. Dla punktów na niebie między zdjęciami robionymi
w odstępie minut zaznacz **punkty to gwiazdy**. **✔ Użyj punktów** tworzy parę:
zastępuje każdy inny wynik dla tych dwóch zdjęć, zostaje przy ponownym
dopasowaniu (**Dopasuj parę ponownie** ją zastępuje), udokładnienie nigdy jej nie odrzuca
i zapisuje się w projekcie.

Możesz też najpierw kliknąć kilka punktów na jednym zdjęciu, a potem te same
punkty na drugim, w tej samej kolejności: punkty bez pary są żółte i ponumerowane.
Punkty jeszcze nieużyte zostają, gdy zamkniesz edytor lub pokażesz inną parę (do
zamknięcia programu): otwórz ponownie te same dwa zdjęcia, a będą na miejscu.

**Twoje punkty decydują.** Tam, gdzie ustawione punkty nie zgadzają się z parami
znalezionymi automatycznie, zdjęcia idą za Twoimi punktami; pary automatyczne,
które są wtedy daleko, odrzuca udokładnienie (z włączonym **dopracuj**). Pasek
stanu podaje, jak dobrze pasują Twoje punkty. Jeśli zdjęcie leży w złym miejscu
i tam zostaje albo zamiast niego przesuwa się sąsiad, ustaw punkty między tym
zdjęciem a **dwoma** jego sąsiadami: jedna para nie powie, które z jej dwóch
zdjęć leży źle. Jeśli punkty nie pasują, choć każdy oznacza to samo na obu
zdjęciach, użyj **Odrzuć parę** na złej parze tych zdjęć.

### 4.4 Krok 3: projekcja

Zob. [Projekcje](#6-projekcje), jak wygląda każda z nich.

| Element | Znaczenie |
|---|---|
| **Menu projekcji** | 14 projekcji, zob. [Projekcje](#6-projekcje) |
| **Ogniskowa (× auto)** | Ogniskowa jest szacowana z dopasowań. Ten suwak ją skaluje. Jeśli panorama wygląda na ściśniętą lub rozciągniętą w poziomie, spróbuj wartości między 0,8 a 1,2. |
| **Odchylenie (°)** | Obraca całą panoramę w lewo lub w prawo: wybiera, który kierunek jest w środku. Przydatne w panoramach 360° (np. by umieścić centrum Drogi Mlecznej pośrodku zamiast przy krawędzi). Program ustawia je sam, gdy panorama nie obejmuje pełnego koła, a jeden z jej końców zostałby ucięty i pokazany przy drugiej krawędzi; wartość ustawiona przez ciebie zostaje. |
| **Pochylenie (°)** | Pochyla całą panoramę w górę lub w dół. Użyj, by **wyprostować wygięty horyzont** (np. gdy aparat był skierowany w dół). |
| **Przechył (°)** | Obraca całą panoramę. Użyj, by wypoziomować przekrzywiony horyzont. |
| *Dokładne ustawianie* | Odchylenie, pochylenie i przechył mają suwak, pole liczbowe i **◀ ▶**. Suwaki pochylenia i przechyłu są dokładne w pobliżu 0° (gdzie zwykle są poprawki) i zgrubne dalej. Przeciągaj pole liczbowe powoli, by zmieniać o 0,02° na piksel, albo kliknij i wpisz; dwukrotne kliknięcie ustawia 0°. **◀ ▶** zmieniają o 0,1° (z Shiftem o 1°). |
| **⟷ Automatyczny horyzont** | Znajduje horyzont w podglądzie i ustawia pochylenie i przechył tak, by był prosty (odchylenie zostaje). Zob. niżej. |
| **✎ Horyzont ręcznie** | Sam kliknij punkty wzdłuż horyzontu, potem **✔ Wypoziomuj horyzont**. Zob. niżej. |
| **⊙ Wyśrodkuj punkt** | Kliknij punkt panoramy: yaw i pitch obracają go na środek widoku; roll zostaje. Zob. niżej. |
| **Resetuj ogniskową / odchylenie / pochylenie / przechył** | Przywraca te cztery suwaki do wartości domyślnych. |

Tytuł widoku pokazuje rozmiar panoramy, ogniskową w pikselach, pole widzenia
zdjęcia odniesienia i typowy błąd wyrównania.

Te elementy od razu aktualizują podgląd (gdy podgląd już istnieje).

**Automatyczne prostowanie horyzontu.** Panorama rzadko wychodzi z prostym
horyzontem: gdy zdjęcie odniesienia celowało trochę w górę lub w dół, horyzont
wygina się w falę albo w literę U, a niewypoziomowany statyw go przechyla.
**⟷ Automatyczny horyzont** znajduje w podglądzie krawędź nieba (gdzie niebo
styka się z ziemią, kolumna po kolumnie), wygładza ją krzywą 4. rzędu
(pojedyncze drzewa, wzgórza i latarnie liczą się mniej) i obraca widok
(**pochylenie** i **przechył**; **odchylenie** zostaje), aż każdy jej punkt
jest na tej samej wysokości. Na sferze to dokładne: poziomy horyzont jest
prostą w panoramie walcowej, sferycznej, Merkatora, Hammera czy Mollweidego;
w prostoliniowej trafia na linię środkową, jedyne miejsce, gdzie jest tam
prosty. Znaleziony horyzont jest rysowany na zielono (z włączonymi
**nakładkami**), widać więc, jak się prostuje; pasek stanu podaje, o ile był
przesunięty. Cofnij (Ctrl+Z) przywraca dawne kąty. Krawędź nieba to sylwetka,
nie zawsze prawdziwy horyzont: w panoramie węższej niż 90° zbocze terenu
wyglądałoby jak przechylenie, dlatego przechył ponad 8° nie jest tam
stosowany. W panoramie szerszej niż 200° horyzont jest okręgiem wokół aparatu:
tam program bierze okrąg, na którym leżą przejścia od jasnego do ciemnego w
największej liczbie kolumn, więc jasna trawa czy droga poniżej sylwetki go nie
mylą.

**Ręczne zaznaczanie horyzontu.** Tam, gdzie sylwetka nie jest horyzontem
(wzgórza, miasto, mgła), **✎ Horyzont ręcznie** pozwala go zaznaczyć: kliknij
na panoramie 2 lub więcej punktów wzdłuż horyzontu, rozłożonych na jego
długości (prawy przycisk usuwa najbliższy). Przez punkty prowadzona jest krzywa
(4. rzędu; przez 4 punkty 3. rzędu); **✔ Wypoziomuj horyzont** (lub Enter)
poziomuje go jak wyżej, Esc anuluje.

**Wystarczą dwa punkty** dla horyzontu prostego, ale pochylonego: prosta przez nie ustawia roll; 4 lub więcej śledzi horyzont, który się wygina. **⊙ Wyśrodkuj punkt**: kliknij punkt panoramy (na horyzoncie, szczyt góry, budynek), a yaw i pitch obrócą widok tak, by trafił na środek, w widoku cylindrycznym lub sferycznym na wysokość horyzontu. **▦ Siatka** nad widokiem nakłada na niego siatkę prostych linii (tylko widok), by ocenić, czy horyzont i piony wyszły proste.

Oba są dostępne tylko tam, gdzie poziomy horyzont może być prosty:
prostoliniowe, walcowe, sferyczne, Merkatora, Hammera i Mollweidego, nie dla
małej planety, tunelu, rybiego oka, stereograficznego ani odwzorowań
poprzecznych.

### 4.5 Krok 4: składanie

| Element | Znaczenie |
|---|---|
| **Mieszanie** | *Zaawansowane.* **inteligentne** (domyślnie): mieszanie wielopasmowe z usuwaniem duchów. Drobne szczegóły pochodzą z jednego zdjęcia w każdym miejscu, więc nie ma podwójnych obrazów ludzi, świateł ani bliskich obiektów. Różnice jasności są mieszane w szerokiej strefie, więc nie ma twardych łączeń. Tam, gdzie zachodzące zdjęcia się nie zgadzają (coś się poruszyło), cały ten obszar pochodzi z jednego zdjęcia. **przenikanie**: zwykłe łagodne mieszanie; pokazuje duchy, gdzie coś się poruszyło. **szew**: każdy piksel z najbardziej centralnego zdjęcia; bez duchów, ale z twardymi łączeniami. **średnia**: zwykła średnia; głównie do sprawdzenia wyrównania. |
| **Rozmiar podglądu (px)** | *Zaawansowane.* Rozmiar podglądu (dłuższy bok). Większy jest ostrzejszy, ale wolniejszy. Przy powiększaniu szczegóły i tak są renderowane (zob. [Poruszanie się w widoku](#5-poruszanie-się-w-widoku)). |
| **Ekspozycja (EV)** | Rozjaśnia lub przyciemnia całą panoramę, od −3 do +8 EV (+1 EV = dwa razy jaśniej). Ciemne panoramy astro często potrzebują +1,5 do +4. |
| **Jasność (zazn.)** | *Zaawansowane → Popraw jedno zdjęcie.* Współczynnik jasności **zaznaczonych** zdjęć. |
| **pokaż niepołączone zdjęcia** | Nad obrazem, tylko gdy jakieś zdjęcia nie są połączone. Pokazuje je w rzędzie pod panoramą, do ręcznego rozmieszczenia; dopóki są pokazane, są też w zapisanym pliku. |
| **Automatyczna ekspozycja** | Ustawia **Ekspozycję** z bieżącego podglądu: typowa jasność na średnią szarość, bez przepalania więcej niż najjaśniejszych 0,5 % (gwiazdy, lampy). |
| **Wyrównaj** | Sprawia, że zdjęcia są równie jasne i tego samego koloru tam, gdzie się nakładają: współczynniki jasności i koloru dla każdego zdjęcia, mierzone na całych nakładających się obszarach, także na gładkim niebie (przepalone miejsca i przesuwające się chmury się nie liczą). Telefony zmieniają ekspozycję i balans bieli z ujęcia na ujęcie, co widać jako niebo w plamy. **po dopasowaniu** (na początku zaznaczone) robi to samo po każdym dopasowaniu, z wyjątkiem zdjęć nocnego nieba, gdzie **◌ Winietowanie** robi to lepiej. **↺ Jak zrobione** usuwa współczynniki. |
| **◌ Winietowanie** | Mierzy w nakładkach ciemniejsze rogi zdjęć (winietowanie) razem z jasnością każdego zdjęcia i usuwa jedno i drugie: bez pasów na czystym niebieskim lub nocnym niebie tam, gdzie zdjęcia się stykają. Jeden spadek dla wszystkich zdjęć (jeden obiektyw). Ponowne kliknięcie wyłącza; zapisuje się w projekcie. **Winietowanie: rogi ciemniejsze (EV)** (Zaawansowane) poniżej ustawia wielkość ręcznie, także bez pomiaru (wtedy prosty spadek); **Winietowanie ±** w *Popraw wybrane zdjęcie* zmienia udział jednego zdjęcia (−1 brak, +1 podwójnie). **Gradienty w każdym zdjęciu** (włączone) mierzą też własny gradient każdego zdjęcia, jedną stronę jaśniejszą od drugiej, i go usuwają: dla szwów tam, gdzie niebo pojaśniało z jednej strony podczas robienia panoramy (miasto, świt, Księżyc), dla odblasku albo obiektywu ciemniejszego z jednej strony. Usuwane jest tylko to, czym zdjęcia się różnią; własny gradient nieba zostaje (dla późniejszej ekstrakcji tła). Linia stanu podaje największy znaleziony gradient. |
| **Resetuj przesunięcia** | Cofa wszystkie ręczne przesunięcia. |
| **Automatyczne kadrowanie** | Przycina panoramę do największego prostokąta całkowicie pokrytego zdjęciami, więc znikają czarne, postrzępione brzegi. Podgląd pokazuje wtedy przycięty wynik, a **⬇ Zapisz panoramę…** go zapisuje. Pasek stanu podaje, ile panoramy zostaje. Najpierw wyprostuj horyzont (pochylenie, przechył); wygięta panorama zostawia tylko wąski prostokąt. |
| **Usuń kadrowanie** | Usuwa kadrowanie. Kadrowanie znika też samo, gdy zmienisz coś, co przesuwa zdjęcia (projekcja, ogniskowa, odchylenie, pochylenie, przechył, przesunięcia, dopasowanie). |
| **✂ Kadruj** (nad widokiem) | Zaznacz część panoramy, która zostaje: przeciągnij ramkę, dopasuj ją krawędziami lub rogami, przeciągnij wewnątrz, by ją przesunąć, i kliknij **✂ Kadrowanie: gotowe** (Esc anuluje). Liczona i zapisywana jest tylko ta część: duża panorama potrzebuje mniej pamięci, a do samego kadrowania nie trzeba karty Obróbka. Usuwa się je jak automatyczne kadrowanie; znika przy zmianie geometrii. |
| **⬇ Zapisz i obrób…** (ramka w prawym dolnym rogu) | Zapisuje panoramę, a potem otwiera ją w karcie Obróbka. |
| **◧ Wypełnij puste miejsca** (krok 4) | Wypełnia puste rogi i krawędzie wymyślonym niebem i ziemią (autouzupełnianie), zob. niżej. |
| **Przesuń zaznaczone ← ↑ ↓ →** | *Zaawansowane → Popraw jedno zdjęcie.* Przesuwa bieżące zdjęcie o jeden piksel podglądu (zob. niżej). |
| **Popraw wybrane zdjęcie** | *Zaawansowane → Popraw jedno zdjęcie.* Ręcznie obraca wybrane zdjęcie wokół jego środka i dodaje do jego dystorsji obiektywu (k1, k2), zob. niżej. |

W widoku **Panorama** rysowany i numerowany jest obrys każdego zdjęcia:

- **gruba pomarańczowa linia**: bieżące zdjęcie
- **jasnoniebieska przerywana**: inne zaznaczone zdjęcia
- **turkusowy zygzak**: zdjęcie odniesienia
- **cienka biała**: pozostałe zdjęcia
- **żółte linie** od środka do środka: połączenia użyte do rozmieszczenia zdjęć

Wyłącz je przyciskiem **nakładki** na pasku narzędzi, by zobaczyć samą
panoramę.

**Kliknij wewnątrz obrysu**, by zaznaczyć to zdjęcie (działa też z wyłączonymi
nakładkami).

**Ręczne przesuwanie zdjęć:** przytrzymaj **Ctrl** i przeciągnij zdjęcie albo
użyj strzałek lub przycisków przesuwania. Zdjęcie przesuwa się razem ze
zdjęciami do niego dołączonymi dalej od odniesienia (wzdłuż żółtych połączeń).
Zdjęcie odniesienia się nie rusza; do przesunięcia wszystkiego użyj pochylenia
i przechyłu.

**Poprawianie jednego zdjęcia.** **Popraw wybrane zdjęcie** (pod przyciskami
przesuwania) obraca wybrane zdjęcie wokół jego własnego środka (**Obrót (°)**),
dla zdjęcia lekko obróconego względem sąsiednich, i dodaje do jego dystorsji
obiektywu: **Dystorsja k1 +** wygina proste linie (− beczka, + poduszka),
**Dystorsja k2 +** działa głównie w rogach; ze znakiem przeciwnym do k1 poprawia
falistą dystorsję. Poniżej widać wartości znalezione przez dopracowanie.
Poprawki dotyczą wszystkich wybranych zdjęć; **Dystorsja dla wszystkich zdjęć**
daje każdemu zdjęciu te same k1 i k2 (jeden obiektyw), **Wyzeruj** je usuwa.
Można je cofnąć, zapisują się w projekcie, a nowe dopracowanie je zachowuje.

**Maski zdjęć źródłowych.** Tam, gdzie łączenie wybiera złe zdjęcie (drzewo
lub osoba, które się poruszyły, samochód, duch), wskaż, którego użyć: **✐ Maski
zdjęć** nad widokiem. Shift+klik na panoramie wybiera zdjęcie pod kursorem
(kolejny Shift+klik: następne zdjęcie w tym miejscu; jego obrys rysowany jest
jego kolorem), albo wpisz jego numer. Potem lewym przyciskiem zamaluj, gdzie to
zdjęcie ma być użyte; prawy wymazuje. Każde zdjęcie ma własną maskę, więc
maluj tyle zdjęć, ile trzeba (wiersz pod przyciskami je wymienia; ✕ usuwa
jedną). Maski są pokazane w kolorze i ponumerowane, podgląd odświeża się po
każdym pociągnięciu, a krawędź jest miękka, więc zmiana nie ma szwu. Maski
należą do zdjęcia (zostają na miejscu przy zmianie projekcji czy kadrowania),
można je cofnąć i zapisują się w projekcie.

**Wypełnianie pustych miejsc (autouzupełnianie).** **◧ Wypełnij puste
miejsca** w kroku 4 wypełnia części prostokąta, których nie pokrywa żadne
zdjęcie (puste rogi i krawędzie; wewnątrz ramki kadrowania, jeśli jest),
wymyśloną treścią przedłużającą otoczenie, jak robi to Microsoft ICE: niebo
ciągnie się dalej ze swoją jasnością i kolorem, z gwiazdami i ziarnem
skopiowanymi ze zdjęć, ziemia ze swoją trawą. Każda mała część pustego miejsca
bierze najbardziej podobny fragment zdjęć, od zgrubnego do dokładnego, a w
pełnej rozdzielczości dokopiowuje się sfotografowany detal. Podgląd to pokazuje,
a zapis robi to w pełnej rozdzielczości (komunikat podaje, jaka część została
dorobiona). Nadaje się do nieba, którego u góry jest trochę za mało, lub do
postrzępionej krawędzi; duże puste miejsce staje się wiarygodnym, ale
wymyślonym niebem. To jest wymyślone: sprawdź przed publikacją i zaznacz to tam,
gdzie ma to znaczenie (konkursy, nauka). Dopóki jest włączone, mówi o tym pomarańczowa linia nad widokiem, a plik FITS lub XISF nie dostaje współrzędnych nieba (wymyślone gwiazdy nie są prawdziwe).

### 4.6 Krok 5: rozciąganie

Ten krok jest widoczny w trybie Noc (także przy włączonym **Prostym**).

Zdjęcia astronomiczne (i ciemne wywołania RAW) są zwykle **liniowe**:
interesujące szczegóły leżą w kilku najciemniejszych procentach zakresu
jasności, a obraz wygląda na prawie czarny. Rozciąganie histogramu czyni je
widocznymi.

| Element | Znaczenie |
|---|---|
| **Histogram** | Rozkład jasności podglądu panoramy (w widoku Panorama) lub bieżącego zdjęcia (w pozostałych widokach), w skali logarytmicznej. **Niebieska linia** oznacza punkt czerni, **biała linia** punkt bieli, a **pomarańczowa krzywa** pokazuje, jak jasność wejściowa (od lewej do prawej) przechodzi w wyjściową (od dołu do góry). |
| **Punkt czerni** | Wszystko o tej jasności lub ciemniejsze staje się czarne. Ustaw go tuż pod tłem nieba (lewa krawędź głównego szczytu histogramu). |
| **Półtony** | Rozjaśnia (mniejsze wartości) lub przyciemnia (większe wartości) półtony bez obcinania. 0,5 jest neutralne. Zdjęcia deep-sky zwykle potrzebują 0,005–0,05. |
| **Punkt bieli** | Wszystko o tej jasności lub jaśniejsze staje się białe. |
| **Automatyczne rozciągnięcie** | Ustawia wszystkie trzy z bieżącego histogramu: punkt czerni tuż pod tłem nieba, półtony tak, by tło wypadło na około 25 % szarości (ten sam pomysł co automatyczne rozciąganie ekranowe w PixInsight). |
| **Resetuj rozciąganie** | Powrót do braku rozciągania (0 / 0,5 / 1). |

- Rozciąganie zmienia tylko sposób **pokazywania** zdjęć i zapisu panoramy jako
  TIFF, PNG lub JPEG. Dopasowanie zawsze działa na oryginalnych danych.
- **Pliki FITS** dostają przy wczytaniu automatyczne rozciągnięcie do
  podglądu, liczone ze wszystkich wczytanych obrazów FITS razem.
- Zmiana rozciągania jest natychmiastowa: nic nie trzeba przeliczać.
- **Ekspozycja** jest stosowana przed rozciąganiem.

**Widok: co widzisz i co zostanie zapisane.** **Widok** nad podglądem
wybiera, jak panorama jest pokazana na ekranie. **Jak zostanie zapisany** (domyślnie) pokazuje
to, co zapisze **Zapisz panoramę…**: rozciągnięty obraz albo, gdy plik dostanie dane
liniowe, te dane rozjaśnione tylko na ekranie. Pozostałe pozycje to tryby
wyświetlania z Sirila: *Liniowy*, *Logarytm*, *Pierwiastek*, *Kwadrat*,
*Asinh*, *AutoStretch* lub *Wyrównanie histogramu*, z suwakami **Low** i
**High**: wartości poniżej Low są czarne, powyżej High białe (dla słabych danych
liniowych spróbuj High około 0,01–0,1; ↺ je przywraca). Zmieniają tylko ekran,
nigdy plik, a obok zostaje pomarańczowa uwaga **tylko widok**; zmiany rozciągania nie
są w nich widoczne, więc rozciąganie oceniaj w **Jak zostanie zapisany**. W trybie Nocnym linia
pod paskiem narzędzi mówi, co będzie w pliku. Jeśli będą w nim dane liniowe,
**5 · Rozciąganie** jest wyszarzone, bo rozciągania nie byłoby w pliku: wybierz **Rozciągnięty (do oglądania)**
nad **Zapisz panoramę…**, by zapisać rozciągnięty. Zobacz *Co widzisz i co zostanie
zapisane* w rozdziale 13. Wynik stackowania gwiazd i karta Obróbka końcowa
mają to samo menu.

### 4.7 Cofanie, ponawianie i projekty

**Cofanie / ponawianie:** **↶** i **↷** nad widokiem albo
**Ctrl+Z** i **Ctrl+Y** (także **Ctrl+Shift+Z**). Pasek stanu mówi, co cofnięto,
np. *„Cofnięto: Pochylenie (°) 0 → 10”*.

- Można cofnąć: każdy suwak, menu i przełącznik ustawień; dodawanie, usuwanie
  i zmianę kolejności zdjęć; wyniki dopasowania (Dopasuj, Dopasuj ponownie,
  Odrzuć); zdjęcie odniesienia; ręczne przesunięcia; jasność; automatyczne
  kadrowanie.
- Przeciągnięcie suwaka to **jeden** krok, niezależnie od tego, jak długo
  przeciągasz. Zmiany dwóch różnych elementów to zawsze dwa kroki.
- Usunięte zdjęcia są trzymane w pamięci do cofnięcia, więc wracają od razu,
  razem z wynikami dopasowania.
- Pamiętanych jest ostatnie 100 kroków. Nie da się cofnąć: tego, co dotyczy
  tylko widoku (powiększenie, który widok jest pokazany, nakładki), **RAW
  przez** i **RAW w połowie rozmiaru** oraz zapisu plików.

**Projekty:** **⬇ Zapisz projekt…** (na górze lewej kolumny) zapisuje plik
projektu z rozszerzeniem **`.ppr`**. **⇪ Otwórz projekt…** wczytuje go z
powrotem. Można też wpisać ścieżkę pliku `.ppr` w pole ścieżki i nacisnąć
Enter albo uruchomić z nim program: `panostitch moja_pano.ppr`. Projekty zapisane starszymi wersjami
(`.panoproj`) nadal się otwierają, a przy zapisie zachowują swoją nazwę.

Projekt przechowuje:

- zdjęcia (pełną ścieżkę i ścieżkę względną wobec pliku projektu)
- wszystkie ustawienia: suwaki, menu, przełączniki, w tym rozciąganie
- wyniki dopasowania, więc nic nie trzeba dopasowywać od nowa
- ręczne przesunięcia, współczynniki jasności, zdjęcie odniesienia i
  kadrowanie
- **RAW przez** i **RAW w połowie rozmiaru**, żeby zdjęcia wczytywały się tak
  samo

**Nie** zawiera samych zdjęć; są wczytywane z ich plików. Jeśli przeniesiesz
zdjęcia razem z plikiem projektu (np. cały folder), nadal zostaną znalezione
przez ścieżkę względną. Brakujące pliki są zgłaszane i pomijane.

Ustawienia są w pliku czytelnym tekstem (format TOML); punkty dopasowań są
spakowane i zajmują około 15 kB na zdjęcie. Projekty zapisane przed wersją 0.6
otwierają się jak dotąd, a po ponownym zapisaniu są mniejsze. Wersja 0.5 otworzy
projekt z wersji 0.6, ale dopasuje zdjęcia od nowa.

---

## 5. Poruszanie się w widoku

| Czynność | Mysz | Klawiatura | Przycisk |
|---|---|---|---|
| Przesuwanie | przeciąganie **lewym** przyciskiem | strzałki (widoki Obraz i Para) | |
| Powiększenie | kółko w górę | `+` | **Pokaż ▾ +** |
| Pomniejszenie | kółko w dół | `-` | **Pokaż ▾ −** |
| Reset powiększenia | | `F`, `0` lub `Home` | **Dopasuj** |
| Zaznaczenie zdjęcia (widok Panorama) | klik wewnątrz jego obrysu | | |
| Pokaż / ukryj obrysy, numery, połączenia | | | przełącznik **nakładki** |
| Przesunięcie zdjęcia (widok Panorama) | **Ctrl + przeciąganie** | strzałki (`Shift` = 10 kroków) | **← ↑ ↓ →** |
| Cofnij | | `Ctrl+Z` | **↶** |
| Ponów | | `Ctrl+Y` lub `Ctrl+Shift+Z` | **↷ Ponów** |

Przyciski **Obraz + punkty**, **Dopasowania par** i **Panorama** przełączają
między trzema widokami.

**Inne skróty** (najedź na przycisk, by zobaczyć jego skrót):

| Klawisze | Łączenie panoram | Stackowanie gwiazd |
|---|---|---|
| `Ctrl+Enter` | **▶ Wykonaj wszystkie kroki** | **▶ Start** |
| `P` / `Ctrl+P` | `P`: **◐ Podgląd** | `Ctrl+P`: **◐ Szybki podgląd** |
| `Ctrl+S` | zapisz projekt (od razu do otwartego pliku; za pierwszym razem pyta o nazwę) | tak samo |
| `Ctrl+Shift+S` | **⬇ Zapisz panoramę…** | |
| `Ctrl+O` | **⇪ Otwórz projekt…** | tak samo |
| `Esc` | | anuluj trwające stackowanie |
| `F` | dopasuj obraz do widoku | tak samo |
| `F1` | ten podręcznik, w rozdziale karty | tak samo |

W macOS używaj `Cmd` zamiast `Ctrl`.

**Zamknięcie okna** najpierw pyta, jeśli trwa stackowanie albo praca w karcie
nie jest zapisana w pliku projektu. Możesz wtedy zapisać projekt, zamknąć mimo
to albo anulować.

**Ostre powiększenie:** podgląd to pomniejszony obraz. Gdy powiększysz
panoramę i chwilę poczekasz, widoczny obszar jest renderowany ponownie w
rozdzielczości ekranu z oryginalnych zdjęć, by można było sprawdzić drobne
szczegóły i łączenia.

---

## 6. Projekcje

Panorama obejmuje więcej, niż może pokazać płaskie zdjęcie, więc program musi
*rzutować* widok na płaski obraz. Każda projekcja coś zniekształca:

| Projekcja | Wygląda jak | Najlepsza do | Ograniczenia |
|---|---|---|---|
| **prostoliniowa** | zwykłe zdjęcie: proste zostają proste | wąskie panoramy (do ~100°), architektura, mozaiki z teleskopu | brzegi skrajnie się rozciągają, gdy widok się poszerza |
| **cylindryczna** | poziome proste się wyginają, pionowe zostają pionowe | większość poziomych panoram | nie do wysokich widoków (góra i dół się rozciągają) |
| **sferyczna** (równoprostokątna) | jak cylindryczna, z mniejszym rozciąganiem w pionie | bardzo szerokie lub 360° panoramy, przeglądarki panoram | proste się wyginają |
| **Mercator** | pomiędzy cylindryczną a sferyczną | szerokie panoramy z pewną wysokością | rozciąga przy górze i dole |
| **stereograficzna** | jak rybie oko, zachowuje okrągłe kształty | bardzo szerokie pola widzenia, ujęcia kreatywne | silna krzywizna |
| **cylindryczna poprzeczna** | cylindryczna położona na boku: pionowe linie się wyginają, poziome zostają proste | **pionowe panoramy** (od horyzontu do zenitu), stojący łuk Drogi Mlecznej | nie do szerokich poziomych ujęć (zawijają się przez górną i dolną krawędź) |
| **Mercator poprzeczny** | jak cylindryczna poprzeczna, mniej rozciągnięta na boki | pionowe panoramy z pewną szerokością | jak wyżej |
| **rybie oko** (równoodległościowe) | okrągły obraz, odległość od środka proporcjonalna do kąta | **widoki całego nieba**: przechyl Pochyleniem tak, by zenit był w środku | ściśnięte brzegi |
| **rybie oko równopowierzchniowe** | okrągły obraz zachowujący proporcje powierzchni | widoki całego nieba, tak jak wygląda większość rybich oczu | brzegi jeszcze bardziej ściśnięte |
| **mała planeta** | ziemia w środku, niebo wokół jako pierścień | panoramy 360° z ziemią, kreatywnie | wymaga panoramy sięgającej daleko w dół |
| **tunel** | niebo w środku, horyzont wokół | nocne niebo 360°, ślady gwiazd, drzewa od dołu | wymaga panoramy sięgającej daleko w górę |
| **ortograficzna** | kula ziemska widziana z zewnątrz | kreatywnie; pokazuje połowę sfery | brzegi bardzo ściśnięte |
| **Hammer** (Hammer–Aitoff) | owalna mapa całej sfery z poprawnymi proporcjami powierzchni | panoramy pełnej sfery w jednym obrazie, mapy całego nieba | kształty zniekształcone przy brzegach |
| **Mollweide** | owalna mapa równopowierzchniowa, bardziej płaska przy biegunach | jak Hammer; klasyczna mapa całego nieba w astronomii | kształty zniekształcone przy brzegach |

Jeśli horyzont wygląda jak uśmiech lub grymas, ustaw **Pochylenie (°)**. Jeśli
jest przekrzywiony, ustaw **Przechył (°)**. **Odchylenie (°)** obraca widok na
boki. W widokach rybiego oka, małej planety i tunelu pochylenie decyduje, co
jest w środku.

---

## 7. Wskazówki dla dobrych panoram

- **Nakładaj** sąsiednie ujęcia o 30–50 %, także między rzędami. Dla mozaik z
  teleskopu zwykle wystarcza 15–25 %.
- **Obracaj aparat** wokół obiektywu, nie wokół siebie. Używaj statywu, jeśli
  możesz, najlepiej z głowicą panoramiczną.
- **Zablokuj ekspozycję, balans bieli i ostrość** (tryb ręczny), żeby
  wszystkie klatki pasowały.
- **Zaklej pierścień zoomu** przy nocnych panoramach: skierowany w górę zoom
  może się przesunąć. PanoStitch sobie z tym radzi, ale stała ogniskowa
  dopasowuje się najlepiej.
- Unikaj ruchomych obiektów w obszarach zakładki albo uchwyć je tylko na
  jednej klatce.
- **Trzymaj aparat w poziomie.** Przechylony aparat wygina horyzont (poprawia
  się to pochyleniem i przechyłem).
- Przy długich seriach najpierw sprawdź wynik z włączonym **RAW w połowie
  rozmiaru**.
- Nie zapisuj wyniku w folderze zdjęć źródłowych, jeśli wczytujesz zdjęcia
  folderem. Pliki o nazwie `panorama…` są pomijane, ale inne nazwy nie.

---

## 8. Stackowanie gwiazd

Karta **Stackowanie gwiazd (krajobraz / ślady)** (w trybie Noc) łączy wiele
ekspozycji tej samej sceny w jeden obraz: niebo o niskim szumie z ostrymi
gwiazdami albo ślady gwiazd. Jest zrobiona do astrofotografii krajobrazowej:
aparat stoi na statywie, niebo przesuwa się między klatkami, pierwszy plan
nie.

Działa jak Sequator, z tym, czego Sequatorowi brakuje: biasy i flat darki,
32-bitowy wynik liniowy, osobne zdjęcie pierwszego planu, ślady gwiazd bez
przerw, automatyczne wykrywanie nieba i żadnej czarnej skrzynki: każda klatka
jest mierzona i oceniana, wykres pokazuje pomiary, a dziennik wymienia każdy
krok z tym, co zrobił i ile trwał.

```
┌──────────────────────┬───────────────────────────────────┬─────────────────────────┐
│ Zdjęcia              │ [Klatka bazowa] [Wynik]           │ Po stackowaniu          │
│  Lighty              │ [Raport klatek]                   │  Tło, Kolory            │
│  Klatka bazowa       │                                   │  Szum koloru            │
│  ▸ Darki, flaty …    │   klatka bazowa (tu rysuje się    │  Zanieczyszcz. światłem │
│  Dodaj Usuń          │   niebo), wynik jak w pliku,      │  Jasność, Ton …         │
│  opcje grupy         │   lub raport klatek               │                         │
│                      │                                   │ ── zawsze widoczne ──   │
│ Co zrobić            │                                   │ Zapisz jako nazwa typ   │
│  Ustawienie          │                                   │ [Folder…]               │
│  Kompozycja          │                                   │ co będzie w pliku       │
│  Obszar nieba        │                                   │ [Podgląd] [Start]       │
│  ▸ Zaawansowane      │ wiersz stanu                      │ [Zapisz wynik…]         │
└──────────────────────┴───────────────────────────────────┴─────────────────────────┘
```

**Kliknij wpis** na liście wejść lub liście ustawień: pod listami pojawią się
jego opcje i objaśnienie.

**Ustawienia** (nad listą ustawień) ustawiają wszystko dla typowego tematu
jednym kliknięciem: **Krajobraz z Drogą Mleczną** (zamrożona ziemia, niebo
wykrywane automatycznie, korekcja dystorsji, zanieczyszczenie światłem),
**Ślady gwiazd** (wypełnione przerwy) i **Deep sky (teleskop)** (całe niebo,
ekstrakcja tła, kalibracja kolorów, automatyczne rozciąganie). Każde
ustawienie można dalej zmieniać. W trakcie przebiegu pasek postępu pod
widokiem pokazuje krok, upływający czas i szacowany pozostały czas. Po
zakończeniu u góry prawego panelu pojawia się mały **raport**: ile klatek
zestackowano z ilu (z pominiętymi i wykluczonymi), klatki kalibracyjne, ile to
trwało, rozmiar wyniku i zapisany plik z jego rozmiarem albo co poszło źle.
× go zamyka.

### 8.1 Szybki start

1. Zaznacz **Lighty**, kliknij **Dodaj…** i wybierz zdjęcia gwiazd (albo wpisz
   ścieżkę pliku lub folderu w pole ścieżki i naciśnij Enter).
2. Zaznacz **Obszar nieba**, wybierz **Linia graniczna** i przeciągnij linię
   wzdłuż horyzontu w widoku klatki bazowej albo kliknij **◎ Wykryj niebo** i
   popraw maskę pędzlem. Gwiazdy są szukane tylko na niebie.
3. Kliknij **◐ Szybki podgląd**: mały, szybki wynik z najwyżej 10 klatek, do
   sprawdzenia ustawień. Nic nie jest zapisywane.
4. Spójrz na ramkę w prawym dolnym rogu, która jest zawsze widoczna: w **Zapisz
   jako** wpisz nazwę pliku (lub całą ścieżkę) albo wybierz jedną z
   proponowanych nazw z listy obok, wybierz typ pliku z drugiej listy, a folder
   przyciskiem **Folder…** (domyślnie: `stacked.tif` obok pierwszego zdjęcia
   gwiazd). Jeśli plik już istnieje, nowy nazywa się `stacked_2.tif`, a ramka o
   tym mówi (**zastąp go** zapisuje na miejsce starego). Nazwa, którą sam
   wpiszesz lub wybierzesz, zostaje, z ostrzeżeniem, jeśli już istnieje;
   **następna wolna nazwa** dodaje numer. Tak samo jest w każdej karcie. Jedno zdanie mówi, co będzie w pliku. Gdy na klatki brakuje
   miejsca, pojawia się pomarańczowy wiersz (⚠); ile go potrzebują, widać po
   zatrzymaniu myszy na **▶ Start**. Potem kliknij **▶ Start**.
5. Ustaw obróbkę po prawej; wynik aktualizuje się od razu. Kliknij
   **⬇ Zapisz wynik…**, by zapisać go ponownie z nowymi ustawieniami. Gdy wynik nie jest już
   tym, co jest w pliku, obok przycisku pojawia się *zmieniony od zapisania*.

### 8.2 Pliki wejściowe

| Wpis | Co sfotografować |
|---|---|
| **Lighty** (*Zdjęcia gwiazd* w trybie prostym) | Ujęcia nieba: ta sama ogniskowa, przysłona i ekspozycja. Najlepszy jest RAW; TIFF, FITS lub XISF tylko, jeśli dane są wciąż liniowe (nieedytowane). **Normalizacja** i **Usuń gradient każdej klatki**: zob. pod tabelą. |
| **Klatka bazowa** (*Zdjęcie bazowe* w trybie prostym) | Klatka, do której wyrównywane są pozostałe. Puste = środkowy light. Wybierz inną z listy obok **Klatka bazowa** albo wybierz light z jego listy i kliknij **Użyj jako bazowej**. |
| **Darki** (*Zdjęcia szumu* w trybie prostym) | Ciemne klatki: dekielek na obiektywie, to samo ISO i czas, zrobione tuż przed zdjęciami gwiazd lub po nich. Usuwają szum termiczny i gorące piksele. |
| **Biasy** (*Zdjęcia bias* w trybie prostym) | Najkrótszy czas, dekielek na obiektywie, to samo ISO. |
| **Flaty** (*Zdjęcia winietowania* w trybie prostym) | Klatki flat: równomiernie oświetlona biała powierzchnia, ta sama ogniskowa i przysłona. Korygują ciemniejsze rogi i cienie kurzu. |
| **Flat darki** (*Zdjęcia flat dark* w trybie prostym) | Darki do flatów: to samo ISO i czas co flaty. |
| **Zdjęcie pierwszego planu** | Opcjonalne: jedno ujęcie ziemi z tego samego miejsca statywu – o niebieskiej godzinie, z długim czasem lub niskim ISO. Zastępuje (zaszumiony, ciemny) stackowany pierwszy plan pod obszarem nieba. **Dopasuj jasność do stackowanej ziemi** skaluje je do stackowanej ziemi; **Ekspozycja (EV)** rozjaśnia lub przyciemnia je od tego punktu. Wymaga obszaru nieba. |
| **Wynik** | Ustawiany w wierszu **Zapisz jako**: nazwa, typ i folder. `.tif` / `.png` (16 bitów), `.jpg` (8 bitów) lub `.fits` / `.xisf` (32-bitowe liczby zmiennoprzecinkowe, liniowo, do dalszej obróbki w Sirilu, PixInsight itp.). |

**Zdjęcia pionowe** (aparat obrócony) są składane pionowo: po odjęciu darków i
flatów (te wymagają orientacji matrycy) każda klatka jest obracana tak, jak
aparat zapisał przy klatce bazowej. Podgląd, rysowany obszar nieba i zapisany
stos są pionowe. Projekt lub ustawienia zapisane przed wersją 0.4.1 z ręcznie
narysowanym obszarem nieba zachowują starą (obróconą na bok) orientację, żeby
narysowana linia nadal pasowała.

Wszystkie klatki kalibracyjne są opcjonalne. Nawet kilka darków bardzo pomaga
przy wysokim ISO.

**Normalizacja** dopasowuje niebo każdej klatki do klatki bazowej przed
połączeniem klatek: *Addytywna* przesuwa poziom każdej klatki (dla tła, które
się zmienia: zanieczyszczenie światłem, Księżyc, zmierzch), *Multiplikatywna*
go skaluje (dla innych ekspozycji lub nocy; dawne *Ujednolić ekspozycję*),
*Addytywna ze skalowaniem* przesuwa go i skaluje do rozrzutu klatki bazowej,
jak domyślnie robi Siril przy stackowaniu z odrzucaniem. **Usuń gradient każdej
klatki** przed stackowaniem dopasowuje do nieba każdej klatki płaszczyznę
(gradient pierwszego rzędu, jak *subsky 1* w Sirilu) i ją odejmuje, zachowując
poziom: na zanieczyszczenie światłem zmieniające się z klatki na klatkę,
którego obraz po stackowaniu już by się nie pozbył. Gwiazdy i obiekty są
pomijane w dopasowaniu; w krajobrazach poprawiany jest tylko obszar nieba.

**Listy plików:** każda grupa pokazuje swoje pliki na liście obok swojej nazwy,
więc setki lightów nie wymagają przewijania. Wybierz tam plik, by zobaczyć go
w podglądzie; **Usuń** i **Użyj jako bazowej** działają na tym pliku,
**Wyczyść** opróżnia całą grupę.

**Zaszumione flaty** (za mało ich albo za ciemne w jednym kolorze, np. przy
niebieskim źródle światła) są automatycznie wygładzane; dziennik o tym mówi i
podaje, jak bardzo były zaszumione. Inaczej ich szum odcisnąłby się na każdej
klatce i zamienił w drobne smugi, gdy gwiazdy dryfują.

**Pliki tymczasowe:** dla obrazów pośrednich nie są zapisywane żadne. Klatki są
trzymane w pamięci albo, jeśli zajmują więcej niż połowę wolnej pamięci, w
jednym pliku tymczasowym w folderze wyniku, usuwanym zaraz po zakończeniu
przebiegu (nie widać go nawet w trakcie). Dziennik mówi, która opcja została
użyta. Jeśli miejsca nie wystarczy, przebieg zatrzymuje się z komunikatem
przed startem: włącz **Połowa rozmiaru** (ćwierć miejsca) albo zapisz wynik na
dysku z większą ilością wolnego miejsca. Mastery (dark, bias, flat) też nie są
zapisywane.

**Darki, flaty, biasy i zdjęcie pierwszego planu** są zwinięte pod **Darki,
flaty, pierwszy plan**, z liczbą plików w tytule; grupa otwiera się sama, gdy
dodasz takie pliki. **Normalizacja** i **Usuń gradient każdej klatki** są
zwinięte pod **Wyrównanie klatek**, pod lightami.

### 8.3 Ustawienia

**Kompozycja** i **Obszar nieba** są zawsze widoczne; pozostałe ustawienia są w **Zaawansowane ▸**.
| Ustawienie | Co robi |
|---|---|
| **Kompozycja** | **Wyrównaj gwiazdy**: klatki są wyrównywane do gwiazd i łączone. **Akumulacja** je uśrednia; **Wybierz najlepsze piksele** (domyślnie) odrzuca wartości odstające (samoloty, satelity); **Zamroź ziemię** wyrównuje tylko niebo, więc niebo i pierwszy plan zostają ostre (wymaga obszaru nieba); **Tylko wyrównaj** tylko zapisuje wyrównane klatki. **Ślady gwiazd**: bez wyrównania, niebo zachowuje najjaśniejszą wartość każdego piksela. **Zanikanie śladów**: **Pojawianie** (ślady zaczynają się słabo, efekt ruchu z Sequatora), **Zanikanie** lub **Oba końce** (zwężenie jak u komety). **Wypełnij przerwy między klatkami**: krótkie przerwy interwału aparatu są wypełniane wzdłuż zmierzonego ruchu gwiazd, więc ślady są ciągłymi liniami zamiast kresek. |
| **Obszar nieba** | Gdzie jest niebo. **Całe niebo**: cała klatka to niebo (bez pierwszego planu, np. ujęcia przez teleskop lub deep sky). **Linia graniczna**: przeciągnij linię wzdłuż horyzontu. **Gradient**: linia plus łagodne przejście. **Nieregularna maska**: maluj niebo lewym przyciskiem myszy, wymazuj prawym; **Rozmiar pędzla** (suwak lub kółko myszy). **◎ Wykryj niebo** maluje pierwszą maskę na podstawie jasności i gwiazd – w przybliżeniu, więc ją sprawdź i popraw pędzlem. Krawędź maski jest lekko zmiękczona, tylko wewnątrz nieba, więc pierwszy plan nic z nieba nie dostaje (bez poświat wzdłuż horyzontu). **Pokaż wykryte gwiazdy** zakreśla gwiazdy, które ostatni przebieg znalazł w pokazanej klatce. |
| **Sigma clipping** | Jak surowo usuwane są wartości odstające (dolny / górny × σ). Zwykle 2–3; niżej usuwa więcej, ale zostawia więcej szumu. Wymaga co najmniej 4 klatek, najlepiej 10+. |
| **Odrzucanie klatek** | Pomija klatki wyraźnie gorsze od typowej: chmury lub rosa (słabsze gwiazdy), mało gwiazd, rozmyte lub wydłużone gwiazdy (ostrość, wiatr, potrącony statyw). |
| **Konwersja RAW** | Balans bieli (z aparatu, średnia obrazu, światło dzienne), demozaikowanie (domyślnie AHD; DHT lub AAHD często dają mniej szumu kolorowego przy wysokim ISO) i **Połowa rozmiaru** (4× mniej pikseli, dużo szybciej). **Ignoruj orientację EXIF** składa klatki tak, jak zapisała je matryca, zamiast obracać je według znacznika klatki bazowej: tylko dla zestawu ze złymi lub mieszanymi znacznikami (np. aparat skierowany prosto w górę), i przed narysowaniem obszaru nieba. |
| **Redukuj szum dynamiczny** | Znajduje i usuwa gorące piksele bez darków. |
| **Usuń gorące piksele** | Pod listą klatek light, tylko dopóki nie wczytano darków (domyślnie włączone). Rozwiązanie awaryjne dla klatek bez darków, biasów i flatów: wyrównanie klatek zamienia każdy gorący piksel w krótką kolorową kreskę. To, co odstaje w tym samym miejscu na większości klatek (gwiazdy przesuwają się między nimi), zostaje usunięte z każdej klatki przed składaniem; dziennik podaje ile. Z darkami nie jest to potrzebne i nie jest używane. `panocli stack --no-hot-pixels` to wyłącza. |
| **Redukuj efekty dystorsji** | Koryguje dystorsję obiektywu, która zostawia krótkie ślady w rogach długich serii: **Obiektyw**, **Złożona** (ultraszerokie kąty, refrakcja przy horyzoncie) lub **Auto**. |
| **Połącz 4 piksele** | Sumuje piksele 2×2: jaśniej i mniej szumu, połowa szerokości i wysokości. |
| **Timelapse** | Stackuje każde N kolejnych klatek w jedną, dając numerowaną sekwencję klatek o niskim szumie w folderze obok wyniku. |

### 8.4 Widoki

Obraz jest zawsze pokazany **tak, jak będzie w pliku**, a wiersz pod przyciskami
o tym mówi. Dane liniowe (klatka FITS lub XISF albo wynik zapisywany jako
**Liniowy**) byłyby czarne, więc są rozjaśniane: pole **Rozjaśnij tylko na
ekranie** to wyłącza i włącza. Plik nigdy się od tego nie zmienia.

- **Klatka bazowa**: klatka, do której wyrównywane są pozostałe; tu rysuje się
  obszar nieba. Wybierz plik z listy grupy, by go zobaczyć.
- **Wynik**: stack po obróbce. Przeciągaj, by przesuwać, kółko myszy do
  powiększania, **Dopasuj**, by zobaczyć całość.
- **Raport klatek**: wykres każdego pomiaru dla każdej klatki, podzielonego
  przez jego medianę, by zła klatka się wyróżniała (czerwone = pominięte,
  niebieskie = klatka bazowa); pod nim jeden wiersz na każde zdjęcie gwiazd:
  znalezione gwiazdy, rozmiar gwiazd (FWHM), wydłużenie, poziom nieba,
  światło (jasność gwiazd względem klatki bazowej), błąd wyrównania, czy
  klatka została użyta i dlaczego nie. Pod tabelą **dziennik
  przetwarzania**: każdy krok przebiegu, co zrobił (kalibracja, obszar nieba,
  użyte klatki, dystorsja, wypełnianie przerw, pierwszy plan, obróbka) i ile
  trwał. **Kliknij klatkę** na wykresie lub w tabeli, by ją pominąć (lub znów
  uwzględnić), potem znów kliknij **▶ Start**.

### 8.5 Obróbka

Prawy panel ma tytuł **Po stackowaniu**: jego kroki działają
w kolejności, w jakiej są pokazane. **Przetwórz stos** je stosuje; **Zapisz
tylko surowe stosy** zapisuje tylko skalibrowane, zestackowane dane,
liniowo, dla Siril lub PixInsight (z filtrami stos każdego filtra osobno).

Stosowana od razu do stackowanego wyniku; **▶ Start** zapisuje z tymi
ustawieniami, **⬇ Zapisz wynik…** zapisuje ponownie.

Po pełnym stackowaniu u góry prawego panelu pojawiają się **✎ Użyj w Obróbce** i **⇄ Użyj w Łączeniu panoram**.

| Ustawienie | Co robi |
|---|---|
| **Ekstrakcja tła** | Odejmuje gładki model tła nieba (gradienty od zanieczyszczenia światłem, Księżyca, winietowania); niebo zachowuje swój średni poziom. Dla **Całego nieba** (głębokie niebo) **Model** może być **RBF**: elastyczna powierzchnia przez pola próbek nieba, która nadąża za kilkoma łunami albo jasnym rogiem, czego wielomian nie potrafi; **Próbek na linię** (pola wzdłuż dłuższego boku) i **Wygładzanie** ustalają, jak ściśle powierzchnia nadąża; **Tolerancja siatki** ustala, jak bardzo pole może wystawać, zanim liczy się jako obiekt (wyżej zachowuje więcej), a **Pokaż próbki** zaznacza je na wyniku (zielony użyta, czerwony pominięta). Gwiazdy, galaktyki, mgławice i Droga Mleczna wraz z otoczeniem są pomijane w próbkach same. Krajobrazy (inne obszary nieba) używają **Wielomianu** wybranego **Stopnia**. **Siła** (także w Obróbce) ustala, ile znalezionego gradientu zostanie usunięte: przy dużej mgławicy lub galaktyce wypełniającej kadr model bierze jej część za tło i ją przyciemnia; mniejsza siła (np. 50 %) zachowuje jej więcej. **Rybie oko: tylko wewnątrz koła obrazu** (dla okrągłego rybiego oka) mierzy model tylko wewnątrz oświetlonego koła obrazu, znajdowanego automatycznie, a ciemne otoczenie zostawia bez zmian, by czarne rogi go nie wyginały. |
| **Kalibracja kolorów** | **Auto**: czyni tło nieba neutralnie szarym, a przeciętną gwiazdę białą. **Ręczny**: na wyniku przeciągnij **▭ Obszar tła** na pustym niebie i **▭ Wzorzec bieli** na czymś, co średnio powinno być białe (pole gwiazd, galaktyka, gwiazda podobna do Słońca); **Temperatura** i **Odcień** dostrajają dodatkowo. Bez obszarów działają tylko temperatura i odcień. |
| **Redukuj szum kolorowy** | Usuwa kolorowe kropki i plamy: redukcja szumu falkami tylko na warstwach koloru, jasność zostaje dokładnie taka, jaka była. |
| **Zanieczyszczenie światłem** | **Deep sky**: usuwa gładką łunę. **Nierównomierne**: śledzi łunę kafelek po kafelku (łuny miast na ujęciach szerokokątnych). **Siła** ustala, ile jest usuwane. Najpierw skoryguj winietowanie (flaty), inaczej będzie gorzej. |
| **Wzmocnij światło gwiazd** | Wyciąga gwiazdy ponad tło nieba, nie wzmacniając jego szumu. |
| **Automatyczna jasność** | Ustawia niebo na przyjemnym poziomie bez przepalania najjaśniejszych gwiazd. |
| **Wysoki zakres dynamiki** | Kompresuje jasne gwiazdy i światła zamiast je obcinać. |
| **Ton** | **krzywa sRGB** (jak w aparacie), **Rozciągnięcie MTF** (punkt czerni, półtony, punkt bieli; automatycznie lub ręcznie), **Rozciągnięcie arcsinh** (współczynnik rozciągania; zachowuje kolory gwiazd), **Rozciągnięcie GHS** (uogólnione hiperboliczne: siła, intensywność lokalna, punkt symetrii) lub **Liniowy** (bez krzywej). Dla arcsinh i GHS punkt czerni (a dla GHS punkt symetrii) mierzy się na tle nieba, chyba że odznaczysz **Punkt czerni z tła**. |
| **Przestrzeń barw** | sRGB lub Adobe RGB dla wyniku TIFF i JPEG, z pasującym profilem kolorów (ICC) w pliku. |
| **Zapisz: Liniowy / Rozciągnięty** | **Liniowy (do obróbki)**: plik dostaje światło tak, jak zostało zmierzone (po ekstrakcji tła, kalibracji kolorów i jasności), dla karty Obróbka, Siril lub PixInsight; w zwykłych przeglądarkach wygląda ciemno, więc FITS, XISF lub TIFF. **Rozciągnięty (do oglądania)**: plik dostaje obraz tak, jak jest pokazany, gotowy do oglądania i udostępniania. Dopóki nie wybierzesz, FITS / XISF dostają dane liniowe, a TIFF / PNG / JPEG obraz rozciągnięty. Gdy plik dostaje dane liniowe, **Wysoki zakres dynamiki**, **Ton** i **Przestrzeń barw** są wyszarzone: kształtują tylko plik rozciągnięty. |
| **⇄ Użyj w Łączeniu panoram (fragment panoramy)** | Dodaje zapisany wynik do karty Łączenie panoram jako jeden fragment panoramy (zob. 8.7). |

### 8.6 Projekty

**⬇ Zapisz projekt…** zapisuje plik `.stackproj` z listami plików, obszarem
nieba i każdym ustawieniem. **⇪ Otwórz projekt…** (lub
`panostitch noc.stackproj`) przywraca go. Pliki są odnajdywane po pełnej
ścieżce albo względnie do pliku projektu, jeśli folder został przeniesiony.

### 8.7 Panoramy ze stackowanych fragmentów

Panorama Drogi Mlecznej o niskim szumie: zrób kilka klatek w każdej pozycji
panoramy (z zakładką między pozycjami), potem:

1. Zestackuj klatki z pierwszej pozycji (Start), potem kliknij **⇄ Użyj w
   Łączeniu panoram (fragment panoramy)**.
2. Zastąp zdjęcia gwiazd tymi z następnej pozycji, nadaj wynikowi nową nazwę,
   Start, znów **⇄ Użyj w Łączeniu panoram (fragment panoramy)**; i tak dalej.
3. W karcie Łączenie panoram **▶ Wykonaj wszystkie kroki** łączy stackowane
   fragmenty.

Zapisz każdy fragment jako `.tif`; ta sama obróbka dla wszystkich fragmentów
utrzymuje jednakową jasność i kolory.

### 8.8 Wskazówki

- Zrób co najmniej 10–20 zdjęć gwiazd z tymi samymi ustawieniami, plus 10–20
  darków zaraz potem, bez ruszania aparatu.
- Ustaw obszar nieba starannie: drzewa i budynki liczone jako niebo rozmywają
  się przez wyrównanie. **◎ Wykryj niebo** to szybki start, nie ostatnie
  słowo.
- Po szybkim podglądzie zajrzyj do Raportu klatek: wykres od razu pokazuje,
  które klatki są gorsze (chmury, wiatr, rosa).
- Używaj **Zamroź ziemię**, gdy pierwszy plan ma znaczenie, **Wybierz
  najlepsze piksele**, gdy nie.
- Do obróbki w innych programach zapisz jako `.fits` i włącz **Liniowy (do
  obróbki)**.
- Z terminala `panocli stack` stackuje bez okna; `panocli stack --help`
  wymienia jego opcje (zob. [Użycie bez okna](#15-użycie-bez-okna)).

### 8.9 Filtry i wąskie pasmo (kamery mono)

Kamera mono rejestruje kolor przez filtry: L, R, G, B lub wąskopasmowe Hα,
OIII i SII. Dodaj całą noc jako klatki light (wystarczy folder):

- **Sortowanie:** pliki, których nagłówek FITS (IMAGETYP) lub nazwa mówi
  *dark*, *flat*, *bias* lub *flat dark*, same trafiają do swoich grup.
- **Filtry:** każda klatka light i flat dostaje filtr z nagłówka (FILTER)
  lub z nazwy pliku (…_OIII_…, …FILTER-Ha…). Pod listą wejść wiersz dla
  każdego filtra pokazuje jego klatki oraz to, jakie flaty i darki dostaje.
  Aby ustawić filtr ręcznie, wybierz plik na liście rozwijanej jego grupy,
  a potem **Filtr pliku …** poniżej (i **… dla pozostałych … bez filtra**).
- **Nazwy filtrów, których program nie zna:** nagłówek taki jak *Ha 7nm*
  lub *Antlia SII 3nm* jest odczytywany; koło filtrowe, które zapisuje tylko
  swoją pozycję (*FILTER = '1'*), pokazuje pomarańczowy wiersz dla każdej
  pozycji, *FILTER „1”: 42 klatek*, gdzie raz wybierasz jej filtr dla
  wszystkich.
- **Kalibracja dla każdego filtra:** wiersz każdego filtra pokazuje, skąd
  pochodzą jego flaty, darki, bias i flat darki, a każdy jest wyborem:
  **Auto** (własne, zrobione przez niego, inaczej te bez filtra), **Własne**,
  **Wspólne** (te bez filtra), **te od innego filtra** (np. jeden zestaw
  flatów przez L dla wszystkich filtrów) lub **Brak**. Działają więc oba
  przypadki: flaty dla każdego filtra albo jeden zestaw dla wszystkich. Filtr
  bez flatów lub darków jest pokazany na pomarańczowo. Darki kilku ekspozycji
  są dobierane do ekspozycji klatek light.
- **Mało klatek jednego filtra:** filtr z tylko 2 lub 3 klatkami jest
  uśredniany (odrzucanie wartości odstających wymaga co najmniej 4 klatek),
  pozostałe są stackowane zgodnie z ustawieniami.

Przy dwóch lub więcej filtrach **Start** stackuje każdy filtr osobno (mono:
jedna trzecia pamięci i czasu), wyrównuje stosy względem siebie według
gwiazd (do Hα, inaczej L), przycina je do obszaru wspólnego dla wszystkich
(inaczej krawędzie dałyby kolorowe pasy) i łączy. Jak, ustala krok **Połącz
filtry** po prawej:

| Element | Co robi |
|---|---|
| **Paleta** | **SHO** (paleta Hubble'a: SII czerwony, Hα zielony, OIII niebieski), **HOO** (dwa filtry, blisko prawdziwych kolorów), **HSO**, **HOS**, **OHS**; **RGB**, **LRGB** (jasność z L), **HaRGB** (Hα dodane do czerwieni), **HaLRGB**. Oferowane są tylko palety, na które pozwalają filtry; niepasująca jest zastępowana pasującą. |
| **Wyrównaj poziomy filtrów** | SII i OIII są często kilka razy słabsze niż Hα; każdy filtr jest skalowany tak, by jego jasny sygnał pasował. Znaleziony współczynnik widać obok filtra (*auto ×2,40*). |
| **Siła** każdego filtra | Dodatkowo: wzmocnij słaby filtr, okiełznaj silny. |
| **Zmniejsz zieleń** | Silne Hα z SHO trafia do zieleni; jej zmniejszenie daje obraz złoty i niebieski. |
| **Zmniejsz magentę** | Czyści magentowe gwiazdy SHO. |
| **Zaawansowane** | **Kod**: dowolne trzy litery dla czerwieni, zieleni i błękitu (H, O, S, L, R, G, B); **Luminancja**: z kolorów, ze stosu L lub syntetyczna (wszystkie filtry); **Hα do czerwieni**, **Hα do luminancji**; **Przytnij do obszaru wspólnego dla wszystkich filtrów**; **Własna mieszanka**: czerwień, zieleń i błękit, każdy jako ważona mieszanka filtrów. |

Wynik nadąża za każdą zmianą od razu, bez ponownego stackowania. Ekstrakcja
tła działa na każdym filtrze przed połączeniem; kalibracja kolorów jest
wyłączona dla palet wąskopasmowych (walczyłaby z paletą) i włączona dla
RGB. Oprócz obrazu kolorowego zapisywany jest stos każdego filtra, mono,
wyrównany i przycięty tak samo (*nazwa_Ha.fits*, *nazwa_OIII.fits* …). Stosy
zrobione gdzie indziej łączy karta Obróbka ([Połącz kanały](#9-obróbka)).

**Dane mono i z filtrami.** Ustawienie **Wąskie pasmo / mono (teleskop)**
ustawia cały kadr jako niebo, klatki, które tylko się przesuwają i obracają
(normalizowane względem siebie), ekstrakcję tła RBF, brak kalibracji kolorów,
automatyczne rozciąganie i paletę pasującą do filtrów. Gdy tylko klatki light
są mono lub mają filtry, ustawienia, które nie dotyczą, są ukrywane:
kalibracja kolorów, szum kolorów i przestrzeń barw przy jednym filtrze mono
(wynik jest szary), zanieczyszczenie światłem, obraz pierwszego planu
i timelapse (narzędzia krajobrazowe) oraz balans bieli i demozaikowanie, gdy
klatki nie są plikami RAW z aparatu. Ukrycie niczego nie wyłącza, a używane
ustawienie zostaje widoczne; **Pokaż wszystko** (u góry prawego panelu)
przywraca wszystko.

---

## 9. Obróbka

Karta **Obróbka** wykonuje ostatnie kroki na
stackowanym lub połączonym obrazie, żeby nie był potrzebny inny program: obrót
i kadrowanie, rozciąganie danych liniowych, balans bieli, światło, krzywe,
kolor, szum, gwiazdy, wyostrzanie i zapis w wybranym rozmiarze.
**Wczytanie obrazu:** **Otwórz…** (Ctrl+O) lub wpisz ścieżkę i naciśnij
Enter; **✎ Użyj w Obróbce** w karcie Stackowanie gwiazd; albo **✎ Obróbka** w
łączeniu panoram po zapisaniu panoramy. Pliki FITS i XISF są traktowane jako
dane liniowe i zaczynają z automatycznym rozciągnięciem; JPEG, TIFF i PNG są
traktowane jako gotowe obrazy (bez rozciągania). **Dane liniowe (wymagają
rozciągnięcia)** przełącza to ręcznie.

Podgląd działa na kopii o najwyżej 2000 px, więc nadąża za suwakami niemal od
razu. **⬇ Zapisz** przetwarza cały obraz w tle z dokładnie tymi samymi
ustawieniami; wartości mierzone przez program (automatyczne rozciągnięcie,
neutralne tło) są brane z podglądu, więc zapisany plik wygląda jak podgląd.

Kroki zawsze wykonywane są w tej kolejności, od góry do dołu po lewej:

| Sekcja | Co robi |
|---|---|
| **Obrót i kadrowanie** | ⟲ ⟳ obroty o ćwierć, **Odbicie lustrzane**, **Obrót (°)** o dowolny kąt (dokładnie przy 0°, jak odchylenie/pochylenie/przechył w łączeniu), **Odetnij puste narożniki** po obrocie, przycinanie z każdej strony lub do kształtu (3:2, 4:3, 16:9, 4:5, 1:1, 2:1). |
| **Rybie oko** | Dla okrągłego rybiego oka. **◯ Znajdź koło** znajduje oświetlone koło obrazu (ciemne rogi wokół); **✎ Narysuj koło**: naciśnij w środku koła i przeciągnij do jego krawędzi. Pokazuje je żółty obrys. Poza kołem nie działa żadna maska ani wygląd, a ekstrakcja tła, kalibracja kolorów i automatyczne rozciąganie mierzą tylko wewnątrz, więc czarne rogi ich nie psują. **Czarne poza kołem** zaczernia resztę (szum, poświatę, krawędź obiektywu). **Wył.** znów stosuje wszystko do całego obrazu. |
| **Rozciąganie** (dane liniowe) | Najpierw **Ekstrakcja tła** i **Kalibracja kolorów** (obie opcjonalne, na danych liniowych), potem metoda rozciągania (niżej). Ekstrakcja tła ma dwa modele: **Wielomian**, gładką powierzchnię dla krajobrazów, i **RBF**, elastyczną powierzchnię przez próbki z całego obrazu, która podąża za nierównym zanieczyszczeniem światłem; dla obrazów, które są w całości niebem (deep sky lub rybie oko w trybie rybiego oka). |
| **Balans bieli** | Na liniowym świetle, przed rozciąganiem. **◎ Próbka szarości**, potem przeciągnij prostokąt na czymś, co powinno być neutralne (tło nieba, chmura): z tego ustawiane są mnożniki kolorów. **Neutralne tło** czyni ciemniejszą połowę szarą. **Temperatura** i **Odcień** (−100 … 100) usuwają zafarby od lekkich po silne: temperatura podąża za barwami światła od 2000 K (lampy sodowe, przy −100) do 25 000 K (przy 100). Zaznacz **K**, by ustawiać ją w kelwinach: barwa światła, do której obraz jest korygowany, np. 3200 K neutralizuje światło żarówek, a 6500 K niczego nie zmienia (wybór obowiązuje we wszystkich kartach). Gotowe obrazy są do tego wyjmowane z krzywej sRGB i potem do niej wracają, więc balans jest właściwy przy każdej jasności. |
| **Światło** | **Ekspozycja (EV)**, **Kontrast**, **Światła** (około 75 %), **Półtony** (50 %), **Cienie** (25 %), **Biele** i **Czernie** (punkty końcowe), jak w edytorach zdjęć. **Tekstura** wydobywa drobne struktury (skała, trawa, ziarno Drogi Mlecznej) lub je wygładza; **Przejrzystość** ustawia kontrast większych kształtów w półtonach (pasma pyłu, chmury); **Usuń zamglenie** usuwa zamglenie i poświatę zanieczyszczenia światłem, a po zmniejszeniu dodaje zamglenie. Silne wartości mocno przyciemniają lekkie zamglenie, więc potem sprawdź kolor nieba. **Tekstura**, **Przejrzystość** i **Usuń zamglenie** są zwinięte pod *Tekstura, przejrzystość, usuń zamglenie* (• gdy używane). |
| **Krzywe** | Jedna krzywa dla wszystkich kolorów (**RGB**) i po jednej dla **Czerwony**, **Zielony**, **Niebieski**. Kliknij, by dodać punkt, przeciągnij, by go przesunąć, prawy przycisk, by usunąć. Histogram za krzywą dotyczy tego, co do niej wchodzi. • oznacza zmienione krzywe. |
| **Kolor** | **Nasycenie** (0 = czarno-białe) i **Jaskrawość** (matowe kolory bardziej niż mocne). |
| **Mikser kolorów** (w sekcji Kolor) | **Odcień**, **Nasycenie** i **Jasność** ośmiu kolorów, każdego osobno: czerwony, pomarańczowy, żółty, zielony, akwamaryna, niebieski, fioletowy, purpurowy; **Wszystko** pokazuje wszystkie trzy jedno pod drugim. Szyna każdego suwaka pokazuje, co zrobi on ze swoim kolorem. Sąsiednie kolory płynnie przechodzą w siebie, więc na niebie nie powstają krawędzie. **◎ Wybierz na zdjęciu**, a potem przeciągnij w górę lub w dół po kolorze na zdjęciu: przesuwają się suwaki znalezionych tam kolorów. Prawie szare miejsca pozostają bez zmian, bo kolor ciemnego nieba to głównie szum. Przy **Nasyceniu** równym 0 suwaki jasności określają, jak jasny będzie każdy kolor w czerni i bieli. Ciemniejszy, bardziej nasycony niebieski pogłębia dzienne niebo; mniej nasycony pomarańczowy uspokaja łunę latarni. |
| **Szczegóły** | **Redukcja szumu** (wygładza płaskie obszary, zachowuje krawędzie i gwiazdy), **Szum kolorowy**, **Redukcja gwiazd** (mniejsze gwiazdy), **Wyostrz** (0–5) i jego promień (0,5–10 px). Promienie są w pikselach pełnego obrazu, więc podgląd odpowiada zapisanemu wynikowi. |
| **Niebo i pierwszy plan** | Osobny wygląd nieba i pierwszego planu, na dodatek do wszystkiego powyżej, przez maskę (zob. niżej). **Maska 3**, **4** i **5** dodają własne wyglądy tam, gdzie je namalujesz. **✚ Maska** dodaje je po jednej (używana jest zawsze widoczna). |

**Metody rozciągania:**

| Metoda | Zastosowanie |
|---|---|
| **Wył.** | Obraz jest już gotowy. |
| **krzywa sRGB** | Jak zrobiłby aparat: dla danych liniowych, które potrzebują tylko zwykłej gammy. |
| **MTF, automatycznie** | Punkt czerni tuż pod tłem nieba, półtony tak, by tło wypadło na jasność **Tło** (jak AutoStretch w Sirilu / STF w PixInsight). **Każdy kolor osobno** (domyślnie) mierzy czerwony, zielony i niebieski osobno, żeby zafarb stacku z aparatu nie zasłonił obrazu; same dane się nie zmieniają. **Auto → ręcznie** kontynuuje ręcznie od zmierzonych wartości. |
| **MTF, ręcznie** | Punkt czerni, półtony i punkt bieli (funkcja przenoszenia półtonów). |
| **Arcsinh** | Odwrotny sinus hiperboliczny: silne rozciąganie zachowujące kolory gwiazd. **Współczynnik rozciągania** 1–10000; głębokie stacki ze słabym tłem potrzebują kilku tysięcy. |
| **Uogólnione hiperboliczne (GHS)** | **Rozciąganie ln(D+1)** (siła), **Intensywność lokalna b** (jak wąsko rozciąganie skupia się wokół punktu symetrii), **Punkt symetrii** (gdzie rozciąganie jest najsilniejsze: ustaw go na tle nieba), **Chroń cienie** i **Chroń światła** (prosta poniżej / powyżej nich). |

Dla Arcsinh i GHS: **Odwrotna** używa krzywej odwrotnej (kompresuje zamiast
rozciągać, np. by cofnąć zbyt mocne rozciągnięcie); **Zachowaj kolory gwiazd**
rozciąga jasność i zachowuje kolor każdego piksela (wyłączone: każdy kolor
osobno, bardziej nasycone niebo, bledsze gwiazdy); **Punkty z tła** ustawia
punkt czerni tuż pod tłem najciemniejszego koloru, a dla GHS punkt symetrii na
tle.

**Widok** (nad podglądem) zmienia tylko sposób pokazania podglądu, nigdy
zapisany obraz, jak tryby wyświetlania w Sirilu: **Liniowy (jak zapisany)**,
**Logarytm**, **Pierwiastek**, **Kwadrat**, **Asinh**, **AutoStretch**,
**Wyrównanie histogramu**. Przydatne, by zajrzeć w cienie lub sprawdzić tło
bez zmieniania czegokolwiek. „tylko widok” jest pokazane, dopóki nie jest
Liniowy. Gdy w trybie Nocnym plik dostanie dane liniowe (**Liniowy (do obróbki)** oraz FITS, XISF lub TIFF), mówi o tym pomarańczowa linia pod stanem: plik dostaje tylko obrót i kadrowanie, tło, kalibrację kolorów i balans bieli, a podgląd pokazuje gotowy wygląd.

**◐ Porównaj** (przytrzymaj go albo przytrzymaj B) pokazuje punkt wyjścia:
obrócony, przycięty i rozciągnięty, nic więcej.

**Zapis** (w prawym dolnym rogu, zawsze widoczny): nazwa pliku (można też wpisać
całą ścieżkę), typ i **Folder…**, jedno zdanie o tym, co będzie w pliku, z jego
rozmiarem w pikselach, **⬇ Zapisz** i **Zapisz jako…**. Gdy obraz zmienił się od
zapisu, pojawia się tam *zmieniony od zapisania*. Powyżej **Rozmiar pliku**:
**Rozmiar** (pełny lub dłuższy bok, np. 2048 px na fora), **Jakość JPEG** i dane
aparatu. Ile pamięci wymaga zapis, widać po zatrzymaniu myszy na **⬇ Zapisz**;
gdy jest jej za mało, mówi o tym pomarańczowy wiersz. FITS / XISF dostają gotowy
(rozciągnięty) obraz jako 32-bitowe liczby zmiennoprzecinkowe.

**Zachowaj ustawienia dla następnego obrazu** (po lewej) daje kilku obrazom ten
sam wygląd, np. fragmentom panoramy.

| Klawisz | Działanie |
|---|---|
| Ctrl+O | Otwórz obraz |
| Ctrl+S | Zapisz (pod pokazaną nazwą pliku) |
| Ctrl+Shift+S | Zapisz jako… |
| F | Dopasuj podgląd |
| B (przytrzymaj) | Porównaj z punktem wyjścia |
| Ctrl+Z, Ctrl+Y | Cofnij, ponów |

**Niebo i pierwszy plan** (na początku zwinięte): krajobraz pod gwiazdami
często wymaga innego potraktowania obu części, np. mniej szumu i mniejszych
gwiazd na niebie, jaśniejszego i cieplejszego pierwszego planu. Maska działa
jak maska warstwy w GIMP-ie lub Photoshopie: każde miejsce może być czymkolwiek
od pierwszego planu (0) przez szarość (oba wyglądy zmieszane) po niebo (1).
Namaluj ją przez **✎ Maluj** (lewy przycisk = w stronę nieba, prawy = w stronę
pierwszego planu, kółko myszy = rozmiar pędzla) albo pozwól **◎ Wykryj niebo**
ją znaleźć (niebo u góry; popraw ją pędzlem; dla okrągłego rybiego oka użyj
**◯ Koło rybiego oka**, rozdział 10), z **Całe niebo**, **Odwróć** i
**Wyczyść**, by zacząć od nowa. Pędzel ma **rozmiar**, **miękkość** (jaka
część promienia zanika: 0 = twarda krawędź, 100 = miękko od samego środka;
wewnętrzne koło obrysu pokazuje twardy rdzeń) i **siłę** (jak daleko jedno
pociągnięcie przesuwa maskę: przy 50 % pociągnięcie robi z pierwszego planu
pół nieba; ponowne przejście w tym samym pociągnięciu się nie sumuje, nowe
pociągnięcie tak). Miękkimi, słabymi pociągnięciami zmieszasz wyglądy tam,
gdzie niebo i ląd przechodzą w siebie stopniowo, np. poświata nad horyzontem.
Potem wybierz **Niebo** lub **Pierwszy plan** i ustaw jego światło,
temperaturę, kolor i szczegóły. **Pokaż maskę** barwi niebo na niebiesko,
pierwszy plan na pomarańczowo, a szarości pomiędzy mieszanką obu (zawsze
widoczne przy malowaniu). Maska leży na samym obrazie, więc zostaje na miejscu przy
obrocie lub kadrowaniu. Zapisany plik dostaje ten sam wygląd; • za nazwą
sekcji pokazuje, że jest w użyciu.

**Maski 3, 4 i 5** (w tej samej sekcji, obok Nieba i Pierwszego planu) są na początku puste i nic nie pokrywają, dopóki ich nie namalujesz. **✚ Maska** dodaje je po jednej (używana jest zawsze widoczna). Każda ma własny wygląd, działający na dodatek do wyglądów całej klatki, nieba i pierwszego planu, tylko tam, gdzie jest namalowana: np. by poprawić zły gradient przy horyzoncie albo rozjaśnić jedno drzewo. Wybierz maskę przy **Ustaw:**, namaluj ją tym samym pędzlem (lewy przycisk = gdzie działa jej wygląd, prawy = gumka) i ustaw jej wygląd; **Wypełnij** pokrywa cały obraz, **Wyczyść** ją opróżnia. **Pokaż maskę** barwi maskę 3 na purpurowo, maskę 4 na zielono i maskę 5 na czerwono. W trybie rybiego oka poza kołem nie działa żadna maska.

**↶** (cofnij) i **↷** (ponów) (Ctrl+Z, Ctrl+Y lub Ctrl+Shift+Z) przechodzą wstecz
i naprzód przez zmiany; przeciągnięcie suwaka lub pociągnięcie pędzlem to
jeden krok, a podpowiedź przycisku mówi, co cofa.

**✂ Kadruj** przycina na obrazie: pokazany jest cały obraz z ramką; przeciągnij,
by narysować nową ramkę, przeciągnij jej krawędzie lub narożniki, by ją
dopasować, przeciągnij wewnątrz, by ją przesunąć. Kliknij **✂ Kadrowanie:
gotowe**, by zobaczyć wynik. Przyciski kształtów i suwaki przycinania w
**Obrót i kadrowanie** ustawiają tę samą ramkę.

**Ustawienia** (na górze, pod obrazem): wpisz nazwę i **Zapisz**, by zachować
bieżący wygląd: rozciąganie, balans bieli, światło, krzywe, kolor, szczegóły i
wygląd nieba i pierwszego planu, ale nie obrót, kadrowanie ani rozmiar
eksportu (należą do jednego obrazu). **Ustawienie** stosuje zapisany wygląd do
otwartego obrazu (Ctrl+Z cofa); **Usuń** usuwa ustawienie o wpisanej nazwie.
Ustawienia są trzymane w folderze ustawień (`presets`).

**Redukcja szumu** działa na falkach: obraz dzieli się na warstwy od drobnych
do grubych detali, a w każdej drobne drgania szumu są zmniejszane, podczas gdy
gwiazdy, krawędzie i struktura zostają. Szum mierzony jest obszar po obszarze,
więc działa to na obrazach liniowych i rozciągniętych. **Redukcja szumu**
obrabia jasność, **Szum kolorowy** tylko kolor (jasność zostaje dokładnie taka,
jaka była).

**Zapis liniowy.** Gdy obraz jest liniowy (wybrano rozciągnięcie), opcja
**Liniowy (do obróbki)** pod nazwą pliku zapisuje tylko kroki liniowe: obrót
i kadrowanie, ekstrakcję tła, kalibrację kolorów i balans bieli, do dalszej
obróbki gdzie indziej. **Rozciągnięty (do oglądania)** zapisuje wszystko tak,
jak jest pokazane.

**Połącz kanały** (tryb Noc, u góry po lewej) łączy stosy mono kilku
filtrów zrobione tutaj lub w innym programie (FITS, XISF, TIFF): **Dodaj
stosy…**, sprawdź filtr każdego (odczytany z nagłówka lub nazwy), potem
**◐ Połącz**. Są wyrównywane według gwiazd, przycinane do wspólnego
obszaru, a obraz kolorowy otwiera się jako dane liniowe, więc działają na
nim wszystkie kroki poniżej. Paleta, siły i Zaawansowane są takie same jak
na karcie Stackowanie gwiazd ([8.9](#89-filtry-i-wąskie-pasmo-kamery-mono));
zmiana łączy obraz ponownie i zachowuje pozostałe ustawienia.

---

## 10. Timelapse

Karta **Timelapse** tworzy film z sekwencji
klatek: krajobraz pod nocnym niebem fotografowany ze statywu, z niebem
obracającym się nad nieruchomym pierwszym planem. Powolny zoom lub ruch jak na
sliderze przez kadr może dodać ruch kamery.

**Projekty:** **⬇ Zapisz projekt…** zachowuje klatki, wygląd, maskę (i koło
rybiego oka) oraz każde ustawienie wideo w pliku `.tlproj`;
**⇪ Otwórz projekt…** (Ctrl+O) przywraca wszystko, także po przeniesieniu
folderu. Ctrl+S zapisuje od razu do otwartego projektu. „Zacznij od wyglądu z
karty Obróbka” jest zapisywane jako przełącznik: używa obrazu otwartego w tej
chwili w Obróbce.

**Klatki:** dodaj pliki lub folder; są odtwarzane w kolejności nazw plików
(numeracja aparatu). Kliknij jedną, by pokazać ją w środku; ◀ ▶ przechodzą po
nich. Przy klatkach RAW **RAW przez** wybiera, jak są czytane: **wbudowany
(szybki)** (domyślnie) jest szybki i traktuje każdą klatkę tak samo;
**rawtherapee** stosuje edycje zapisane w plikach `.pp3` RawTherapee obok
klatek, ale trwa kilka sekund na klatkę (około dziesięć razy dłużej); **auto**
używa RawTherapee tylko dla klatek, które mają plik `.pp3`. Karta mówi, ile
klatek go ma. RawTherapee zapisuje `.pp3` dla każdego zdjęcia otwartego w jego
przeglądarce plików, więc jego obecność nie znaczy, że zdjęcie było edytowane.

**Klatka i Podgląd filmu** (nad obrazem): **Klatka** pokazuje wybraną klatkę, do
ustawiania wyglądu, maski i czyszczenia. **Podgląd filmu** pokazuje film tak,
jak będzie wyglądał: kształt, ruch kamery, deflicker i wygląd (bez
czyszczenia). **▶ Odtwórz** (spacja) go odtwarza. Klatki są najpierw raz
wczytywane w tle, pomniejszone: około 45 sekund dla 300 klatek RAW (24 MP) na
komputerze stacjonarnym. Potem zmiany wyglądu, deflickera i ruchu kamery widać
od razu.

**Odcinanie końców i pomijanie klatek** (pod obrazem): pasek pokazuje wszystkie
klatki sekwencji; kliknij lub przeciągnij, by przejść do którejś. **⇤ Początek
tutaj** i **Koniec tutaj ⇥** pomijają wszystko przed wybraną klatką lub po niej,
np. Ciebie przy ustawianiu aparatu. **Pomiń** usuwa z filmu jedną klatkę, np. z
lampą, a **Użyj wszystkich** przywraca wszystkie. Pominięte klatki są
przekreślone na liście i zacieniowane na pasku; ich pliki pozostają nietknięte,
a projekt je pamięta. Cienka linia na pasku to jasność klatek tak, jak je
zrobiono, gruba po deflickerze, więc widać, co on robi.

| Klawisz | |
|---|---|
| Spacja | Odtwórz lub wstrzymaj |
| ← → | Poprzednia, następna klatka |
| Home, End | Pierwsza, ostatnia klatka |
| I, O | Początek tutaj, koniec tutaj |
| X | Pomiń tę klatkę albo użyj jej znowu |
| F | Cała klatka w oknie |

**Wygląd:** te same suwaki światła i koloru co w Obróbce (ekspozycja,
kontrast, światła, półtony, cienie, biele, czernie, temperatura, odcień,
nasycenie, jaskrawość, mikser kolorów), ustawiane osobno dla **Cała klatka**, **Niebo** i
**Pierwszy plan**. Niebo i pierwszy plan działają na dodatek do wyglądu całej
klatki, tylko w swojej części maski; • oznacza zmienione części. Wybrana
klatka pokazuje wygląd (**Pokaż wygląd**; wyłączone pokazuje klatkę bez zmian).
Deflicker i ruch kamery pokazuje **Podgląd filmu**. **Maska 3**, **4** i **5** dodają własne wyglądy tam, gdzie je namalujesz (na początku puste), np. by poprawić gradient przy horyzoncie; **Pokaż maskę** barwi je na purpurowo, zielono i czerwono. **✚ Maska** dodaje je po jednej (używana jest zawsze widoczna).

**Maska:** jak w Obróbce (rozdział 9): **✎ Maluj**, **◎ Wykryj niebo**,
**Całe niebo**, **Odwróć**, **Wyczyść**, rozmiar, miękkość i siła pędzla,
**Pokaż maskę**.
Jedna maska służy wszystkim klatkom, bo na statywie pierwszy plan się nie
rusza.

Dla timelapse całego nieba z okrągłym rybim okiem skierowanym w górę
**◯ Koło rybiego oka** znajduje oświetlone koło obrazu i robi z nieba dysk w
jego środku; pierścień wokół (horyzont, drzewa, światła) to pierwszy plan.
**Koło nieba** ustala, jaka część promienia koła jest niebem, a **Krawędź
koła** (% jego promienia) zamienia granicę w gradient promienisty. Resztę popraw
pędzlem, np. teleskop lub osobę wchodzącą w niebo.

**Wideo:**

| Ustawienie | Co robi |
|---|---|
| **Deflicker** | Wyrównuje skoki jasności i koloru między klatkami (kroki ekspozycji, zmieniające się światło, balans bieli aparatu). **Lekki** porównuje każdą klatkę z sąsiednimi (**Wygładzanie**, w klatkach); **Mocny** używa trzy razy więcej. Powolne zmiany, jak zmierzch, zostają. **Także kolor** wyrównuje każdy kolor osobno; **Obszarami** robi to na zgrubnej siatce w kadrze, więc zmiany w dużej skali w jednej części (zanieczyszczenie światłem, przejeżdżające światło, świt z jednej strony) są wyrównywane tam, gdzie się dzieją. Oba działają ze zwykłymi obiektywami i rybimi okami. Pomiar czyta każdą klatkę jeszcze raz. |
| **Zacznij od wyglądu z karty Obróbka** | Każda klatka dostaje najpierw ustawienia obrazu otwartego w Obróbce (rozciąganie, balans bieli, światło, krzywe, kolor, szczegóły; bez obrotu i kadrowania), potem wygląd ustawiony tutaj. Wartości zmierzone przez automatyczne rozciąganie pochodzą z pierwszej klatki i służą wszystkim, więc wideo nie migocze. |
| **Ruch jak na sliderze** | Jakby aparat jechał na zmotoryzowanym sliderze: wideo pokazuje fragment klatki o tyle procent mniejszy (do 20 %) i przesuwa go przez kadr, **Z lewej → w prawo**, **Z prawej → w lewo**, **W górę** lub **W dół**. Ruch jest płynny, nie skokami o cały piksel. |
| **Powolny zoom** | Powoli przybliża przez całe wideo; można łączyć z ruchem jak na sliderze. |
| **Łagodny start i stop** | Ruch i zoom przyspieszają na początku i zwalniają na końcu; wyłączone: cały czas ta sama prędkość. Podgląd zaznacza, gdzie wideo się zaczyna (jasno) i kończy (blado). |

**Czyszczenie** (pod Wideo, w trybie Noc): każda klatka jest porównywana z
sąsiednimi, więc klatki muszą następować po sobie w równych odstępach.

| Ustawienie | Co robi |
|---|---|
| **Usuń gorące piksele** | Jasne punkty w tym samym miejscu na każdej klatce. Gwiazdy się przesuwają, więc zostają. |
| **Usuń satelity, samoloty i meteory** | To, co świeci na niebie tylko na jednej klatce, jest zastępowane z klatek przed nią i po niej, wyrównanych według gwiazd. Ślady, które na następnej klatce są w tym samym miejscu, mogą zostać. Usuwa też meteory: nie włączaj, jeśli chcesz je zachować. |
| **Wygładź niebo** | Uśrednia niebo z 3–9 klatek wyrównanych według gwiazd: mniej szumu, mniej migotania gwiazd. |
| **Wygładź pierwszy plan** | Uśrednia nieruchomy pierwszy plan z 3–9 klatek: mniej szumu. |

**Pokaż na wybranej klatce** wczytuje sąsiednie klatki i po kilku sekundach
pokazuje wynik; odznacz, by porównać. Niebo i pierwszy plan pochodzą z maski;
bez niej są znajdowane automatycznie. Z czyszczeniem tworzenie filmu trwa
dłużej.

**Wynik:**

| Ustawienie | Co robi |
|---|---|
| **Format** | **MP4** (H.264) i **WebM** (VP9) są tworzone przez ffmpeg. Zainstaluj go (ffmpeg.org; Windows: `winget install ffmpeg`; Linux: menedżer pakietów; macOS: Homebrew) albo umieść obok programu; karta mówi, gdzie go znalazła. **Animowany GIF** i **Numerowane obrazy** (TIFF lub PNG 16 bitów, JPEG) nie potrzebują niczego więcej. GIF-y pól gwiazd są duże (około 1 MB na klatkę w 720p; MP4 jest 5–10 razy mniejszy), więc nadają się do krótkich klipów. |
| **Klatki na sekundę** | 12–60 klatek na sekundę. |
| **Rozdzielczość** | Jak klatki, 4K, 1440p, 1080p lub 720p; nigdy nie powiększa. Do 1080p klatki RAW są czytane w połowie rozmiaru, co jest szybsze i wciąż wystarczająco ostre. |
| **Kształt** | Kształt wideo; klatka jest do niego przycinana, a podgląd zaznacza kadr. **Jak klatki** (bez przycinania), **16:9**, **3:2** i **4:3** (idą za orientacją klatek), **1:1 kwadrat** (całe koło rybiego oka całego nieba) lub **9:16 pionowo** (telefony). W 1080p: 1920 × 1080, 1620 × 1080, 1440 × 1080, 1080 × 1080 i 1080 × 1920. Z kołem rybiego oka karta ostrzega, gdy kształt odcina część nieba. Dla klatek z kołowego rybiego oka kształt sam ustawia się na 1:1, dopóki nie wybierzesz innego. |
| **Jakość** | Dla MP4, WebM i obrazów JPEG: wyżej = lepszy obraz, większy plik. |
| **Odtwórz do przodu, potem wstecz** | Na końcu klatki jeszcze raz w odwrotnej kolejności, więc wideo płynnie się zapętla. |
| **Zatrzymaj ostatnią klatkę** | Zostawia ostatnią klatkę na kilka sekund. |

Pod ustawieniami: ile klatek, jak długo trwa wideo i jego rozmiar w
pikselach. **▶ Utwórz wideo** jest zawsze widoczne na dole po prawej. Pracuje w tle, do ośmiu klatek naraz (mniej, gdy
brakuje pamięci), z paskiem postępu (upływający i pozostały czas) i
**✖ Anuluj** (nic nie jest zachowywane). Potem raport pokazuje klatki, rozmiar
wideo, liczbę klatek na sekundę i długość, czas pracy oraz plik z jego
rozmiarem albo co poszło źle. Na przykład 69 klatek RAW (24 MP) dało film MP4
1080p z deflickerem w około pół minuty na komputerze stacjonarnym.

---

## 11. Pliki RAW

Obsługiwane: **Canon CR2 i CR3, Nikon NEF i NRW, Sony ARW i SRF, DNG, Fuji
RAF, Olympus ORF, Panasonic RW2, Pentax PEF, Samsung SRW** i inne. Dokładna
obsługa aparatów zależy od dekodera; wbudowany zna większość aparatów z
ostatnich dwóch dekad, LibRaw (jeśli zainstalowany) około 1250.

**RAW przez** wybiera dekoder:

| Opcja | Dekoder | Charakter |
|---|---|---|
| **auto** | pierwszy działający, w kolejności poniżej; najpierw RawTherapee, jeśli zdjęcie ma plik `.pp3` | zalecane |
| **built-in** | własny dekoder programu | zawsze dostępny, szybki; neutralne wywołanie z kolorami i balansem bieli z aparatu i bez automatycznego rozjaśniania, więc wszystkie klatki zachowują tę samą ekspozycję |
| **libraw** | `dcraw_emu` (LibRaw) | podobny do wbudowanego; dla aparatów, których wbudowany nie zna |
| **rawtherapee** | `rawtherapee-cli` | **używa twoich edycji z RawTherapee** zapisanych w `zdjecie.NEF.pp3`; w przeciwnym razie domyślnego wyglądu RawTherapee |
| **darktable** | `darktable-cli` | domyślne wywołanie darktable (z korekcją obiektywu, jeśli jest); najwolniejszy |
| **dcraw** | `dcraw` | awaryjny; nie czyta CR3 |

Tylko wbudowany jest zawsze dostępny; pozostałe pojawiają się, gdy dany
program jest zainstalowany na komputerze. Stackowanie gwiazd potrzebuje danych
liniowych, więc używa tylko built-in, libraw lub dcraw.

Zewnętrzne dekodery zapisują 16-bitowy obraz w folderze tymczasowym, który
potem jest usuwany. Nic nie jest zapisywane obok twoich zdjęć.

**Wskazówka:** dla spójnych kolorów w całej panoramie używaj tych samych edycji
(tego samego profilu `.pp3`) dla wszystkich klatek albo użyj **built-in** i
popraw kolory później.

---

## 12. Pliki FITS (astronomia)

Pliki kończące się na **`.fits`, `.fit` lub `.fts`** są czytane bezpośrednio,
bez dodatkowego oprogramowania. Obsługiwane:

| Zawartość | Przykłady | Jak są czytane |
|---|---|---|
| **Liczby całkowite 8, 16, 32 i 64 bity, zmiennoprzecinkowe 32 i 64 bity** | zapisy z kamer, wyniki stackowania | skalowane do 0…1 (16 bitów bez znaku: 0…65535) |
| **Kolor (3 płaszczyzny)** | stackowane wyniki z Sirila, PixInsight, DSS | jako RGB |
| **Mono** | kamery monochromatyczne, pojedyncze filtry | jako szarość |
| **Surowe dane z kamery kolorowej (Bayer)** | klatki z ZWO, ToupTek, QHY… z nagłówkiem `BAYERPAT` (RGGB, BGGR, GRBG, GBRG) | debayeryzowane; z **RAW w połowie rozmiaru** jeden piksel koloru na komórkę 2×2 (szybko, czysto), w przeciwnym razie interpolowane w pełnym rozmiarze |
| **Kolejność wierszy** | `ROWORDER` = `TOP-DOWN` lub `BOTTOM-UP` (domyślne w FITS) | obraz jest pokazany właściwą stroną do góry |

Nieobsługiwane: **pliki skompresowane kafelkami (`.fz`)**. Najpierw je
rozpakuj, np. przez `funpack`. Dodatkowe części pliku (tabele, profile ICC) są
pomijane; używany jest pierwszy obraz.

**Uwagi do mozaik deep-sky:**

- Użyj ustawienia **mozaika deep-sky**. Kafelki z teleskopu tylko się
  przesuwają i obracają (obrót pola), co dokładnie opisuje model
  *podobieństwa*.
- **Stackowane, skalibrowane kafelki** łączą się najlepiej. Pojedyncze krótkie
  klatki mają mało widocznych gwiazd i dużo szumu.
- Surowe klatki z kamer kolorowych nie mają balansu bieli, więc wyglądają na
  zielone; rozciąganie nie zmienia balansu kolorów.
- Zapisz jako **FITS**, by kontynuować obróbkę (ekstrakcja tła, kalibracja
  kolorów, końcowe rozciąganie) w Sirilu lub PixInsight. Wynik FITS zachowuje
  wartości liniowe.

**Matryca filtrów barwnych.** Klatki kolorowych kamer astronomicznych są
debayerowane według wzoru podanego w nagłówku (BAYERPAT). W Stackowaniu
gwiazd ustawia go ręcznie **Konwersja RAW** (Zaawansowane) → **Matryca
filtrów barwnych (FITS / XISF)**: **Z pliku**, wzór (RGGB, BGGR, GRBG, GBRG)
dla plików bez niego albo **Mono (bez debayeru)** dla kamery mono, której
pliki podają wzór. **Połowa rozmiaru** debayeruje jako superpiksele: jeden
piksel koloru na 2×2, bez interpolacji. Obrazy mono są zapisywane w FITS
i XISF jako jedna płaszczyzna.

---

## 13. Zapisywanie

Kliknij **⬇ Zapisz panoramę…** i wybierz nazwę pliku. Typ pliku wynika z
rozszerzenia:

| Rozszerzenie | Wynik |
|---|---|
| `.tif` / `.tiff` | 16 bitów na kanał, najlepszy do dalszej edycji; zapisany **tak, jak widać** (z ekspozycją i rozciąganiem) |
| `.png` | 16 bitów na kanał; tak, jak widać |
| `.jpg` | 8 bitów na kanał, mniejszy plik; tak, jak widać |
| `.fits` / `.fit` / `.fts` | 32-bitowe liczby zmiennoprzecinkowe, trzy płaszczyzny kolorów; **liniowo** (z ekspozycją i współczynnikami jasności, ale **bez rozciągania** i obcinania), dla programów astronomicznych |

**Format** (nad **Rozmiarem wyniku**) wybiera typ. **automatycznie** kieruje się
zdjęciami i pokazuje, co wybierze: JPEG, gdy wszystkie zdjęcia są w JPEG
(telefony), FITS lub XISF, gdy wszystkie obrazy takie są, w przeciwnym razie
16-bitowy TIFF. Okno zapisu oferuje te same typy (w Windows w *Zapisz jako
typ*); nazwa wpisana bez typu dostaje wybrany.

**Rozmiar wyniku** (nad przyciskiem zapisu) ustala wielkość zapisanej panoramy,
w % pełnej rozdzielczości aparatu; wiersz pod nim pokazuje rozmiar w pikselach
(po podglądzie). Przyciski ¼, ½ i pełny to szybkie wybory (**2× rozmiar wyjściowy** jest w kroku 4 w **Zaawansowane**). 100 % zachowuje
wszystkie szczegóły; pliki RAW wczytane z **RAW w połowie rozmiaru** są przy
zapisie odczytywane ponownie w pełnym rozmiarze, co wymaga więcej czasu i
pamięci. 50 % lub 25 % szybko dają mniejszy plik; powyżej 100 % powiększa (bez
nowych szczegółów). Poniżej 100 % każdy piksel panoramy jest średnią pikseli zdjęć, które pokrywa, więc mniejsza panorama ma też mniej szumu, a nie jest tylko mniejsza. Widok Mercatora lub walcowy powiększa jednak niebo ku górze: wysoko zdjęcia są pokazane w swoim rozmiarze lub większe nawet przy 25–50 %, więc niebo nie staje się tam gładsze.

Gdy części panoramy byłyby powiększone ponad piksele aparatu (o więcej niż
1,25×, na ponad 2 % powierzchni), pomarańczowa linia ⚠ pod rozmiarem mówi, o
ile: tam bardziej miękkie i zaszumione, a plik większy bez dodatkowych
szczegółów. Pomoże mniejszy rozmiar; dla panoramy aż do zenitu projekcja
stereograficzna lub rybie oko powiększa górę nieba znacznie mniej niż
Mercator, cylindryczna czy sferyczna.

Pod rozmiarem szacunek pokazuje, ile pamięci potrzebuje zapis i jak duży może
być plik, obok tego, co jest wolne. Zmienia się na pomarańczowo (⚠), gdy się
nie mieści; najedź na niego, by zobaczyć, co zrobić. Zapis wtedy odmawia z tą
samą radą, zamiast zapełnić pamięć, przez co cały komputer przestałby
odpowiadać. Wczytywanie zatrzymuje się wcześniej, z komunikatem, gdy pamięć
jest prawie pełna.

Duża panorama jest renderowana pasami wierszy, gdy nie mieści się w pamięci w
całości; pasek stanu liczy wtedy pasy. W całości trzymana jest tylko gotowa
panorama, w formacie pliku (3 bajty na piksel dla JPEG, 6 dla 16-bitowego TIFF
i PNG), a zdjęcia odczytane ponownie w pełnym rozmiarze są trzymane w połowie
precyzji. Dlatego 16-bitowy TIFF 20 000 × 8000 px potrzebuje około 1 GB plus
jeden pas i zdjęcia, gdzie wcześniej potrzebował około 8 GB. Przy mieszaniu
**inteligentne** każdy pas jest renderowany z zakładką, więc pasy łączą się bez
widocznego stopnia. Zapis nigdy nie używa więcej niż 85 % pamięci.

Panoramy szersze lub wyższe niż 60 000 px są odrzucane. To prawie zawsze
oznacza, że jedna para jest źle dopasowana albo projekcja jest nieodpowiednia;
spróbuj cylindrycznej lub sferycznej.

Gdy łączenie trwa, pasek stanu pokazuje upływający czas. Po zapisie mały
**raport** pod przyciskiem zapisu podsumowuje: ile zdjęć jest w panoramie (i
ile się nie dopasowało), czas łączenia (wczytywanie, dopasowanie i podglądy od
dodania pierwszego zdjęcia), czas zapisu, rozmiar w pikselach i plik z jego
rozmiarem albo błąd, jeśli zapis się nie udał. × go zamyka.

**Liniowy czy rozciągnięty.** Nad **Zapisz panoramę…** opcja **Liniowy (do
obróbki)** zapisuje panoramę bez rozciągnięcia (z ekspozycją i współczynnikami
jasności), dla oprogramowania astronomicznego, a **Rozciągnięty (do
oglądania)** tak, jak jest pokazana. Dopóki nie wybierzesz, FITS i XISF są
liniowe, a TIFF, PNG i JPEG rozciągnięte. Dane liniowe potrzebują wielu
poziomów: zapisuj je jako FITS, XISF lub TIFF, nie JPEG ani PNG. Dla JPEG i PNG wybór się nie pokazuje: zapisują się zawsze tak, jak widać.

**Co widzisz i co zostanie zapisane.** Plik liniowy zawiera światło tak, jak
zostało zmierzone: dobre do dalszej obróbki, ale w zwykłych przeglądarkach
prawie czarne. Żeby ekran nie wprowadzał w błąd:

- **Widok: Jak zostanie zapisany** (domyślnie w Panoramie; Stackowanie gwiazd pokazuje go zawsze) pokazuje to, co
  będzie w pliku. Plik liniowy jest pokazany rozjaśniony tylko na ekranie; plik
  zostaje liniowy.
- Linia pod obrazem mówi, co będzie w pliku: rozciągnięty obraz czy dane
  liniowe.
- Pozostałe pozycje **Widok** (tryby wyświetlania z Sirila) zmieniają tylko
  ekran. Dopóki któraś jest wybrana, obok zostaje pomarańczowa uwaga **tylko widok**.
- Gdy plik dostanie dane liniowe, wyszarzone jest to, czego by w nim nie było:
  **5 · Rozciąganie** w Panoramie, **Wysoki zakres dynamiki**, **Ton** i **Przestrzeń barw** w Stackowaniu gwiazd.
  Obróbka końcowa pokazuje zamiast tego pomarańczową linię, bo jej podgląd
  pokazuje gotowy wygląd.
- Aby zapisać obraz tak, jak go widzisz, wybierz **Rozciągnięty (do oglądania)**.

**Profil kolorów i dane aparatu.** Pliki TIFF, PNG i JPEG zawierają profil
kolorów (ICC), więc edytory i przeglądarki takie jak darktable, GIMP czy
Lightroom pokazują je we właściwych kolorach. Obraz zachowuje przestrzeń barw
tego, z czego powstał: stos w Adobe RGB zostaje w Adobe RGB (zob. 8), zdjęcie
z telefonu w Display P3 zostaje w Display P3. Zdjęcia RAW i zdjęcia bez
profilu dają sRGB, dane liniowe ze zdjęć FITS lub XISF liniowe sRGB (po
rozciągnięciu sRGB); panorama ze zdjęć o różnych profilach jest w sRGB. Obrazy
zawierają też dane aparatu (EXIF) ze zdjęcia referencyjnego: aparat, obiektyw,
czas naświetlania, przysłonę, ISO, ogniskową, datę i godzinę; panorama jest
oznaczona jako prosta i utworzona przez PanoStitch. Obróbka końcowa zachowuje
przestrzeń barw i dane aparatu z otwartego pliku. Stosy zawierają tylko
profil. FITS i XISF zachowują własne słowa kluczowe astronomiczne.

Odznacz **Dane aparatu (EXIF)** nad przyciskiem Zapisz (Panorama i Obróbka
końcowa), aby zapisywać bez nich. **Pozycja GPS** zapisana przez aparat lub
telefon jest dołączana tylko po zaznaczeniu jej własnego pola, aby
udostępniony obraz nie zdradzał miejsca. Oba wybory są zapamiętywane.

---

## 14. Rozwiązywanie problemów

| Problem | Co spróbować |
|---|---|
| **Okno się nie pojawia** | W Windows komunikat mówi dlaczego; w Linuksie i macOS uruchom program z terminala i przeczytaj tam błąd. Okno wymaga OpenGL 2.0 lub nowszego: zaktualizuj sterownik grafiki (w starych komputerach ten od producenta układu graficznego). |
| **Program nieoczekiwanie się zamknął** | Przy następnym uruchomieniu mówi o tym pasek stanu. Szczegóły są w `crash.log` w folderze ustawień (Linux `~/.config/panostitch`, Windows `%APPDATA%\panostitch`, macOS `~/Library/Application Support/panostitch`); dołącz go, zgłaszając problem. |
| **Elementy ucięte z boku** | Przeciągnij krawędź między panelem bocznym a obrazem, by go poszerzyć. |
| **„Zajęty – poczekaj…”** | Krok wciąż trwa; poczekaj, aż zmieni się pasek stanu. |
| **Zdjęcie jest pomijane przy wczytywaniu** | Pasek stanu podaje plik i powód. Dla RAW spróbuj innego konwertera w **RAW przez**. Dla FITS `.fz` najpierw rozpakuj plik. |
| **Panorama jest prawie czarna** | Zdjęcia: kliknij **Automatyczna ekspozycja** lub zwiększ **Ekspozycja (EV)** (zdjęcia nocne często potrzebują +1,5 do +4) albo wyedytuj zdjęcia w RawTherapee (wtedy używane są ich pliki `.pp3`). FITS i inne dane liniowe: kliknij **Automatyczne rozciągnięcie**. |
| **Obrazy FITS po wczytaniu są czarne lub białe** | Automatyczne rozciągnięcie przy wczytaniu bazuje na wszystkich obrazach FITS; jedna bardzo prześwietlona lub niedoświetlona klatka może je rozregulować. Usuń takie klatki, potem kliknij **Automatyczne rozciągnięcie** (lub **Resetuj rozciąganie** i ustaw ręcznie). |
| **Obrazy FITS są zielone** | Surowe klatki z kamer kolorowych nie mają balansu bieli. Najpierw je zestackuj i skalibruj kolory albo popraw kolor wyniku w programie astronomicznym. |
| **Mało żółtych punktów** | Obniż **Próg narożników**; zwiększ **Maks. punktów**; zwiększ **Rozmiar wykrywania (px)**. |
| **Punkty głównie na trawie, niebie lub szumie** | Zwiększ **Odszumianie (σ px)** do 2–3. |
| **Zdjęcia oznaczone `NIEPOŁĄCZONE`** | Obejrzyj je: czy naprawdę zachodzą na inne zdjęcie? Zdjęcia z ręki (telefon): wybierz ustawienie **z ręki / telefon / wnętrza** i ponownie **Dopasuj**. Zwiększ **Test proporcji** (0,85–0,9) i **Maks. odległość** (0,4), obniż **Min. inlierów**, zwiększ **Odszumianie (σ px)**, potem znów **Dopasuj**. Jeśli dalej się nie udaje, włącz **pokaż niepołączone zdjęcia** i rozmieść je przez **Ctrl+przeciąganie**. |
| **Dziura w zenicie lub klatki z samym niebem niepołączone (`NIEPOŁĄCZONE`)** | Użyj plików RAW (potrzebne są ich ogniskowa i czas wykonania), zostaw **wszystkie pary** i znów kliknij **Dopasuj**: klatki z samym niebem są wtedy dopasowywane po gwiazdach. Każda klatka nieba potrzebuje kilkudziesięciu gwiazd i dobrego zachodzenia na sąsiednie. |
| **Rzędy skierowane w dół (lub nadir) niepołączone** | Ziemia fotografowana z bliska przesuwa się przy najmniejszym ruchu aparatu (paralaksa), a trawa nocą jest ciemna i to głównie szum. Pominięte zdjęcia są same próbowane jeszcze raz, według słabych szczegółów w ciemnych miejscach. Jeśli mimo to któreś zostaną: fotografuj rzędy z ziemią z głowicy panoramicznej obracającej się wokół obiektywu albo zasłoń nadir później. |
| **Chmury, woda lub inne ruchome rzeczy** | Zmieniają się między ujęciami, więc nie da się ich pewnie dopasować (klatki z samymi chmurami zwykle zostają niepołączone). Fotografuj takie części szybko jedna po drugiej albo rozmieść je ręcznie. |
| **Używana jest zła para** (linie we wszystkich kierunkach, zdjęcia w złym miejscu) | Wybierz ją w menu **Para** i kliknij **Odrzuć parę**. Z włączonym **dopracuj** większość takich par jest odrzucana automatycznie. |
| **Duchy (podwojone obiekty)** | Zostaw włączone **dopracuj** i użyj **Mieszanie → inteligentne** (domyślnie). Pozostałe problemy wynikają z rzeczy, które zmieniły się między ujęciami (np. latarka włączona tylko na jednym zdjęciu), albo z **paralaksy**: bliskie obiekty przesuwają się względem tła, gdy aparat nie obraca się wokół obiektywu („punkt nodalny”). |
| **Widoczne skoki jasności** | **◌ Winietowanie** (pasy na czystym niebie) albo **Wyrównaj**, potem dostrój każde zdjęcie przez **Jasność (zazn.)**. Plamy innego koloru: **Wyrównaj** (wyrównuje też kolor). |
| **Szew, gdzie jedno zdjęcie jest jaśniejsze z jednej strony** | **◌ Winietowanie** z włączonymi **Gradientami w każdym zdjęciu**: niebo pojaśniało podczas fotografowania (światła miasta, świt, Księżyc) albo odblask. |
| **Wygięty horyzont** | Ustaw **Pochylenie (°)** (i **Przechył (°)**, jeśli jest przekrzywiony). |
| **Mocno rozciągnięta góra lub dół** | Użyj projekcji **sferyczna**; pasek stanu ją podpowiada, gdy panorama sięga daleko w górę lub w dół. |
| **Panorama ściśnięta lub rozciągnięta** | Ustaw **Ogniskowa (× auto)**. |
| **Ogromna, zniekształcona panorama** | Zła para (sprawdź pary) albo użyj **sferyczna** / **cylindryczna** zamiast prostoliniowej. |
| **Wolno lub brak pamięci** | Włącz **RAW w połowie rozmiaru** przed wczytaniem; zmniejsz **Rozmiar podglądu (px)**. Zdjęcia w pełnej rozdzielczości potrzebują około 12 bajtów na piksel każde, około 300 MB dla zdjęcia 24 MP (75 MB w połowie rozmiaru). Przy wielu zdjęciach dopasowanie *wszystkie pary* trwa dłużej; *siatka* jest szybsza, gdy znasz układ. Gdy zapis potrzebuje więcej pamięci, niż jest wolnej, komunikat podaje, jaki **Rozmiar wyjściowy** się zmieści. |
| **Automatyczne kadrowanie zostawia tylko wąski pasek** | Panorama jest wygięta. Najpierw ją wyprostuj przez **Pochylenie (°)** i **Przechył (°)** (i wybierz odpowiednią projekcję), potem znów **Automatyczne kadrowanie**. |
| **Projekt otwiera się bez niektórych zdjęć** | Pasek stanu wymienia brakujące pliki. Zostały przeniesione lub przemianowane, i to nie razem z plikiem projektu. Przywróć je albo dodaj je ponownie i dopasuj. |
| **Cofanie nic nie robi** | Cofanie działa na ustalonych zmianach; poczekaj chwilę po ostatniej zmianie. Gdy krok trwa (*Zajęty*), cofanie czeka. |
| **Wszystko jest wolne** | Włącz **RAW w połowie rozmiaru** przed wczytaniem (RAW i FITS z kamer kolorowych); zmniejsz **Rozmiar podglądu (px)**. W karcie stackowania **Połowa rozmiaru** w Konwersji RAW. |

---

## 15. Użycie bez okna

`panocli` (`panocli.exe`) robi to, co karty, ale bez okna: na serwerze, przez
SSH, w skrypcie albo dla serii panoram przez noc. Uruchamia własny kod okna,
więc wyniki są takie same, i nigdy nie zmienia ustawień okna. `panocli --help`
wymienia polecenia, `panocli POLECENIE --help` opcje jednego z nich. Postęp
jest wypisywany w terminalu (`--quiet`: nic); kod wyjścia to 0, gdy plik
został zapisany, w przeciwnym razie 1 z komunikatem o błędzie.

| Polecenie | Co robi |
|---|---|
| `panocli pano ZDJĘCIA…` | Panorama, jak karta Panorama (zdjęcia, folder lub `.ppr`). |
| `panocli stack LIGHTY…` | Stackowanie gwiazd, jak karta Stackowanie gwiazd (także `panostack`). |
| `panocli combine STOSY…` | Stosy mono kilku filtrów połączone w kolor (Obróbka, Połącz kanały). |
| `panocli finish OBRAZ` | Obróbka: zapisany preset, rozciąganie, światło, kolor, rozmiar. |
| `panocli timelapse KLATKI…` | Wideo timelapse (MP4, WebM, GIF) lub numerowane obrazy. |
| `panocli run PROJEKT` | Zapisany projekt, wykonany jak w oknie (`.ppr`, `.stackproj`, `.tlproj`). |

**Panoramy:**

```
panocli pano zdjecia/ -o pano.tif                         # wszystkie zdjęcia z folderu
panocli pano *.NEF --preset astro --projection spherical --auto-horizon \
        --vignetting --crop -o droga_mleczna.tif
panocli pano zdjecia/ --size 50 --save-project pano.ppr -o male.jpg
panocli run pano.ppr -o pano.tif                     # projekt przygotowany w oknie
```

`--preset` day, handheld, astro, deep-sky, macro lub scan; `--projection` dowolna
z [Projekcji](#6-projekcje) (np. `cylindrical`, `fisheye`, `little_planet`);
`--blend` smart, feather, seam lub average; `--yaw`, `--pitch`, `--roll`
w stopniach; `--auto-horizon`; `--no-even-out` (zostaw jasność i kolor zdjęć takie, jak zrobione); `--vignetting` (z gradientami w każdym
zdjęciu, `--no-gradients` bez nich) albo `--corners EV` ręcznie; `--crop`
(automatyczne kadrowanie); `--fill` (wypełnij puste obszary);
`--size PROCENT`; `--no-solve` (bez astrometrii). `--pairs` wypisuje każdą parę zdjęć: dopasowane punkty, inliery i czy została przyjęta, a jeśli nie, to dlaczego. Projekt zachowuje swoje
dopasowania i ustawienia (podana opcja zmienia tylko swoje); `--rematch` dopasowuje od nowa. Dane aparatu (EXIF) ze zdjęć trafiają do panoramy: `--no-exif` je pomija, `--gps` zachowuje też pozycję GPS (`finish` ma te same dwie opcje; pola wyboru okna tu nie obowiązują).

`--pre-ev EV`, `--pre-temperature X` (−100…100 lub w kelwinach: `5500K`) i `--pre-tint X` wstępnie edytują każde
zdjęcie przed sklejeniem (zob. [Wstępna edycja zdjęć](#41-zdjęcia)); grupy projektu zachowują własną. `--ignore-orientation`: jak **Ignoruj orientację EXIF** (projekt zachowuje swój wybór). `--pre-hot-pixels` usuwa gorące piksele, `--remove-trails` znajduje ślady satelitów i samolotów i je zamalowuje; rozmiar wyjściowy jest zgłaszany, gdy powiększa części panoramy.

**Stackowanie gwiazd:**

```
panocli stack --preset milky-way --darks darks/ -o noc.tif lights/
panocli stack --mode trails --fade in --fill-gaps --auto-sky -o slady.jpg lights/
panocli stack --preset narrowband --darks darks/ --flats flats/ -o m16.fits lights/
panocli stack --preview lights/                          # szybkie sprawdzenie, nic nie jest zapisywane
```

Każde ustawienie karty ma swoją opcję: presety (`milky-way`, `trails`,
`deep-sky`, `narrowband`), klatki kalibracyjne, obszar nieba (`--horizon`,
`--auto-sky`, `--all-sky`), odrzucanie, normalizacja, ekstrakcja tła
(`--bgx`, `--bg-model rbf`, `--bg-strength`), kalibracja kolorów,
rozciąganie, a dla filtrów: `--filter 1=Ha` (koło filtrowe, które zapisuje
tylko pozycję), `--palette SHO`, `--strength SII=2`, `--green`, `--magenta`,
`--cal OIII:flats=Ha` (kalibracja filtra wzięta od innego), `--plain` (tylko
stosy, bez obrazu kolorowego). `--ignore-orientation` składa klatki tak, jak zapisała je matryca. Opcje podane z `--preset` zmieniają preset, w dowolnej kolejności (`--preset milky-way --mode accumulation` akumuluje). Na końcu wypisywany jest raport klatek
i dziennik przetwarzania. `panostack` to to samo polecenie
(`panostack OPCJE LIGHTY…`).

**Łączenie kanałów, obróbka, timelapse:**

```
panocli combine m16_Ha.fits m16_OIII.fits m16_SII.fits --palette SHO --green 0.6 -o m16.fits
panocli combine czerwony.fits=R zielony.fits=G niebieski.fits=B --stretch auto -o rgb.tif
panocli finish pano.tif --preset "Mój nocny wygląd" --long-edge 2048 -o forum.jpg
panocli finish stack.fits --stretch auto --bgx --colorcal --saturation 1.2 --mix blue=0,20,-30 -o wynik.tif
panocli timelapse klatki/ --fps 25 --resolution 4k --deflicker strong --zoom 10 -o noc.mp4
```

Filtr stosu pochodzi ze słowa kluczowego FILTER lub z nazwy albo jest
podany po `=`. `--preset` używa presetu zapisanego w karcie Obróbka;
`--look PLIK` czyta plik presetu. Format timelapse wynika z nazwy wyjścia
(`.mp4`, `.webm`, `.gif`, w przeciwnym razie numerowane obrazy); MP4 i WebM
wymagają ffmpeg.

Więcej opcji `finish`: `--texture`, `--clarity` i `--dehaze` (−1 … 1), `--temperature` (−100 … 100 lub w kelwinach, np. `3200K`) i `--tint` (−100 … 100), `--mix KOLOR=ODCIEŃ,NASYCENIE,JASNOŚĆ` (mikser kolorów, każde −100 … 100; `red`, `orange`, `yellow`, `green`, `aqua`, `blue`, `purple` lub `magenta`; powtórz dla kolejnych kolorów), `--sharpen` (0 … 5) z `--sharpen-radius`, `--bg-rbf` (model RBF dla `--bgx`) oraz `--fisheye` dla trybu rybiego oka: bez wartości koło obrazu jest znajdowane na obrazie, albo podaj je jako `CX,CY,R` (ułamki szerokości); `--fisheye-black` zaczernia otoczenie. Przy stackowaniu `--bg-fisheye` mierzy tło tylko wewnątrz koła obrazu.

**Ruch kamery i odcięte końce timelapse’u:** `--zoom` i `--pan` podaje się w procentach, jak na karcie (`--zoom 10`; wartość do 0.5 jest czytana jako ułamek, więc `0.1` to też 10 %). `--skip-first N` i `--skip-last N` pomijają pierwsze i ostatnie N klatek.

**Czyszczenie timelapse’u sąsiednimi klatkami** (w karcie Timelapse: **Czyszczenie**, rozdział 10): `--hot-pixels` usuwa gorące piksele (jasne punkty w tym samym miejscu każdej klatki); `--remove-trails` usuwa z nieba ślady samolotów, satelitów i meteorów; `--sky-frames N` uśrednia niebo z N klatek wyrównanych do gwiazd (3, 5, 7 lub 9: mniej migotania gwiazd i szumu nieba), `--foreground-frames N` pierwszy plan z N klatek (mniej szumu). `--sky-mask PLIK` wskazuje do tego niebo (biały = niebo, czarny = pierwszy plan, szary = mieszanina; dowolny rozmiar); bez niej niebo jest wykrywane samo.

**Mniej pamięci:** serwer, współdzielony komputer albo kontener mogą dać
programowi mniej pamięci, niż ma maszyna. Limity kontenerów (cgroups
w Linuksie) są przestrzegane same; `PANOSTITCH_MAX_MEMORY=6` ogranicza
program do 6 GB w każdym systemie (także w oknie). Zdjęcia są wtedy
wczytywane po mniej naraz, a plik zbyt duży do zapisu podaje, jaki rozmiar
wyjściowy się zmieści.

**Łączenie z własnego programu w Rust:** dodaj PanoStitch jako zależność
(`panostitch = { path = "…/PanoStitch" }` w swoim `Cargo.toml`), potem:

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

`examples/scripted.rs` to kompletny przykład
(`cargo run --release --example scripted -- a.NEF b.NEF c.NEF`).
`stitch_files(paths, params, raw_half, log)` wczytuje i łączy;
`stitch(images, params, log)` łączy zdjęcia już będące w pamięci.
Pola `StitchParams` z wartościami domyślnymi:

| Pole | Domyślnie | Znaczenie |
|---|---|---|
| `layout` | Layout::All | które pary dopasowywać: `All`, `Sequential`, `Grid` |
| `cols`, `snake` | 0 (wszystkie zdjęcia), `false` | układ siatki |
| `refine` | `true` | globalne dopracowanie |
| `feature_scale` | `0.5` | skala wykrywania |
| `nkeypoints` | `5000` |  |
| `denoise` | `1.5` |  |
| `ratio` | `0.8` |  |
| `max_distance` | `0.35` |  |
| `model` | `Model::Homography` | `Homography`, `Affine`, `Similarity`, `Translation` |
| `ransac_thresh` | `5.0` |  |
| `min_inliers` | `20` |  |
| `projection` | `Projection::Cylindrical` | dowolna z [Projekcji](#6-projekcje), np. `Fisheye`, `LittlePlanet`, `Mollweide` |
| `blend` | `Blend::Smart` | `Smart`, `Feather`, `Seam`, `Average` |
| `sharpness` | `3.0` | tryb przenikania: wyżej = węższe przejścia |

**Mozaika FITS z rozciągniętym TIFF i liniowym wynikiem FITS:**

```rust
use panostitch::stitcher::{Model, Projection, StitchParams};

let p = StitchParams { model: Model::Similarity, refine: false,
                       projection: Projection::Rectilinear, denoise: 0.75, ..Default::default() };
let mosaic = stitcher::stitch_files(&tiles, &p, false, &mut |_| {})?;
io::save_panorama("mosaic.fits", &mosaic)?;                          // liniowo
let (black, mid, white) = stitcher::auto_stretch(&mosaic, 0.25, 2.8);
io::save_panorama("mosaic.tif", &stitcher::hist_stretch(&mosaic, black, mid, white))?;
```

Stackowanie gwiazd z kodu: wypełnij `stacker::StackConfig` (zaczynając od
`StackConfig::default()`) i wywołaj
`stacker::stack(&config, false, &progress, None)`.

---

## 16. Pliki

| Plik | Do czego służy |
|---|---|
| `panostitch` (`panostitch.exe`, `PanoStitch.app`) | Program (okno). |
| `panocli` (`panocli.exe`) | Wszystko z wiersza poleceń, bez okna (`panocli --help`). |
| `panostack` (`panostack.exe`) | Stackowanie gwiazd z wiersza poleceń (`panostack --help`, to samo co `panocli stack`). |
| `*.ppr`, `*.stackproj`, `*.tlproj` | Twoje pliki projektów (gdziekolwiek je zapiszesz). |
| `ui.toml` w folderze ustawień | Przełączniki wyglądu i język (zob. [Uruchamianie programu](#12-uruchamianie-programu)). |
| `remembered/`, `recent_projects.txt`, `last_folder.txt` w folderze ustawień | Ustawienia zapamiętane na następną sesję, ostatnie projekty, folder, w którym zaczynają okna wyboru plików. Usuń je, by zacząć od nowa. |
| `docs/manual_pl.md` | Ten podręcznik (polski). |
| `docs/manual_en.md`, `docs/manual_cs.md`, `docs/manual_de.md`, `docs/manual_es.md`, `docs/manual_fr.md` | Podręcznik po angielsku, czesku, niemiecku, hiszpańsku i francusku. |

Kod źródłowy (by samemu zbudować program):

| Ścieżka | Zawartość |
|---|---|
| `Cargo.toml` | Projekt i biblioteki, których używa. |
| `src/image.rs`, `src/io/` | Obrazy; wczytywanie i zapis (JPEG, PNG, TIFF, BMP, RAW, FITS, XISF). |
| `src/stitcher/` | Łączenie: punkty, dopasowanie, rozmieszczenie, dopracowanie, projekcje, mieszanie. |
| `src/stacker/` | Stackowanie gwiazd. |
| `src/finish.rs` | Obróbka: geometria, rozciągania (MTF, arcsinh, GHS), balans bieli, światło, krzywe, kolor, szczegóły. |
| `src/gui/` | Okno: cztery karty, okna wyboru plików, wbudowany podręcznik i teksty okna w sześciu językach (`i18n_*.rs`). |
| `src/cli.rs` | Wiersz poleceń (`panocli`). |
| `src/bin/` | Programy: `panostitch` (okno), `panocli` i `panostack`. |
| `tests/` | Testy: stackowanie na syntetycznych scenach nocnych, łączenie, obróbka, formaty plików, karty okna (także klikane tak jak przez użytkownika) i wiersz poleceń. Uruchom je przez `cargo test --release`. |
| `examples/scripted.rs` | Używanie łączenia z własnego kodu w Rust. |

---

## 17. Częste pytania

**Czy jest darmowy? Czy wysyła gdzieś moje zdjęcia?**
Jest darmowy i otwarty (GNU GPL 3 lub nowsza): bez konta, bez reklam, bez subskrypcji. Nigdy nie łączy się z internetem; zdjęcia zostają na twoim komputerze.

**Windows lub macOS ostrzega przy uruchamianiu.**
Pliki do pobrania nie są jeszcze podpisane (certyfikaty podpisu kosztują). Ostrzeżenie dotyczy braku podpisu, a nie czegoś znalezionego w programie. Jak mimo to go uruchomić: [Uruchamianie programu](#12-uruchamianie-programu).

**Gdzie jest karta Stackowanie gwiazd (albo astrometria, FITS)?**
W trybie **☀ Dzień** narzędzia do nocnego nieba są ukryte. Kliknij **★ Noc** w prawym górnym rogu. Ukrycie nie zmienia żadnego ustawienia.

**Wynik jest czarny, szary albo mdły.**
Zdjęcia nocne i klatki astronomiczne są *liniowe*: światło takie, jak zostało zmierzone, które wygląda ciemno, dopóki się go nie rozciągnie. Kliknij **Automatyczne rozciągnięcie** (w karcie Panorama także **Automatyczna ekspozycja**). Plik zapisany jako **Liniowy (do obróbki)** (FITS, XISF, TIFF) wygląda ciemno w zwykłych przeglądarkach; to normalne, jest przeznaczony do dalszej obróbki. Obraz do oglądania zapisz jako **Rozciągnięty (do oglądania)** albo JPEG / PNG. **Widok** → **Jak zostanie zapisany** pokazuje, co znajdzie się w pliku; zobacz [Zapisywanie](#13-zapisywanie).

**Niektóre zdjęcia zostają `NIEPOŁĄCZONE`.**
Sprawdź, czy każde naprawdę zachodzi na sąsiednie (o jedną trzecią lub więcej). Zdjęcia z ręki lub z telefonu: wybierz ustawienie **z ręki / telefon / wnętrza** i ponownie **Dopasuj**. Klatki z samym niebem potrzebują plików RAW i **wszystkie pary**: wtedy są dopasowywane po gwiazdach. Ziemia blisko aparatu przesuwa się między ujęciami (paralaksa) i może się wcale nie dopasować. Więcej w [Rozwiązywaniu problemów](#14-rozwiązywanie-problemów); w ostateczności włącz **pokaż niepołączone zdjęcia** i umieść je przez **Ctrl+przeciągnij**.

**Na stacku są małe kolorowe kreski lub kropki.**
Gorące piksele matrycy: wyrównanie klatek do gwiazd rozciąga każdy w krótką czerwoną, zieloną lub niebieską kreskę. Najlepiej zrób darki (ta sama ekspozycja, ISO i temperatura, z zakrytym obiektywem) i dodaj je. Bez darków usuwa je **Usuń gorące piksele** (Stackowanie gwiazd, pod klatkami light).

**Działa wolno albo brakuje pamięci.**
Przed wczytaniem włącz **RAW w połowie rozmiaru** (Panorama: **Zaawansowane** w lewej kolumnie; Stackowanie gwiazd: **Połowa rozmiaru**): 4× szybciej, ćwierć pamięci. W karcie Panorama pliki RAW są do zapisu wczytywane ponownie w pełnym rozmiarze. Gdy zapis potrzebuje więcej pamięci, niż jest wolnej, komunikat podaje, który **Rozmiar wyniku** się zmieści.

**Pliki RAW z mojego aparatu się nie wczytują albo są obrócone.**
Spróbuj innego konwertera w **RAW przez**; dla aparatu, którego wbudowany dekoder nie zna, zainstaluj LibRaw i wybierz **libraw**. Zdjęcia obrócone źle (robione pionowo w górę, pomieszane znaczniki orientacji): **Ignoruj orientację EXIF**. Zobacz [Pliki RAW](#11-pliki-raw).

**W jakim formacie zapisać?**
Do udostępnienia lub druku: JPEG (mały) albo 16-bitowy TIFF (najlepsza jakość). Do dalszej obróbki w karcie Obróbka, Sirilu lub PixInsighcie: FITS albo XISF, **Liniowy (do obróbki)**. Zobacz [Zapisywanie](#13-zapisywanie).

**Czy da się go używać bez okna?**
Tak: `panocli` robi z terminala to, co karty (`panocli --help`), a `panocli run` ponownie uruchamia projekt zapisany w oknie, np. na innych zdjęciach. Zobacz [Użycie bez okna](#15-użycie-bez-okna).

**Coś nie działa albo masz pomysł?**
Zgłoś to na [stronie zgłoszeń (issues)](https://github.com/AstroGibbon363/panostitch/issues): co zrobiłeś, co się stało, wersję PanoStitch i swój system. Zrzuty ekranu pomagają; jeśli program się zamknął, dołącz `crash.log` (zobacz [Rozwiązywanie problemów](#14-rozwiązywanie-problemów)). Potrzebne jest darmowe konto GitHub.
