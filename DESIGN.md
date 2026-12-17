---
name: barbershop-rust
description: Barbería de oficio. Papel cálido, tinta casi negra y un rojo óxido de poste de barbero; frases grandes en grotesca semibold apretada; servicios y precios como una pizarra de barbería hecha con filetes finos. Sin sombras ni tarjetas elevadas.
references:
  - own/appart-agency: paleta (óxido + terracota + papel cálido), filetes de 1px como retícula, listas en filas separadas por líneas, entrada a pantalla completa en óxido
  - own/elva: tipografía (grotesca semibold con tracking negativo, cuerpo amplio), frases hero a la izquierda, subrayado que crece, entradas de texto escalonadas
colors:
  oxide: "#c63b1e"      # acento principal: CTA, estado activo, pantalla de bienvenida, poste
  terracotta: "#e2754d" # líneas finas y bordes decorativos (no para foco: 2.7:1 sobre papel)
  paper: "#f1efed"      # fondo del portal
  paper-2: "#f8f7f5"    # fondo del panel (más neutro para datos)
  ink: "#151515"        # texto
  graphite: "#2c2c2c"   # texto secundario fuerte
  mute: "#6b6560"       # texto terciario (contraste AA sobre paper)
  line: "#dcd6d1"       # filetes neutros en tablas
  pink: "#fadfe8"       # fondo de avisos suaves / seleccionado
  success: "#2f6b4f"
  warning: "#b7791f"
typography:
  display: "Inter Tight 600, tracking -0.03em, interlineado 0.95–1.05 (sustituto libre de Messina Sans / Neue Haas)"
  body: "Inter 400, 16–18px, interlineado 1.6"
  ui: "Inter 500 14px; números tabulares (font-variant-numeric: tabular-nums) en precios, horas y montos"
  scale: [64, 48, 36, 28, 20, 16, 14, 13]
radius: { portal: 0, panel: 6px, pill: 999px (solo chips de estado) }
motion:
  ease: "cubic-bezier(0.455, 0.03, 0.515, 0.955)"
  underline: "background-size 0 → 100% en 0.35s"
  text-enter: "líneas escalonadas 0.25–0.4s; respetar prefers-reduced-motion"
  panel: "top 0.925s cubic-bezier(0.86, 0, 0.07, 1) solo para la pantalla de bienvenida"
---

## Referencias

- `own/appart-agency` — paleta óxido/terracota/papel, retícula de líneas finas, filas con filetes.
- `own/elva` — tipografía semibold apretada, frases a la izquierda, subrayado que crece, texto que entra por líneas.

Un solo sistema de color manda: el de appart. De elva solo se toma tipo, layout y movimiento.

## Portal del cliente (público)

- **Inicio:** frase grande a la izquierda ("Corte, barba y tiempo para vos.") con un solo CTA "Reservar" en óxido; a la derecha, la pizarra de servicios.
- **Pizarra de servicios:** filas separadas por filetes de 1px terracota: nombre | duración | precio (tabular, alineado a la derecha). Hover: el fondo de la fila pasa a `pink`, el nombre se subraya.
- **Reservar:** flujo en 3 pasos en una sola página (servicio → barbero y hora → confirmar). Horas como una retícula de casillas con borde fino; la elegida se rellena en óxido. Resumen fijo a la derecha (abajo en móvil).
- **Mis reservas:** lista en filas con estado en chip (pill) y acción de cancelar como enlace, no botón relleno.
- Botones: primario relleno óxido con texto papel, sin sombra, radio 0; secundario solo texto con subrayado que crece.

## Panel (empleado y administración, @csgt/sidebar + Bootstrap 5.3)

- Bootstrap se tematiza con variables CSS (`--bs-primary: oxide`, `--bs-body-bg: paper-2`, `--bs-border-color: line`, `--bs-border-radius: 6px`, fuente Inter; anillo de foco óxido); no se reescribe el sidebar.
- Tablas del CRUD: filetes horizontales, sin rayado ni sombras; números tabulares a la derecha.
- Dashboard: KPIs como números grandes en Inter Tight 600 con etiqueta pequeña en `mute`; gráficas con la paleta pasada por el validador de la skill `dataviz` (óxido como serie principal).
- Agenda del día: columnas por barbero, bloques de reserva con borde izquierdo de 3px en óxido.

## Do

- Líneas de 1px como estructura; aire generoso; una sola acción principal por pantalla.
- Textos en español neutro y directo.
- Contraste AA mínimo; foco visible con anillo óxido de 2px (≈4.6:1 sobre papel; el terracota no llega a 3:1).

## Don't

- Sombras, tarjetas elevadas, degradados, emojis como iconos.
- Más de un acento: el óxido no se mezcla con otros colores fuertes.
- El look por defecto de Bootstrap sin tematizar.
