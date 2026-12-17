# ARA 1251 — Consultor de Preços

**English** · [Português](README.pt-BR.md) · [Español](README.es.md) — [README.md](README.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="120" alt="logo">

> Uma mesa de precificação com etiquetas douradas neon: diagnostica gargalos de margem, sinaliza itens abaixo do custo e de margem fina, detecta preços muito acima da concorrência e sugere um preço mais saudável para cada produto — local e privado.

Local, privado e trilíngue (EN/PT/ES) — parte da família ARA 12xx (Trabalho, Negócios & Produção).

## O que faz

Para cada item (custo, preço, unidades vendidas, preço do concorrente) calcula margem %, markup %, contribuição total e um status — crítico (abaixo do custo), fino (margem abaixo de 15%), risco premium (mais de 10% acima do concorrente) ou saudável — além do preço sugerido para margem-alvo de 30%.

## Demo (determinística, offline)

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

Entrada de exemplo: [`exemplo/dados.json`](exemplo/dados.json)

```bash
./bin/ara1251 diagnose exemplo/dados.json
```

## Print da tela

![print](assets/print.png)

## Gráfico

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1251 serve   # http://127.0.0.1:12510
```

Depois abra a página: inglês por padrão, seletor EN/PT/ES no canto e preferência salva no navegador (localStorage).

## API

API JSON no mesmo servidor local:

- `GET /api/health` → `{"ok":true,"agente":"ara1251","porta":12510}`
- `GET /api/demo`
- `POST /api/diagnose`

## Testes

```bash
make check
```

## Privacidade

Roda só em `127.0.0.1`, só biblioteca padrão, zero dependências, sem nuvem, sem telemetria, sem rede externa. Seus números nunca saem da sua máquina.

## Limites honestos

Limites honestos: organizador local de preços a partir dos números que você fornece. Não substitui profissional de precificação/finanças, pesquisa de mercado nem orientação tributária oficial.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
