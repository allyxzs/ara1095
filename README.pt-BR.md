<p align="center"><img src="assets/demo.gif" alt="ARA 1095 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1095 logo" width="120"></p>

# ARA 1095 — Monitor de Agricultura Urbana

**Indicadores e alertas de canteiros urbanos — umidade, colheita e pragas, só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1095/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1095 acompanha canteiros de agricultura urbana: a partir de umidade do solo, temperatura, colheita esperada (kg), dias para colher e pressão de pragas (0–10), calcula saúde 0–100 por canteiro, classifica florescendo / estável / atenção / crítico, levanta alertas (solo seco, encharcado, estresse de calor/frio, pragas altas, colheita próxima/atrasada) e resume saúde média, colheita total e o canteiro mais necessitado.

- Grade-herói de canteiros com preenchimento de umidade, saúde, colheita e pílulas de alerta
- Alertas de rega, drenagem, calor/frio, pragas e época de colheita
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline, gráfico SVG do próprio código

## Interface

![ARA 1095](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust, sem crates externas)

```bash
./bin/ara1095 demo
./bin/ara1095 monitor exemplo/canteiros.json
./bin/ara1095 grafico assets/grafico.svg
./bin/ara1095 serve   # http://127.0.0.1:10950
make check
```

## Demo determinística

```text
ARA 1095 — Urban Agriculture Monitor (demo, 2026-12-17)
- Lettuce Rows     Lettuce        health  54.60 attention  moisture 28% temp 34C harvest 8.0kg in 2d pests 5/10 alerts [dry_soil, heat_stress, harvest_soon]
- Pepper Terrace   Peppers        health  58.20 attention  moisture 88% temp 29C harvest 6.4kg in 14d pests 7/10 alerts [waterlogged, pests_high]
- Bean Trellis     Beans          health  79.50 stable     moisture 40% temp 31C harvest 5.1kg in 21d pests 4/10 alerts []
6 beds · mean health 79.05 · harvest 45.0 kg · 7 alerts · 2 harvest <=7d · neediest Lettuce Rows
```

## Exemplo de entrada

Veja [`exemplo/`](exemplo/) — dados fictícios fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1095","porta":10950}` |
| GET | `/api/demo` | canteiros da demo determinística |
| POST | `/api/monitor` | monitorar `{"beds":[...]}` |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1:10950`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com preferência salva em `localStorage`.

## Limites honestos

É um organizador local de indicadores a partir de leituras que você fornece, com dados demo fictícios em data fixa. **Não** substitui agrônomo nem orientação oficial sobre solo, água, pragas ou segurança alimentar.

## Licença

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
