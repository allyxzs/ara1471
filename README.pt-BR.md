<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1471" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1471" width="120"></p>

# ARA 1471 — Céu da Ciência Cidadã

**Quadro de medalhas de voluntários da astronomia cidadã: progresso até cada meta, dias restantes no ritmo atual e medalhas conquistadas — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1471/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1471 acompanha projetos de astronomia de ciência cidadã (galáxias, exoplanetas, asteroides, estrelas, cometas, nebulosas) a partir dos números que você fornece: contribuições, meta, voluntários, horas e contribuições por dia. Para cada projeto calcula progresso %, contribuições restantes, dias estimados até a meta no ritmo atual, nível (semeado / começando / ativo / avançado / concluído), medalhas de voluntário por limiares de contribuições (Observador do céu 100, Observador 500, Classificador 1.000, Caçador 5.000, Veterano 10.000, Lenda 50.000), a próxima medalha e quanto falta, além de totais da comunidade e ranking por progresso.

- Quadro de medalhas: medalhões circulares com anéis de progresso e medalhas conquistadas/bloqueadas por projeto
- Totais da comunidade: contribuições, voluntários, horas, progresso geral, medalhas conquistadas
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1471](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1471 demo
./bin/ara1471 track exemplo/projects.json
./bin/ara1471 grafico assets/grafico.svg
./bin/ara1471 serve   # http://127.0.0.1:14710
make check
```

## Demo determinística

```text
ARA 1471 — Citizen Science Sky (demo, 2026-12-18)
- Nebula Sketch Archive       101.6% completed 25400/25000 contributions · 0 left · goal reached · 1150 volunteers · 6350h
- Asteroid Watch Patrol        96.5% advanced  9650/10000 contributions · 350 left · 4 days to goal · 640 volunteers · 2895h
- Galaxy Morphology Quest      80.4% advanced  48250/60000 contributions · 11750 left · 28 days to goal · 1840 volunteers · 9650h
6 projects · 99840 contributions of 128000 (78.0% overall) · 5140 volunteers · 25511 hours · 1 completed · 24 badges earned
```

## Exemplo de entrada

Veja [`exemplo/projects.json`](exemplo/projects.json) — dados fictícios fixos (data de referência 2026-12-18), totalmente offline. Cada projeto: `name`, `category`, `contributions`, `goal`, `volunteers`, `hours`, `per_day`.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1471","porta":14710}` |
| GET | `/api/demo` | acompanhamento da demo determinística |
| POST | `/api/track` | acompanha `{"projects":[...]}` |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:14710`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um acompanhador local dos números que você fornece. **Não** se conecta a nenhuma plataforma de ciência cidadã, não verifica classificações nem substitui os registros oficiais dos projetos; limiares de medalhas e níveis são a escala motivacional desta ferramenta.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
