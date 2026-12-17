# ARA 1251 — Consultor de Precios

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) — [README.md](README.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo">

> Una mesa de precios con etiquetas doradas neón: diagnostica cuellos de botella de margen, marca artículos bajo costo y de margen fino, detecta precios muy por encima de la competencia y sugiere un precio más sano para cada producto — local y privado.

Local, privado y trilingüe (EN/PT/ES) — parte de la familia ARA 12xx (Trabajo, Negocios y Producción).

## Qué hace

Para cada artículo (costo, precio, unidades vendidas, precio de la competencia) calcula margen %, markup %, contribución total y un estado — crítico (bajo costo), fino (margen bajo 15%), riesgo premium (más de 10% sobre la competencia) o sano — además del precio sugerido para un margen objetivo del 30%.

## Demo (determinista, sin conexión)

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

Entrada de ejemplo: [`exemplo/dados.json`](exemplo/dados.json)

```bash
./bin/ara1251 diagnose exemplo/dados.json
```

## Captura

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Cómo ejecutar

```bash
./bin/ara1251 serve   # http://127.0.0.1:12510
```

Luego abre la página: inglés por defecto, selector EN/PT/ES en la esquina y preferencia guardada en el navegador (localStorage).

## API

API JSON en el mismo servidor local:

- `GET /api/health` → `{"ok":true,"agente":"ara1251","porta":12510}`
- `GET /api/demo`
- `POST /api/diagnose`

## Pruebas

```bash
make check
```

## Privacidad

Funciona solo en `127.0.0.1`, solo biblioteca estándar, cero dependencias, sin nube, sin telemetría, sin red externa. Tus números nunca salen de tu máquina.

## Límites honestos

Límites honestos: organizador local de precios a partir de los números que aportas. No sustituye a un profesional de precios/finanzas, investigación de mercado ni orientación tributaria oficial.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
