# TACTIL — Capa de salida táctil: formatos braille (BRF, Unicode), líneas braille, impresoras, vibración en pantalla táctil; usa louis-rs para traducir.

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [中文](README.zh.md)

Versión: 0.1.0-alpha.1 · Última actualización: 2026-11-22

🌐 https://tactil.chiuta.ro

## Estado

Esqueleto inicial (pre-alfa): el workspace compila y las pruebas pasan en CI. Cada función prevista es una tarea abierta en `docs/issues/`.

## Alcance previsto

- Celdas braille de seis y ocho puntos, con cada carácter BRF asociado a su conjunto de puntos y documentado en una tabla.
- Maquetación: celdas por línea, líneas por página y salto de línea que nunca parte un grupo de celdas.
- Escritor BRF con saltos de página (form feed) y finales de línea configurables, más un escritor PEF (Portable Embosser Format).
- Motores opcionales: texto a celdas mediante `louis-rs` y salida a línea braille mediante BRLTTY/BrlAPI.
- Modelo de temporización de vibraciones en pantalla táctil (el núcleo ATINGERE) y gráficos táctiles a partir de imágenes ráster.

Nada de esto está implementado todavía: cada punto es una tarea abierta en `docs/issues/`.

## Compilar y probar

```bash
cargo test --workspace
cargo run -p tactil-cli -- brf ABC
```

## Contribuir

Lee `CONTRIBUTING.md`, elige una tarea con la etiqueta `good first issue` en `docs/issues/` y abre un pull request. Ninguna contribución es demasiado pequeña: una fila de tabla, una prueba o una traducción cuentan.

## Implementación independiente

Escrita a partir de especificaciones públicas y manuales; no se ha copiado código fuente de terceros (véase `CLEANROOM.md`).

<!-- fff:quality:start -->
## Calidad y seguridad

**Lighthouse** (2026-12-18; v12.8.2; emulación móvil, servidor local sin compresión): rendimiento 97 · accesibilidad 100 · prácticas recomendadas 100 · SEO 92.

Las puntuaciones se midieron en un servidor local sin compresión; en otros servidores los resultados pueden variar.

**Página de calidad en vivo:** añada `?calitate` a la dirección de la página (o `#calitate` tras ella) para ver los círculos de puntuación, las comprobaciones de rendimiento medidas en su propio navegador y las comprobaciones de seguridad (HTTPS, Content-Security-Policy, cookies, hosts de terceros y más).

- **Content-Security-Policy:** la página declara una política estricta para los scripts, que no permite ni `unsafe-inline` ni `unsafe-eval`.
- **Sin conexiones externas declaradas:** la página no declara ningún host de salida (egress: none).
- **Notificación de vulnerabilidades:** véase `SECURITY.md`.
- **Actualizaciones de dependencias:** Dependabot está activado (`.github/dependabot.yml`).

Los detalles de las últimas comprobaciones (formato, linting, pruebas, auditoría de dependencias) están en el README principal.
<!-- fff:quality:end -->

## Licencia

Apache-2.0 — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Apoyo

Trade-free: sin rastreo ni publicidad. Si te resulta útil, puedes apoyar al autor: https://buymeacoffee.com/echo.of.the.strings
