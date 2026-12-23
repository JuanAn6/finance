# Plataforma de finanzas personales: plan del MVP

Estado: aprobado el 23-12-2026, bloques 0 a 7 terminados (el 3, a falta de probarlo con un fichero real de Openbank). Documentación y versiones comprobadas el 23-12-2026.

## Objetivo

Importar los movimientos del banco desde un CSV, categorizarlos y ver en un dashboard en qué se ha ido el dinero y qué ha entrado, en el periodo que se elija.

**Entra en el MVP:** login, comando para crear usuarios, cuentas, importación de CSV, movimientos, categorías, reglas de categorización y dashboard.

**No entra:** registro público, recuperar contraseña por correo, varias divisas, presupuestos, inversión, cuentas compartidas y conexión con el banco. Los tres últimos tienen su apartado al final.

## Stack

| Pieza | Elección | Motivo |
| --- | --- | --- |
| Backend | Laravel Rust 0.5 (beta) | Lo pedido. Trae sesiones, validación, ORM, comandos y tests |
| Frontend | Inertia 3, React 19, TypeScript, Tailwind 4 | Es lo que instala `laravel new --rust`, y lo mismo que usa `cve-viewer` |
| Componentes | Base UI (`@base-ui/react`) con Tailwind | Decisión del 23-12-2026. Componentes accesibles sin estilos propios |
| Base de datos | PostgreSQL 17 | Opción por defecto del framework. Ya tienes el contenedor `postgres` en marcha |
| Leer CSV | Crates `csv` y `encoding_rs` | El framework no lee CSV. El segundo hace falta para ficheros que no están en UTF-8 |
| Gráficos | Barras propias con Tailwind | El dashboard solo necesita barras; evita una dependencia |

**Riesgo principal:** el framework está en beta. Ha publicado 11 versiones desde el 29 de noviembre y avisa de cambios incompatibles hasta la 1.0. Se fija la versión en `Cargo.lock` y se actualiza a propósito, no de paso.

El starter kit oficial con login (`laravel-rust-flux-react`) no se usa: sigue en la versión 0.1 del framework, trae registro público y depende de una librería de componentes en `0.0.1-beta`. Se parte del esqueleto normal y se sigue su patrón de login.

## Qué podrá hacer el usuario

1. Entrar con el usuario que se le ha creado por consola.
2. Crear una cuenta, por ejemplo «Openbank nómina».
3. Subir un CSV, indicar qué columna es cada cosa y ver una vista previa antes de guardar nada.
4. Ver los movimientos, filtrarlos y ponerles categoría, uno a uno o varios a la vez.
5. Crear una regla, como «si contiene MERCADONA → Supermercado», para no repetir el trabajo cada mes.
6. Consultar el dashboard por periodo y cuenta, y pulsar en una categoría para ver sus movimientos.

## Datos

| Tabla | Columnas principales | Notas |
| --- | --- | --- |
| `users` | Las del esqueleto | |
| `accounts` | `user_id`, `name`, `bank`, `csv_format` | `csv_format` recuerda el formato del CSV para el mes siguiente |
| `categories` | `user_id`, `name`, `kind`, `color`, `monthly_limit` | `kind`: gasto, ingreso o traspaso. Límite opcional, solo en gastos. Un solo nivel, sin subcategorías |
| `category_rules` | `user_id`, `category_id`, `pattern`, `position` | Se aplica la primera que coincide; una regla nueva entra arriba del todo |
| `imports` | `account_id`, `filename`, `contents`, `format`, `transactions_count`, `completed_at` | Permite deshacer una importación entera |
| `transactions` | `account_id`, `import_id`, `category_id`, `category_source`, `booked_on`, `description`, `amount`, `balance`, `notes`, `occurrence`, `imported_as` | `amount` con signo, `decimal(14,2)`. Única por cuenta, fecha, importe, concepto y `occurrence`. |

### Reglas que condicionan los números

- **Importes exactos.** Siempre `Decimal`, nunca coma flotante.
- **Los traspasos no cuentan.** Mover dinero entre cuentas propias, o hacia el bróker, no es gasto ni ingreso. Sin esto los totales salen inflados.
- **Las devoluciones restan.** Un abono de Amazon con categoría «Compras» reduce ese gasto; no aparece como ingreso. Manda el tipo de la categoría, no el signo. Sin categoría, manda el signo.
- **Lo manual manda.** Una regla nunca cambia una categoría puesta a mano (`category_source`). Al crear, editar, ordenar o borrar reglas se recalcula todo lo demás. Quitar la categoría a mano devuelve el movimiento a las reglas.
- **Importar dos veces no duplica.** Un movimiento se reconoce por fecha, concepto, importe y el número de orden entre movimientos idénticos del mismo día. Así, dos cafés iguales son dos movimientos, y subir ficheros con fechas solapadas solo añade lo nuevo.
- **El original no se pierde.** `imported_as` guarda la línea tal como venía del banco. Los duplicados y las reglas la miran aunque se edite el concepto, la fecha o el importe que se muestran.
- **Posibles duplicados.** Misma fecha e importe que uno guardado en la cuenta, o mismo concepto original e importe con 3 días de diferencia como mucho. No cuenta si el guardado también está en el fichero. No se importan salvo que el usuario los marque.
- **Movimientos a mano.** Se añaden, editan y borran desde Movimientos. Sin categoría elegida, se aplican las reglas.

## Importación de CSV

1. **Subir.** Se elige cuenta y fichero. Se detectan separador (`;`, `,` o tabulador), codificación (UTF-8 o Windows-1252) y fila de cabecera, porque algunos bancos ponen líneas de texto antes.
2. **Asignar columnas.** Fecha, concepto e importe son obligatorios; saldo, opcional. Admite una columna de importe con signo o dos, cargo y abono. Se elige el formato de fecha y el de los decimales (`1.234,56` o `1,234.56`).
3. **Vista previa.** Cuántos son nuevos, cuántos ya existen y qué filas tienen errores, con el motivo de cada una.
4. **Confirmar.** Se guarda todo en una transacción de base de datos y se aplican las reglas. El documento se conserva para reconocerlo: si se sube otra vez, aunque cambie de nombre, la revisión avisa.

Límites: 5 MB por fichero. Se procesa en la propia petición, sin colas: un extracto personal son unos miles de filas.

**Pendiente:** no he podido confirmar en qué formato descarga Openbank los movimientos. Si es Excel, hay dos salidas: guardarlo como CSV antes de subirlo, o añadir lectura de Excel al bloque 3. Se decide con un fichero real.

## Dashboard

- **Periodo:** este mes, mes anterior, últimos 3 meses, este año y rango a medida. También filtro por cuenta.
- **Cifras:** ingresos, gastos y ahorro, con la diferencia respecto al periodo anterior de la misma duración.
- **En qué se ha ido:** gasto por categoría, de mayor a menor, con importe y porcentaje. Cada barra lleva a sus movimientos.
- **Evolución:** ingresos y gastos mes a mes.
- **Mayores gastos** del periodo.
- **Límites mensuales:** cada categoría de gasto puede tener un límite opcional, que se pone en Categorías. El resumen muestra lo gastado y lo que queda en el mes en que acaba el periodo, siempre con el mes entero y todas las cuentas.
- **Aviso de movimientos sin categoría,** con enlace para resolverlos.

El periodo va en la URL, así que se puede guardar en favoritos y funciona el botón de atrás.

## Usuarios y seguridad

- `laravel user:create` pide nombre, correo y contraseña, y crea las categorías iniciales. Con un correo que ya existe cambia la contraseña, igual que `admin:create` en `cve-viewer`.
- Login con «recordarme» y un máximo de 5 intentos por minuto. No hay rutas de registro.
- Cada consulta se limita a los datos del usuario. Abrir algo de otro devuelve 404, para no revelar que existe.
- El contenido del CSV se guarda en la tabla `imports` solo hasta confirmar o descartar. Los conceptos bancarios no se escriben en los logs.

## Bloques de trabajo

Cada bloque termina con la aplicación funcionando y sus tests en verde.

| # | Bloque | Hecho cuando |
| --- | --- | --- |
| 0 | Instalar Rust, crear el proyecto y la base de datos `finance` | `laravel dev` arranca y los tests del esqueleto pasan |
| 1 | Login, `user:create` y estructura visual con menú | Un usuario creado por consola entra y sale; un invitado acaba en `/login` |
| 2 | Cuentas y categorías, con categorías iniciales | Se crean, editan y borran; un usuario no ve las de otro |
| 3 | Importación de CSV | Se importa un fichero real; al repetirlo no añade nada; se puede deshacer |
| 4 | Movimientos: lista, filtros, búsqueda y categorizar en bloque | Se encuentra y categoriza cualquier movimiento |
| 5 | Reglas de categorización | Se crean desde un movimiento y se aplican a lo importado y a lo nuevo |
| 6 | Dashboard | Los totales cuadran con la suma de los movimientos del periodo |
| 7 | Repaso: móvil, estados vacíos, textos en español y README | El recorrido completo funciona en el navegador, en móvil y escritorio |

**Datos de prueba:** `laravel db:seed` crea `admin@example.com` con un año de movimientos, reglas y límites. Se carga en una base aparte, `finance_demo`.

### Tests

- **Lectura de CSV:** separadores, codificaciones, formatos de fecha e importe, cabeceras desplazadas y filas rotas.
- **Duplicados:** mismo fichero dos veces, ficheros solapados y movimientos idénticos el mismo día.
- **Totales:** traspasos excluidos, devoluciones, sin categoría y límites del periodo.
- **Aislamiento:** cada ruta probada con los datos de otro usuario.
- **Comando y login:** alta, cambio de contraseña y límite de intentos.

Los tests usan copias propias, `finance_1`, `finance_2`…, que crea el framework; nunca escriben en `finance`. Se borran al terminar. No se toca ninguna otra base del contenedor.

## Después del MVP

### 1. Inversión

Tiene su propio plan: [inversion/pla.md](../inversion/pla.md).

### 2. Cuentas compartidas

- Área personal y área compartida, con varios usuarios.
- **Por decidir, porque cambia el modelo de datos:** si se comparte una cuenta bancaria entera, o se reparten gastos sueltos y se calcula quién debe a quién.
- El MVP no lo anticipa: los datos cuelgan de un usuario. Pasarlos a un área es una migración pequeña, y hacerla ahora sería adivinar.

### 3. Conexión con Openbank (lo último)

- No se puede conectar directamente como particular: las API bancarias europeas (PSD2) exigen ser proveedor autorizado. Hay que pasar por un agregador.
- Candidato: Enable Banking, que ofrece un modo gratuito restringido a cuentas propias. **Openbank no aparece en las páginas públicas que he revisado;** hay que comprobarlo en su panel antes de comprometer esta parte.
- No será en tiempo real: son unas pocas sincronizaciones al día, y el permiso del banco hay que renovarlo cada cierto tiempo.
- El banco puede describir un movimiento distinto por API que en el CSV. Para no duplicar, cada cuenta tendrá una fecha de corte entre CSV y sincronización.

## Qué necesito para empezar

1. Permiso para instalar Rust con `rustup`, el instalador oficial. No está en el equipo y el framework pide la 1.99 o posterior.
2. Un fichero de movimientos descargado de Openbank para el bloque 3. Bastan unas filas, con los datos personales cambiados.
