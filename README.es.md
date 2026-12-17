<p align="center"><img src="assets/demo.gif" alt="ARA 1003 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1003 logo" width="120"></p>

# ARA 1003 — Guardián de Ríos

**Riesgo de inundación, erosión, contaminación y sequía por tramo — con plan de prevención, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1003/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1003 protege los ríos previniendo riesgos: a partir de notas 0–10 por tramo, calcula el riesgo general ponderado, clasifica bajo / moderado / alto / crítico, encuentra el riesgo dominante, arma el plan de prevención y ordena los tramos por prioridad.

- Matriz de riesgos con semáforos (inundación, erosión, contaminación, sequía)
- Plan de prevención por tramo guiado por el riesgo dominante
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1003](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1003 demo
./bin/ara1003 assess exemplo/trechos.json
./bin/ara1003 grafico assets/grafico.svg
./bin/ara1003 serve   # http://127.0.0.1:10030
make check
```

## Demo determinista

```text
ARA 1003 — River Guardian (demo, 2026-12-17)
- Foz Serena       overall  6.57 high     flood 8.4 erosion 6.1 pollution 7.2 drought 2.0
- Bridge km 42     overall  5.47 moderate flood 7.1 erosion 5.4 pollution 4.8 drought 2.9
5 reaches · worst Foz Serena
```

## Entrada de ejemplo

See [`exemplo/`](exemplo/) — fictional, fixed data (reference date 2026-12-17), fully offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1003","porta":10030}` |
| GET | `/api/demo` | deterministic demo assessment |
| POST | `/api/assess` | assess `{"reaches":[...]}` (scores 0–10) |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de prevención a partir de notas que aportas. **No** sustituye a los organismos oficiales de monitoreo ni a defensa civil, y no es un pronóstico de inundaciones. En una emergencia, sigue las indicaciones oficiales.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
