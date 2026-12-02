# Automaty komórkowe

Pakiet zawiera bibliotekę do symulacji automatów komórkowych oraz aplikację terminalową. Gotowe reguły to Gra w życie Conwaya, Brian’s Brain i mrówka Langtona.

## Uruchamianie

Potrzebne są Rust 1.85 lub nowszy i Cargo. Polecenia uruchom w katalogu zawierającym `Cargo.toml`.

```sh
cargo run --locked -- --help
cargo run --locked -- --rule life --pattern wzorce/life_glider.txt --width 20 --height 10 --edge wrap --steps 20 --delay 100
cargo run --locked -- --rule brain --pattern wzorce/brain_block.txt --width 15 --height 9 --steps 10
cargo run --locked -- --rule ant --pattern wzorce/ant_single.txt --width 21 --height 11 --steps 50
cargo test --locked
```

| Opcja | Znaczenie | Domyślnie |
| --- | --- | --- |
| `--rule` | `life`, `brain` lub `ant` | `life` |
| `--pattern` | Ścieżka do pliku tekstowego UTF-8 | Losowa siatka |
| `--width` | Szerokość siatki | `60` |
| `--height` | Wysokość siatki | `24` |
| `--edge` | `dead` lub `wrap` | `dead` |
| `--steps` | Liczba przejść do następnego pokolenia | `100` |
| `--delay` | Opóźnienie między klatkami w milisekundach | `100` |

## Struktura projektu

| Plik lub katalog | Rola |
| --- | --- |
| `src/lib.rs` | Deklaruje moduły biblioteki i udostępnia jej publiczne API. |
| `src/cell.rs` | Definiuje cechy `Cell` i `Rule` oraz pozycje sąsiadów. |
| `src/grid.rs` | Przechowuje komórki, obsługuje krawędzie, tekstowe wzorce i oblicza kolejne pokolenie. |
| `src/rules.rs` | Definiuje stany i reguły trzech automatów. |
| `src/simulation.rs` | Łączy siatkę z regułą i liczy udane kroki. |
| `src/error.rs` | Definiuje wspólny typ błędów biblioteki. |
| `src/run.rs` | Wczytuje i centruje wzorzec albo przygotowuje losowy stan początkowy. |
| `src/cli.rs` | Deklaruje i parsuje opcje terminalowe. |
| `src/main.rs` | Uruchamia wybraną symulację, wyświetla klatki i zgłasza błędy. |
| `wzorce/` | Zawiera pięć plików dołączonych do polecenia. |
| `ADDITIONS` | Zawiera identyfikatory rozszerzeń. Plik jest pusty, ponieważ w dostarczonym poleceniu brakuje sekcji 3. |

## Zasady uzupełniające

- Współrzędne siatki zaczynają się od zera. Oś `x` rośnie w prawo, a oś `y` w dół. W komunikatach parsera wiersze i kolumny są numerowane od 1. Komórka odpowiada jednemu znakowi Unicode. Akceptowane są końce wierszy LF i CRLF.
- Jeśli po wyśrodkowaniu zostaje nieparzysta liczba wolnych kolumn lub wierszy, dodatkowe miejsce pozostaje z prawej lub u dołu.
- `--steps 0` pokazuje wyłącznie pokolenie 0. Dla `N` kroków aplikacja pokazuje pokolenia od 0 do `N`, z opóźnieniem między kolejnymi klatkami. Przy przekierowaniu wyjścia aplikacja zapisuje wszystkie klatki bez kodów sterujących terminalem.
- `--delay-ms` jest aliasem `--delay`. W losowej siatce szansa na żywą komórkę wynosi 25% w Grze w życie. W Brian’s Brain szanse na stan włączony i umierający wynoszą odpowiednio 20% i 10%. W automacie Langtona oba kolory są jednakowo prawdopodobne, a prawdopodobieństwo obecności mrówki w komórce wynosi 1/16. Jej kierunek jest losowany z czterech możliwości.
- Symbole Gry w życie to `.` i `#`, a Brian’s Brain dodatkowo używa `o` dla komórki umierającej. Dla mrówki `.` oznacza pole białe, `#` pole czarne, a kierunki góra, prawo, dół, lewo kodują kolejno `^ > v <` na białym polu i `U R D L` na czarnym.
- Gdy do jednej komórki chce wejść kilka mrówek, zachowana zostaje pierwsza według kolejności sąsiadów. Każda mrówka odwraca kolor swojego pola startowego.
- `Cargo.lock` ustala wersje zależności używane do budowy aplikacji. Bezpośrednie zależności projektu to `clap`, `rand` i `thiserror`.

## Kolejność sąsiadów w `Rule::next`

`Neighbourhood::offsets` podaje pary `(dx, dy)` względem aktualnej komórki. `Grid::step` przekazuje referencje do komórek w tej samej kolejności.

| Sąsiedztwo | Kolejność |
| --- | --- |
| Moore’a | góra, góra-prawo, prawo, dół-prawo, dół, dół-lewo, lewo, góra-lewo |
| von Neumanna | góra, prawo, dół, lewo |

Na małym torusie kilka pozycji może wskazywać tę samą komórkę. Każda pozycja pozostaje osobnym elementem sąsiedztwa.

## Ulubiony moduł

Moim ulubionym modułem jest `rules.rs`, szczególnie implementacja mrówki Langtona. Reguła wylicza nowy stan tylko jednej komórki. Odwrócenie koloru zależy od mrówki, która na niej stała, a przybycie kolejnej zależy od komórek obok. Przykład pokazuje, jak z lokalnych decyzji powstaje ruch po całej siatce, bez przekazywania regule dostępu do całej planszy.
