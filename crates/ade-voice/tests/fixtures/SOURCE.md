# Voice fixtures

| File | Language | Source | License | Expected words |
| - | - | - | - | - |
| `ru_fleurs.pcm.gz` | Russian | [FLEURS](https://huggingface.co/datasets/google/fleurs) `ru_ru` clip `15443112433434816718.wav` | CC-BY-4.0 | «это пятый», «года» |
| `kk_fleurs.pcm.gz` | Kazakh | [FLEURS](https://huggingface.co/datasets/google/fleurs) `kk_kz` clip `13992666318746195366.wav` | CC-BY-4.0 | «полиция», «айтты» |

Raw audio is 16 kHz mono little-endian `f32`, gzip-compressed. Reference transcripts in FLEURS `dev.tsv` (normalized):

- RU: `это пятый cep мартейи за четыре года`
- KK: `полиция дене онда шамамен бір күн болғанын айтты`

TinyASR may differ in spelling and numerals; tests check for the stable words above.
