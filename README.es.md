<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1471" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1471" width="120"></p>

# ARA 1471 — Cielo de Ciencia Ciudadana

**Tablero de medallas de voluntarios de la astronomía ciudadana: progreso hasta cada meta, días restantes al ritmo actual y medallas ganadas — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1471/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1471 sigue proyectos de astronomía de ciencia ciudadana (galaxias, exoplanetas, asteroides, estrellas, cometas, nebulosas) a partir de los números que aportas: contribuciones, meta, voluntarios, horas y contribuciones por día. Para cada proyecto calcula progreso %, contribuciones restantes, días estimados hasta la meta al ritmo actual, nivel (sembrado / empezando / activo / avanzado / completado), medallas de voluntario por umbrales de contribuciones (Mirador del cielo 100, Observador 500, Clasificador 1.000, Cazador 5.000, Veterano 10.000, Leyenda 50.000), la próxima medalla y cuánto falta, además de totales de la comunidad y ranking por progreso.

- Tablero de medallas: medallones circulares con anillos de progreso y medallas ganadas/bloqueadas por proyecto
- Totales de la comunidad: contribuciones, voluntarios, horas, progreso general, medallas ganadas
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1471](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1471 demo
./bin/ara1471 track exemplo/projects.json
./bin/ara1471 grafico assets/grafico.svg
./bin/ara1471 serve   # http://127.0.0.1:14710
make check
```

## Demo determinista

```text
ARA 1471 — Citizen Science Sky (demo, 2026-12-18)
- Nebula Sketch Archive       101.6% completed 25400/25000 contributions · 0 left · goal reached · 1150 volunteers · 6350h
- Asteroid Watch Patrol        96.5% advanced  9650/10000 contributions · 350 left · 4 days to goal · 640 volunteers · 2895h
- Galaxy Morphology Quest      80.4% advanced  48250/60000 contributions · 11750 left · 28 days to goal · 1840 volunteers · 9650h
6 projects · 99840 contributions of 128000 (78.0% overall) · 5140 volunteers · 25511 hours · 1 completed · 24 badges earned
```

## Ejemplo de entrada

Mira [`exemplo/projects.json`](exemplo/projects.json) — datos ficticios fijos (fecha de referencia 2026-12-18), totalmente sin conexión. Cada proyecto: `name`, `category`, `contributions`, `goal`, `volunteers`, `hours`, `per_day`.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1471","porta":14710}` |
| GET | `/api/demo` | seguimiento de la demo determinista |
| POST | `/api/track` | sigue `{"projects":[...]}` |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Funciona solo en `127.0.0.1:14710`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un seguidor local de los números que aportas. **No** se conecta a ninguna plataforma de ciencia ciudadana, no verifica clasificaciones ni sustituye los registros oficiales de los proyectos; los umbrales de medallas y niveles son la escala motivacional de esta herramienta.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
