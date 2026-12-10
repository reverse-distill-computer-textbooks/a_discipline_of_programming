# A Discipline of Programming: Study companion

Original notes and runnable examples for Edsger W. Dijkstra's *A Discipline of Programming* (Prentice-Hall, 1976, ISBN 0-13-215871-X). The 28 Markdown chapters follow the print edition's chapter 0–27 order. The edition's published contents is chapter-level; each page’s subsections are companion labels, not claims about the book's headings. The book is not included.

## Read

- Begin with [the guide map and lab](start.md).
- Browse individual [Markdown chapters](chapters/).
- Run the searchable reader locally: `python3 -m http.server 8000 --bind 127.0.0.1` from the repository root, then open `http://127.0.0.1:8000/`. The reader loads pinned renderer and syntax-highlighting assets from CDNs. The Markdown and programs can be used offline.

## Run the labs

Python 3.10+ and a Rust compiler supporting the 2021 edition; no language dependencies.

```sh
python3 examples/guarded.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/guarded.rs -o /tmp/dijkstra-guarded
/tmp/dijkstra-guarded
rustc --edition=2021 --test examples/guarded.rs -o /tmp/dijkstra-guarded-test
/tmp/dijkstra-guarded-test
```

Both demos print `wp=110 wlp=111`. Each exhaustive test includes 512 three-state transition graphs × eight postconditions × three starting states (12,288 checks) against a path-based oracle.

For chapters 13–14, the ordering lab compares next-permutation and three-way partition:

```sh
python3 examples/ordering.py
rustc --edition=2021 examples/ordering.rs -o /tmp/dijkstra-ordering
/tmp/dijkstra-ordering
rustc --edition=2021 --test examples/ordering.rs -o /tmp/dijkstra-ordering-test
/tmp/dijkstra-ordering-test
```

## Sources and license

- [Edition record at TU Eindhoven](https://research.tue.nl/en/publications/a-discipline-of-programming/).
- [Original edition contents, printed pp. vii–viii](https://seriouscomputerist.atariverse.com/media/pdf/book/Discipline%20of%20Programming.pdf#page=7), checked against its title page and ISBN.
- [Dijkstra's guarded-command manuscript, EWD472](https://www.cs.utexas.edu/~EWD/transcriptions/EWD04xx/EWD472.html), for independent terminology and examples of the method.

Original companion material is MIT licensed; the textbook and cited material are not relicensed.
