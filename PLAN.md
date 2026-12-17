# barbershop-rust — plan

Reescritura de `eldmark/db_barbershop` (Bun + Elysia + React + PostgreSQL; clon en `../upstream-barbershop`) en **Laravel for Rust + Vue**, usando los paquetes de Softlogic. Repo: `eldmark/barbershop-rust`. Diseño: `DESIGN.md`.

## Decisiones (2026-12-17)

| # | Decisión |
|---|---|
| B1 | **MySQL 8.4.** Los triggers y procedimientos de `db/init.sql` (stock tras venta, completar/cancelar reserva, reabastecer, crear venta, generar factura) pasan a **servicios Rust con transacciones**, probados con TDD. Las vistas `active_*` pasan a scopes de consulta (`deleted_at IS NULL`). |
| B2 | **Cancerbero + csgt-auth** reemplazan JWT y las tablas `role`/`permission`/`user_role`/`role_permission`/`app_session`. Roles: admin, manager, employee, cashier, client → roles de cancerbero con permisos por módulo. `user_account` → `users` (con `active`). El registro público está **activado** y asigna el rol client. |
| B3 | **Frontend híbrido.** Panel de empleado y administración: páginas del servidor + Vue con `@csgt/sidebar` (tematizado según DESIGN.md). Portal del cliente: páginas Vue propias, sin sidebar, con el diseño de DESIGN.md. |
| B4 | Paquetes por git (`softlogic-gt/*-rust`, rama `main`), con `Cargo.lock` commiteado. Base: copia de `csgt-utils/app-template`. |
| B5 | Flujo git: trabajo en `develop`, PR a `main`. |

## Dominio (de `db/init.sql` y `backend/src/modules`)

category, supplier, service, product (stock, precio, categoría, proveedor), reservation (cliente, empleado, servicio, fecha/hora, estado), sale, sale_detail_product, sale_detail_service. Borrado lógico con `deleted_at`.

## Fases

| # | Fase | Entregable |
|---|---|---|
| B0 | Andamiaje | App desde la plantilla, tema (tokens de DESIGN.md en CSS, Bootstrap tematizado), secciones/módulos/roles de cancerbero, README/AGENTS.md |
| B1 | Esquema y datos | Migraciones MySQL del dominio, modelos, seeders con los datos demo de `init.sql` |
| B2 | Reglas de negocio | Servicios: crear venta (descuenta stock, falla sin stock), completar/cancelar reserva, reabastecer, facturar desde reserva; validación de choques de horario. Una prueba por regla del SQL/TS original |
| B3 | Panel | CRUDs (categorías, proveedores, servicios, productos), agenda de reservas, ventas, dashboard con KPIs; usuarios y roles con la administración de csgt-utils |
| B4 | Portal del cliente | Inicio, pizarra de servicios, reservar en 3 pasos, mis reservas, registro/login |
| B5 | Entrega | Docker + compose, CI, pruebas de punta a punta, README |
