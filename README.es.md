<p align="center"><img src="assets/demo.gif" alt="ARA 1095 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1095 logo" width="120"></p>

# ARA 1095 — Monitor de Agricultura Urbana

**Indicadores y alertas de canteros urbanos — humedad, cosecha y plagas, solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1095/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1095 sigue canteros de agricultura urbana: a partir de humedad del suelo, temperatura, cosecha esperada (kg), días para cosechar y presión de plagas (0–10), calcula salud 0–100 por cantero, clasifica floreciendo / estable / atención / crítico, levanta alertas (suelo seco, encharcado, estrés de calor/frío, plagas altas, cosecha próxima/atrasada) y resume salud media, cosecha total y el cantero más necesitado.

- Cuadrícula protagonista de canteros con relleno de humedad, salud, cosecha y píldoras de alerta
- Alertas de riego, drenaje, calor/frío, plagas y época de cosecha
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG del propio código

## Interfaz

![ARA 1095](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust, sin crates externas)

```bash
./bin/ara1095 demo
./bin/ara1095 monitor exemplo/canteiros.json
./bin/ara1095 grafico assets/grafico.svg
./bin/ara1095 serve   # http://127.0.0.1:10950
make check
```

## Demo determinista

```text
ARA 1095 — Urban Agriculture Monitor (demo, 2026-12-17)
- Lettuce Rows     Lettuce        health  54.60 attention  moisture 28% temp 34C harvest 8.0kg in 2d pests 5/10 alerts [dry_soil, heat_stress, harvest_soon]
- Pepper Terrace   Peppers        health  58.20 attention  moisture 88% temp 29C harvest 6.4kg in 14d pests 7/10 alerts [waterlogged, pests_high]
- Bean Trellis     Beans          health  79.50 stable     moisture 40% temp 31C harvest 5.1kg in 21d pests 4/10 alerts []
6 beds · mean health 79.05 · harvest 45.0 kg · 7 alerts · 2 harvest <=7d · neediest Lettuce Rows
```

## Ejemplo de entrada

Ver [`exemplo/`](exemplo/) — datos ficticios fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1095","porta":10950}` |
| GET | `/api/demo` | canteros de la demo determinista |
| POST | `/api/monitor` | monitorear `{"beds":[...]}` |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Se ejecuta solo en `127.0.0.1:10950`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local de indicadores a partir de lecturas que aportas, con datos demo ficticios en fecha fija. **No** sustituye a un agrónomo ni la orientación oficial sobre suelo, agua, plagas o seguridad alimentaria.

## Licencia

MIT © 2026 allyxzs. See [LICENSE](LICENSE).
