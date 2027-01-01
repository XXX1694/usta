# Usage

Where the money of the last 7 or 30 days went, by project, model and session. An estimate in the prices of the API.

## Sub-features

- `usage-sum`: a sentence with the sum, then bars.
- `usage-silent`: names an agent that does not tell its price.

## How to get to it (user POV)

- The limit cell of the bar, or `Settings` > `Usage`.

## Driving it with the driver

One picture: `scripts/play.sh feature usage`.

Preconditions:

- Scene `home`.

Steps:

- **Open.** `click id:bar-plan`. `Settings` opens at `id:settings-usage-chapter`.

## Gotchas

- On a plan nobody pays these sums. They say what weighs.
