# Measuring what CartaColibri needs on your computer

This page gives no promised figures. It shows how to measure the real requirements on your own
machine with the benchmark that ships in the repository, and what to write down so results can be
compared. (The measured numbers for a reference machine are still to be added by the author.)

CartaColibri has two parts with very different needs:

1. **The library** (indexing, search, digests, analyses): runs on the processor, with the program's
   own index file (`index.sqlite`) in the state folder (`~/.cartacolibri`, or `CARTACOLIBRI_HOME`).
2. **The AI answers**: done by the separate Colibri engine, whose needs depend on the model. Pick a
   model whose file is smaller than your free RAM, and start with a small one (see the README and
   Colibri's own documentation).

## Measuring the library part

Build the release program, then run the scale benchmark. It generates a synthetic library (random
words, a few duplicated and dated documents, so nothing of yours is used), runs the real program on
it and prints the time and the peak memory seen so far for each step.

    cargo build --release
    python3 scripts/bench.py --docs 2000
    python3 scripts/bench.py --docs 50000 --keep   # the default size; --keep leaves the files

Steps reported: first indexing, re-indexing with nothing changed, re-indexing after one new file,
index size, eight kinds of search, and the whole-library analyses (entities, chronology, duplicates,
conflicts, topics, dossier). Peak memory is cumulative ("so far"): it only grows from line to line.

## What to record with the result

* Processor model and number of cores; total RAM; the drive type (SSD or hard disk).
* Operating system and program version (`cartacolibri --version` if available, else the commit).
* The `--docs` value and the size of the generated text printed on the first line.

## A small sample corpus

The benchmark's synthetic library doubles as a small sample corpus: `--docs 200 --keep` gives a
few hundred files in a temporary folder that you can add with `cartacolibri add <folder>`. It is
random text, evidently synthetic, and carries no licence concerns.

## Not yet measured

The Linux release build and the benchmark were not run for this page (the build did not finish
within the working session), so no figure is stated here.
