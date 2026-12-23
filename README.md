# Finanzas

Aplicación web para llevar los gastos personales. Hecha con Laravel para Rust, Inertia, React, Base UI y Tailwind.

- **Importar** movimientos desde un CSV del banco, con vista previa y sin duplicar lo ya importado.
- **Categorizar** a mano, de varios en varios o con reglas automáticas.
- **Resumen** de ingresos, gastos y ahorro por periodo, con el gasto por categoría y su límite mensual.

Cada usuario ve solo sus datos. No hay registro público: los usuarios se crean por consola.

## Instalación

Hace falta [Rust](https://rustup.rs) 1.99 o posterior, Node.js, PostgreSQL y la [CLI de Laravel para Rust](https://laravel.com/rust/docs/installation).

1. Crea en PostgreSQL un usuario y una base de datos. El usuario necesita `CREATEDB` para los tests:

    ```sql
    create role finance login createdb password 'password';
    create database finance owner finance;
    ```

2. Instala las dependencias y crea `.env` con su clave:

    ```bash
    npm install
    laravel key:generate
    ```

3. Pon en `DATABASE_URL`, dentro de `.env`, los datos de tu base. Después crea las tablas y tu usuario:

    ```bash
    laravel migrate
    laravel user:create
    ```

4. Arranca la aplicación y ábrela en la dirección de `APP_URL`:

    ```bash
    laravel dev
    ```

`laravel user:create` también sirve para cambiar la contraseña: escribe el correo de un usuario que ya existe.

## Datos de prueba

`laravel db:seed` crea el usuario `admin@example.com`, con contraseña `password`, y un año de movimientos con categorías, reglas y límites. Úsalo en una base aparte y nunca en una instalación accesible desde fuera, porque la contraseña es pública. Si el usuario ya existe, no hace nada.

## Primeros pasos

1. Crea una cuenta en «Cuentas».
2. Sube el CSV del banco en «Importar» y comprueba la vista previa antes de confirmar.
3. En «Movimientos», ponles categoría, corrige o borra lo que haga falta y añade alguno a mano. El botón «Regla» hace que los parecidos se categoricen solos.
4. Pon límites mensuales en «Categorías» y míralos en «Resumen».

Una importación se puede deshacer entera desde «Importar».

## Duplicados al importar

- De cada movimiento importado se guarda la línea original del banco. Puedes cambiar el concepto que se muestra y se seguirá reconociendo.
- Lo que ya está importado no se repite.
- La revisión avisa si un movimiento tiene la misma fecha e importe que otro ya guardado en la cuenta, o el mismo concepto e importe con 3 días de diferencia como mucho. Solo se importa si lo marcas.
- Los documentos importados se guardan en la base de datos. Si vuelves a subir uno, la revisión avisa.

## Cómo se calculan los totales

- Los traspasos entre cuentas propias no cuentan como gasto ni como ingreso.
- Una devolución resta del gasto de su categoría.
- Sin categoría, un importe negativo es gasto y uno positivo, ingreso.
- Las reglas nunca cambian una categoría puesta a mano. Si coinciden varias, gana la que está más arriba.

## Desarrollo

```bash
cargo test
cargo clippy --all-targets
cargo fmt
npm run check
npm run types:check
```

Los tests usan copias propias de la base de datos (`finance_1`, `finance_2`…) y no escriben en la tuya.

## Despliegue

La aplicación se compila en GitHub Actions con cada push a `main`, si pasan los tests, y se despliega a través de Tailscale.
