# ARA 1251 — Pricing Consultant

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) — [README.md](README.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo">

> A pricing desk with neon-gold tags: it diagnoses margin bottlenecks, flags below-cost and thin-margin items, spots prices far above competitors and suggests a healthier price for every product — local and private.

Local, private, trilingual (EN/PT/ES) — part of the ARA 12xx family (Work, Business & Production).

## What it does

For each item (cost, price, units sold, competitor price) it computes margin %, markup %, total contribution and a status — critical (below cost), thin (margin under 15%), premium-risk (over 10% above competitor) or healthy — plus a suggested price for a 30% target margin.

## Demo (deterministic, offline)

```bash
./bin/ara1251 demo
```

```json
{
  "summary": {
    "avgMarginPct": 26.31,
    "totalContribution": 6019.5,
    "critical": 1,
    "thin": 1,
    "healthy": 0
  },
  "items": [
    {
      "name": "Notebook A5",
      "marginPct": 46.31,
      "markupPct": 86.25,
      "contribution": 2208.0,
      "status": "premium-risk",
      "suggestion": "justify-premium-or-match",
      "suggestedPrice": 11.43
    },
    {
      "name": "Gel pen",
      "marginPct": -9.09,
      "markupPct": -8.33,
      "contribution": -180.0,
      "status": "critical",
      "suggestion": "raise-price-or-cut-cost",
      "suggestedPrice": 3.43
    },
    {
      "name": "Desk lamp",
      "marginPct": 53.28,
      "markupPct": 114.05,
      "contribution": 3592.5,
      "status": "premium-risk",
      "suggestion": "justify-premium-or-match",
      "suggestedPrice": 60.0
    },
    {
      "name": "Mug",
      "marginPct": 14.73,
      "markupPct": 17.27,
      "contribution": 399.0,
      "status": "thin",
      "suggestion": "raise-price-or-bundle",
      "suggestedPrice": 15.71
    }
  ]
}
```

Example input: [`exemplo/dados.json`](exemplo/dados.json)

```bash
./bin/ara1251 diagnose exemplo/dados.json
```

## Screenshot

![print](assets/print.png)

## Chart

![grafico](assets/grafico.svg)

## Run

```bash
./bin/ara1251 serve   # http://127.0.0.1:12510
```

Then open the page: English by default, EN/PT/ES selector in the corner, preference saved in your browser (localStorage).

## API

JSON API on the same local server:

- `GET /api/health` → `{"ok":true,"agente":"ara1251","porta":12510}`
- `GET /api/demo`
- `POST /api/diagnose`

## Tests

```bash
make check
```

## Privacy

Runs only on `127.0.0.1`, standard library only, zero dependencies, no cloud, no telemetry, no external network. Your numbers never leave your machine.

## Honest limits

Honest limits: a local pricing organizer based on numbers you provide. It does not replace a pricing/finance professional, market research or official tax guidance.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
