# Third-party notices

CartaColibri's own code is licensed under the Apache License 2.0 (see `LICENSE` and `NOTICE`).
The components below are not relicensed: they keep their own licences.

| Component | Author | Licence | Source | Where |
|---|---|---|---|---|
| tiny_http 0.12.0 (with one local fix in `src/util/equal_reader.rs`, see `Cargo.toml`) | Pierre Krieger, Corey Farwell and the tiny-http contributors | MIT OR Apache-2.0 (`vendor/tiny_http/LICENSE-MIT`, `vendor/tiny_http/LICENSE-APACHE`) | https://github.com/tiny-http/tiny-http | `vendor/tiny_http/` |

Other Rust dependencies are resolved by Cargo (see `Cargo.lock`); their licences are restricted to the allow-list in `deny.toml` (checked with `cargo deny`).

External programs are only called, never bundled: the [Colibrì](https://github.com/JustVugg/colibri) engine (JustVugg, Apache-2.0) over its public HTTP gateway, optional Tesseract and Poppler tools, and [LegatorOCR](https://github.com/chiuta/LegatorOCR) (separate project).
