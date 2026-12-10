# Test: PRE-MIX

Two M457 4×2 pre-mixers and the M457A master.

## Automated

From the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs PreMix.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists:

- links: every link in this repo's Markdown and HTML resolves, files tracked by git, `#anchors` on their headings
- rust: `cargo test` of `wbs-premix` in the Audio Tap's checkout
- browser: the XTM built and opened headless, MIXERS → PRE-MIX pressed: at least 3 modules; M457, M457A shown; no part spilling out of a module, no script error
- api (when the Tap answers on :8467, GET only): `/api/premix` answers 200 JSON with the listed keys

Exit 0: every part passed or was skipped. A failure says why under the summary table; the screenshot is in the scratch folder.

## By hand

Start the Audio Tap (`http://localhost:8467`) and open the XTM.

1. Open MIXERS → PRE-MIX. Pick a source on an M457 INPUT: the signal lamp lights while it has level.
2. Turn SENSITIVITY (−15 … +15 dB) and MIXER LEVEL (OFF … +10 dB): the bus bars follow.
3. Press A, then B: the input goes onto that summing bus.
4. On the M457A press MIX or EXT per channel and turn MASTER LEVEL: the `wbs-premix-…` flow follows.

## Links

[.github/workflows/links.yml](.github/workflows/links.yml) checks every Markdown link on each push, pull request and weekly
(two at a time; a 429 counts as fine). Outside links from here: add `--external` to the command above.
