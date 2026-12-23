# Módulo de inversión: plan

Estado: pendiente de aprobar. Escrito el 23-12-2026. No hay código hecho.

## Objetivo

Apuntar compras y ventas y ver qué se tiene, cuánto ha costado, cuánto vale y cuánto se ha ganado o perdido, en euros.

**Decidido el 23-12-2026:**

- Productos: acciones, ETF, fondos de inversión, criptomonedas y planes de pensiones.
- Cada operación va ligada a una cuenta, las mismas que ya existen.
- Operaciones y precios, a mano al principio.
- Inversiones en euros y en otras monedas. Los totales, siempre en euros.

**No entra:** precios automáticos, importar el CSV del bróker, cálculo de impuestos, rentabilidad anualizada, gráfico de evolución y desdoblamientos de acciones (*splits*). Ver «Después».

## Qué podrá hacer el usuario

1. Dar de alta un valor, por ejemplo «Vanguard Global Stock», de tipo fondo y en euros.
2. Apuntar una compra o una venta: cuenta, valor, fecha, cantidad, precio y comisión. Si no es en euros, también el tipo de cambio.
3. Apuntar un traspaso entre fondos, entre planes de pensiones, o del mismo valor de una cuenta a otra.
4. Apuntar un dividendo, con su retención.
5. Actualizar el precio de un valor.
6. Ver la cartera: qué tiene, coste, valor actual y ganancia. Se puede filtrar por cuenta.
7. Entrar en un valor y ver sus operaciones, precios y dividendos.

## Relación con las cuentas

- **Se reutiliza `accounts`.** No hay cuentas «de inversión» aparte: Openbank puede tener movimientos y operaciones; un bróker, solo operaciones.
- **Una operación no crea un movimiento.** El cargo de la compra ya llega en el extracto del banco; crearlo también aquí lo duplicaría. Ese cargo se categoriza como «Traspasos» y así no cuenta como gasto. Con una regla se hace solo.
- **Un dividendo tampoco.** El abono del banco es el que cuenta como ingreso en el Resumen. En Inversión se ve como parte del rendimiento.
- **No se puede borrar una cuenta con operaciones.** Hoy, borrar una cuenta borra sus movimientos. Con operaciones descuadraría las ventas y traspasos de otras cuentas, así que se avisa y no se deja.

## Datos

| Tabla | Columnas principales | Notas |
| --- | --- | --- |
| `securities` | `user_id`, `name`, `kind`, `symbol`, `currency` | `kind`: acción, ETF, fondo, cripto o plan de pensiones. `symbol` es opcional: ISIN o ticker. La moneda no se cambia si ya hay operaciones |
| `trades` | `account_id`, `security_id`, `kind`, `traded_on`, `quantity`, `price`, `fee`, `exchange_rate`, `to_account_id`, `to_security_id`, `to_quantity`, `notes` | `kind`: compra, venta o traspaso. Las columnas `to_*` son solo para traspasos |
| `dividends` | `account_id`, `security_id`, `paid_on`, `gross`, `withholding`, `exchange_rate` | Importes en la moneda del valor |
| `quotes` | `security_id`, `quoted_on`, `price`, `exchange_rate` | Un precio por valor y día. Repetir el día lo sustituye |

- Cantidades y precios con 8 decimales, por las criptomonedas y las participaciones de fondos. Los importes en euros se redondean a céntimos.
- `exchange_rate` son las unidades de esa moneda por 1 euro, como lo publica el Banco Central Europeo. En euros es 1 y no se pregunta.
- Posiciones y ganancias no se guardan: se calculan a partir de las operaciones. Así, corregir una operación antigua lo corrige todo.

## Reglas de cálculo

- **FIFO.** Al vender, salen primero las unidades más antiguas. Es el criterio general en España para valores iguales.
- **FIFO por valor, no por cuenta.** Si se tiene el mismo valor en dos brókers, se mezclan las compras de los dos. Al filtrar por cuenta se ven unidades y valor actual; coste y ganancia se dan por valor.
- **Las comisiones cuentan.** Suman al coste al comprar y restan al vender.
- **Cambio de cada día.** El coste se pasa a euros con el cambio del día de la compra y la venta con el suyo. La ganancia incluye lo ganado o perdido por la divisa.
- **Un traspaso no es una venta.** Las unidades nuevas conservan la fecha y el coste de las antiguas, y no hay ganancia hasta reembolsar. Solo entre fondos o entre planes. Los ETF no lo permiten: es venta y compra. Mover el mismo valor de una cuenta a otra vale para cualquier tipo.
- **Cambiar una cripto por otra** son dos operaciones: venta de una y compra de la otra.
- **No se vende lo que no se tiene.** Se comprueba por cuenta y fecha, al crear, editar y borrar. Borrar una compra ya vendida se rechaza explicando el motivo. En un mismo día, las compras van antes que las ventas.
- **Planes de pensiones, aparte.** Se ve lo aportado y lo que valen, pero no suman en las ganancias del resto, porque tributan de otra forma.
- **Sin precio no se inventa.** Un valor sin precio sale como «Sin precio», no suma en el valor actual y se avisa. Junto a cada precio aparece su fecha.

### Ejemplo, que será un test

| Operación | Cálculo | Resultado |
| --- | --- | --- |
| Compra de 10 a 100 €, comisión 5 € | 10 × 100 + 5 | Coste 1.005 € |
| Compra de 10 a 120 €, comisión 5 € | 10 × 120 + 5 | Coste 1.205 € |
| Venta de 15 a 130 €, comisión 5 € | 15 × 130 − 5 | Cobrado 1.945 € |
| Coste de lo vendido | 1.005 + la mitad de 1.205 | 1.607,50 € |
| **Ganancia realizada** | 1.945 − 1.607,50 | **337,50 €** |
| Queda | 5 unidades | Coste 602,50 € |

### Esto no es la declaración de la renta

Las cifras sirven para seguir la cartera, no para copiarlas en la renta. No se aplican, entre otras cosas:

- La regla de los dos meses, que impide restar pérdidas si se recompra el mismo valor.
- El cambio de divisa fiscal: las consultas de Hacienda que he encontrado no coinciden en cómo aplicarlo.
- El FIFO en criptomonedas está discutido en el País Vasco, donde un tribunal lo ha rechazado.

## Pantallas

Una sola entrada nueva en el menú, «Inversión», con:

- **Cartera:** valor actual, coste, ganancia pendiente, ganancia realizada y dividendos. Debajo, una fila por valor con su peso en la cartera. Los planes de pensiones van en su propio apartado.
- **Operaciones:** lista con filtros por cuenta y valor, y botones para añadir compra, venta o traspaso.
- **Ficha de un valor:** sus datos, precio, operaciones y dividendos.

El Resumen no cambia: sigue siendo de ingresos y gastos.

## Qué se reutiliza

- `Account` y `AccountPolicy`, y el patrón de permisos: lo de otro usuario devuelve 404.
- `FormDialog`, `DeleteDialog`, `SelectField`, `TextField` y `format.ts`.
- La forma de los handlers y formularios de `transactions.rs`, y los filtros en la URL.
- El cálculo va en `src/actions/`, junto a `summary.rs`, separado de las pantallas para poder probarlo solo.

Sin dependencias nuevas.

## Bloques de trabajo

Cada bloque termina con la aplicación funcionando, los tests en verde y un commit local.

| # | Bloque | Hecho cuando |
| --- | --- | --- |
| 1 | Valores y operaciones de compra y venta, con divisa | Se crean, editan y borran; no se puede vender de más; un usuario no ve lo de otro |
| 2 | Cartera y precios a mano | El ejemplo de arriba cuadra al céntimo, y otro igual en dólares |
| 3 | Traspasos | Un traspaso parcial conserva fecha y coste; un ETF a otro se rechaza |
| 4 | Dividendos | Se ven por valor y en el total, en neto y bruto, sin tocar el Resumen |
| 5 | Repaso: móvil, textos, README y datos de prueba | El recorrido completo funciona en el navegador, en móvil y escritorio |

### Tests

- **FIFO:** ventas parciales, varias compras, comisiones, operaciones metidas en desorden y dos cuentas con el mismo valor.
- **Divisa:** compra y venta con cambios distintos.
- **Traspasos:** totales, parciales, encadenados y entre cuentas.
- **Bloqueos:** vender de más, borrar o editar una compra ya vendida, borrar una cuenta con operaciones.
- **Aislamiento:** cada ruta con la cuenta y el valor de otro usuario.

Las migraciones solo añaden tablas. En `finance` las ejecuta el usuario.

## Después

1. **Precios automáticos.** Una tarea diaria que rellene `quotes`, sin cambiar lo demás. Los planes gratuitos encontrados son limitados: EODHD, 20 consultas al día; Alpha Vantage, 25; Twelve Data, 800. **No está confirmado que cubran gratis la bolsa española ni los fondos europeos;** hay que probarlo con los valores reales. El cambio de divisa sí tiene fuente oficial y gratuita: el Banco Central Europeo, cada día laborable.
2. **Importar el CSV del bróker,** con la misma revisión y aviso de duplicados que los movimientos. Hace falta un fichero de ejemplo.
3. **Desdoblamientos de acciones.** Mientras tanto, se corrigen a mano la cantidad y el precio de las compras anteriores.

## Fuentes

- [Agencia Tributaria: transmisión de valores cotizados](https://sede.agenciatributaria.gob.es/Sede/ayuda/manuales-videos-folletos/manuales-practicos/irpf-2024/c11-ganancias-perdidas-patrimoniales/determinacion-importe-ganancias-perdidas-patrimon-especificas/transmisiones-onerosas-valores-admitidos-negociacion/general-transmisiones-onerosas-valores-cotizados.html) (FIFO y comisiones)
- [CNMV: guía de fiscalidad de acciones 2026](https://internet.cnmv.es/DocPortal/Publicaciones/Guias/GuiaFiscalidadAcciones2026.pdf)
- [Agencia Tributaria: diferimiento en fondos](https://sede.agenciatributaria.gob.es/Sede/ayuda/manuales-videos-folletos/manuales-practicos/irpf-2023/c11-ganancias-perdidas-patrimoniales/determinacion-importe-ganancias-perdidas-patrimon-especificas/transmisiones-reembolsos-acciones-iic/regimen-especial-diferimiento-tributacion.html) (traspasos, y por qué los ETF no)
- [CNMV: traspasos entre fondos](https://www.cnmv.es/DocPortal/Publicaciones/Fichas/TraspasosEntreFondosDeInversion.pdf)
- [Cuatrecasas: FIFO y criptomonedas en el País Vasco](https://www.cuatrecasas.com/es/spain/fiscalidad/art/criptomonedas-metodo-fifo-hacienda-foral)
- [Banco Central Europeo: tipos de cambio](https://www.ecb.europa.eu/stats/policy_and_exchange_rates/euro_reference_exchange_rates/html/index.en.html)
- [Comparativa de servicios de cotizaciones](https://dev.to/kevin_menesesgonzlez/free-stock-market-api-7-real-options-in-2026-tested-48b7)

Consultadas a través del buscador, no leídas enteras. Que el FIFO sume todas las cuentas se apoya en la consulta V1550-25 de Tributos, sobre criptomonedas en varias plataformas; para acciones no he encontrado el texto que lo diga expresamente.
