<p align="center"><img src="assets/demo.gif" alt="ARA 1003 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1003 logo" width="120"></p>

# ARA 1003 — Guardião de Rios

**Risco de enchente, erosão, poluição e seca por trecho — com plano de prevenção, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1003/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1003 protege rios prevenindo riscos: a partir de notas 0–10 por trecho, calcula o risco geral ponderado, classifica baixo / moderado / alto / crítico, acha o risco dominante, monta o plano de prevenção e ordena os trechos por prioridade.

- Matriz de riscos com semáforos (enchente, erosão, poluição, seca)
- Plano de prevenção por trecho guiado pelo risco dominante
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1003](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1003 demo
./bin/ara1003 assess exemplo/trechos.json
./bin/ara1003 grafico assets/grafico.svg
./bin/ara1003 serve   # http://127.0.0.1:10030
make check
```

## Demo determinística

```text
ARA 1003 — River Guardian (demo, 2026-12-17)
- Foz Serena       overall  6.57 high     flood 8.4 erosion 6.1 pollution 7.2 drought 2.0
- Bridge km 42     overall  5.47 moderate flood 7.1 erosion 5.4 pollution 4.8 drought 2.9
5 reaches · worst Foz Serena
```

## Entrada de exemplo

See [`exemplo/`](exemplo/) — fictional, fixed data (reference date 2026-12-17), fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1003","porta":10030}` |
| GET | `/api/demo` | deterministic demo assessment |
| POST | `/api/assess` | assess `{"reaches":[...]}` (scores 0–10) |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local de prevenção a partir de notas que você fornece. **Não** substitui órgãos oficiais de monitoramento nem a defesa civil, e não é previsão de enchente. Em emergência, siga as orientações oficiais.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
