import april from './music/april.mp3'
import coffee from './music/coffee.mp3'
import day from './music/day.mp3'
import fire from './music/fire.mp3'
import roof from './music/roof.mp3'
import tokyo from './music/tokyo.mp3'

export type Record = { id: string; name: string; file: string; seconds: number; color: string; cover: string; art: string; label: string }

/**
 * The records in the crate, lo-fi songs by HoliznaCC0 (CC0).
 * `art` is the picture on the sleeve, `label` the one on the record, 14 by 14. It must not look the same turned, or the record seems to stand still.
 * A file starts with 0.1 s of its own end, so it can go round without a gap.
 */
export const records: Record[] = [
  {
    id: 'april',
    name: 'April Showers',
    file: april,
    seconds: 126.68,
    color: '#12a873',
    cover: 'linear-gradient(150deg, #1fc48a, #06402f)',
    art: '....#.... ..#####.. .#######. ######### #.#.#.#.# ....#.... ....#.... ..#.#.... ..###....',
    label: 'M7 2.1a4.9 4.9 0 0 1 4.9 4.9q-1.2-1-2.4 0-1.25-1-2.5 0-1.25-1-2.5 0-1.2-1-2.4 0A4.9 4.9 0 0 1 7 2.1zM6.5 6.5h1v3.9a1.5 1.5 0 0 1-3 0h1a.5.5 0 0 0 1 0z',
  },
  {
    id: 'tokyo',
    name: 'Tokyo Sunset',
    file: tokyo,
    seconds: 135.77,
    color: '#ff4f7b',
    cover: 'linear-gradient(150deg, #ff9a4d, #c2185b)',
    art: '#.......# ######### ..#...#.. .#######. ..#...#.. ..#...#.. ..#...#.. ..#...#.. ..#...#..',
    label: 'M2.2 2.9h9.6v1.5H2.2zM3.2 5.7h7.6v1.1H3.2zM4 4.4h1.3v7H4zM8.7 4.4H10v7H8.7z',
  },
  {
    id: 'day',
    name: 'The Last Long Day',
    file: day,
    seconds: 139.97,
    color: '#f2a100',
    cover: 'linear-gradient(150deg, #ffc832, #e8590c)',
    art: '....#.... .#.....#. ...###... ..#####.. #.#####.# ......... ######### ......... .#######.',
    label: 'M3.5 8.2a3.5 3.5 0 0 1 7 0zM6.5 2h1v1.7h-1zM10.5 3.9l.7.7-.9.9-.7-.7zM3.5 3.9l.9.9-.7.7-.9-.9zM2 9.3h10v1.1H2zM3.8 11.2h6.4v1H3.8z',
  },
  {
    id: 'roof',
    name: 'Roof Tops',
    file: roof,
    seconds: 211.71,
    color: '#8a63ff',
    cover: 'linear-gradient(150deg, #8a63ff, #24124f)',
    art: '.......#. ......... ....#.#.. ...####.. ..#####.. .#######. ..#####.. ..##.##.. ..##.##..',
    label: 'M7 2.2l4.9 4.3-.8.9-.7-.6v4.4H8.1V8.3H5.9v2.9H3.6V6.8l-.7.6-.8-.9z',
  },
  {
    id: 'fire',
    name: 'Fire Place',
    file: fire,
    seconds: 166.65,
    color: '#e5342b',
    cover: 'linear-gradient(150deg, #f04a2f, #4a0716)',
    art: '....#.... ...##.... ...###.#. ..####.#. .#######. .###.###. .##...##. .##...##. ..#####..',
    label: 'M7.3 1.9C7.6 4 10.5 5.2 10.5 8.3a3.5 3.5 0 0 1-7 0c0-1.3.6-2.3 1.3-3 .1.8.5 1.3 1 1.4-.1-1.9.4-3.5 1.5-4.8z',
  },
  {
    id: 'coffee',
    name: 'Morning Coffee',
    file: coffee,
    seconds: 191.64,
    color: '#2f7bff',
    cover: 'linear-gradient(150deg, #4f9dff, #0b1f63)',
    art: '..#..#... ...#..#.. ..#..#... ......... #######.. ######### #######.# ########. .#####...',
    label: 'M2.8 5.3h6.7v.6h.5a1.7 1.7 0 0 1 0 3.4h-.7a3 3 0 0 1-2.7 1.9h-.9a2.9 2.9 0 0 1-2.9-2.9zM9.5 6.8v1.6h.4a.8.8 0 0 0 0-1.6zM4.5 2.5h.9v1.8h-.9zM7 2.5h.9v1.8H7z',
  },
]
