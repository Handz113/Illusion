# [Illusion]

> 🚧 **Estado:** En desarrollo inicial (Fase 0 — Laboratorio y validación técnica).

Aplicación local de escritorio construida en **Rust** y **Tauri** para transcribir grabaciones de guitarra y bajo a **tablaturas y partituras estándar sincronizadas con el audio**, gestionar el historial de tomas por instrumento y documentar los presets utilizados en cada grabación.

El proyecto nace como una herramienta personal y de aprendizaje profundo en Rust, diseñada desde su base de datos y arquitectura para evolucionar hacia un sistema colaborativo de versionado musical (*un "GitHub" para músicos*) que permita compartir piezas completas con una banda antes de llegar al ensayo.

---

## ¿Qué problema resuelve?

Al componer o ensayar en banda, el flujo actual suele fragmentarse en demasiadas herramientas:

* Se graban riffs sueltos que con el tiempo se olvida cómo tocar.
* Las transcripciones automáticas suelen ignorar la ergonomía del mástil (colocando la misma nota en trastes incoherentes).
* Se acumulan archivos desordenados (`Bass1.wav`, `Bass2_Final.wav`, `Bass2_Real.wav`) cuando un músico prueba distintas variaciones de una pista.
* Se pierden los ajustes y cadenas de efectos con los que se logró el tono original de una grabación.
* Al integrar a un colaborador nuevo, falta una referencia unificada donde pueda escuchar la pista y ver exactamente cómo tocarla.

Este proyecto busca unificar **audio, notación simbólica, historial de tomas y presets** en un solo flujo local, ligero y compatible con Linux.

---

## Características planeadas

### MVP (v0.1 — Flujo individual de riffs y pistas)
* **Captura e importación de audio:** Grabación directa desde interfaz de audio USB con metrónomo y soporte para importar archivos WAV/FLAC (enfoque inicial en guitarra y bajo).
* **Transcripción automática (Audio → Notas):** Inferencia local con modelos abiertos exportados a ONNX, sin depender de servicios en la nube.
* **Coherencia de digitación:** Algoritmo basado en programación dinámica (Viterbi) para mapear frecuencias a combinaciones ergonómicas de cuerda y traste según la afinación y la cercanía del riff.
* **Vista dual sincronizada:** Renderizado simultáneo de **tablatura y partitura estándar** a partir de una única fuente simbólica, sincronizada con la reproducción de audio.
* **Editor interactivo de corrección:** Ajustes rápidos para corregir errores de la IA (mover notas de cuerda/traste manteniendo la altura, ajustar duraciones y eliminar notas fantasma) con previsualización inmediata.
* **Historial de tomas por pista:** Reemplazo no destructivo de grabaciones manteniendo versiones anteriores asociadas a la misma pista.
* **Gestión de presets:** Ficha estructurada de tono por toma y soporte para parsear archivos de presets de pedaleras (comenzando por **Donner Arena 2000**) más registro manual.
* **Exportación para ensayos:** Paquete autocontenido (**PDF con tablatura + partitura y archivo de audio**) listo para compartir con colaboradores.

### Visión a futuro (Colaboración y multipista)
* **Modo Boceto vs. Modo Proyecto:** Captura libre con detección automática de tempo frente a proyectos multipista con compás y BPM maestros estrictos.
* **Técnicas expresivas:** Soporte de edición y notación para *bends*, *slides*, *hammer-ons*, *pull-offs* y *palm mutes*.
* **Multipista y servidor local "en rotación":** Reproducción sincronizada de varios instrumentos con selector de tomas activas y un servidor ligero para proyectos en curso que pueda archivarse/limpiarse al pasar a mezcla o masterización en un DAW externo.
* **Expansión de instrumentos:** Arquitectura preparada para incorporar batería y otros instrumentos en etapas posteriores.

---

## Arquitectura y Stack Técnico

| Capa | Tecnología | Responsabilidad |
| :--- | :--- | :--- |
| **Desktop Shell** | [Tauri v2](https://v2.tauri.app/) | Empaquetado nativo ligero; separa el núcleo en Rust de la interfaz web. |
| **Motor de Audio** | `cpal`, `hound`, `symphonia` | Grabación desde interfaz USB, metrónomo de baja latencia y lectura/escritura de audio en Rust. |
| **Inferencia IA** | Basic Pitch (ONNX) + `ort` | Transcripción polifónica local de audio a notas MIDI directo desde Rust. |
| **Motor de Tablatura** | Rust puro (cuantización + Viterbi) | Alineación rítmica al BPM/compás y cálculo ergonómico de cuerda/traste. |
| **Parsers de Presets** | `trait PresetParser` (`serde` / `nom`) | Decodificación determinista de archivos de pedaleras a un esquema JSON unificado. |
| **Interfaz y Notación** | TypeScript, React y [alphaTab](https://www.alphatab.net/) | Visualización dual (tab + partitura), cursor sincronizado y editor interactivo. |
| **Persistencia Local** | SQLite (`sqlx`/`rusqlite`) + Blobs SHA-256 | Metadatos relacionales y almacenamiento de audio direccionado por contenido (base para versionado tipo Git). |

---

## Modelo de Datos Base

La estructura local está diseñada alrededor de cuatro entidades centrales para facilitar la evolución hacia multipista y sincronización:

* **`Project`**: Metadatos de la canción o riff, BPM maestro, compás y modo (`Boceto` / `Proyecto`).
* **`Track`**: Instrumento dentro del proyecto (ej. Guitarra Principal, Bajo) y su afinación.
* **`Take`**: Unidad de versionado dentro de una pista (`parent_take_id`, marca de tiempo y notas de cambio). Vincula:
  * Audio procesado (`wet`) y, opcionalmente, señal limpia (`dry_di`) para transcripción.
  * Representación simbólica única (compilable a AlphaTex).
  * Ficha de `Preset` y archivo original adjunto.
* **`ExportBundle`**: Empaquetado reproducible de PDF + audio de una toma o mezcla.

---

## Roadmap

### Fase 0 — Laboratorio y validación de riesgos
- [ ] Evaluar precisión de Basic Pitch con riffs reales grabados desde la Arena 2000 (limpio, overdrive y distorsión).
- [ ] Analizar el formato de archivos de preset exportados desde la Arena 2000 (texto estructurado vs. binario).
- [ ] Definir el esquema JSON interno para la fuente simbólica única y las fichas de preset.

### Fase 1 — Núcleo en Rust (Librería + CLI)
- [ ] Configurar el *workspace* de Rust.
- [ ] Implementar carga de audio e inferencia ONNX con `ort`.
- [ ] Implementar cuantización básica por BPM/compás.
- [ ] Implementar algoritmo de coherencia de trastes (Viterbi) para guitarra y bajo con salida en AlphaTex.

### Fase 2 — Aplicación de escritorio (Tauri + alphaTab)
- [ ] Integrar grabación con metrónomo y reproducción sincronizada con el cursor de `alphaTab`.
- [ ] Implementar persistencia local en SQLite y almacenamiento de audios por hash SHA-256.
- [ ] Construir el editor interactivo básico (cambio de cuerda/traste, borrado de notas fantasma, ajuste de duración) y el historial de tomas por pista.

### Fase 3 — Presets y Exportación
- [ ] Implementar `Arena2000Parser` y gestor manual de presets vinculados a cada toma.
- [ ] Implementar exportación de paquetes **PDF (tablatura + partitura) + audio**.

### Fase 4 — Multipista y colaboración local
- [ ] Reproducción multipista sincronizada con cambio de tomas activas por instrumento.
- [ ] Soporte para técnicas expresivas (*bends*, *slides*, *hammer-ons*, *palm mutes*).
- [ ] Servidor local "en rotación" para compartir proyectos activos con la banda y archivar/liberar espacio al finalizar.

---

## Desarrollo local

> *(Sección en construcción — se documentarán los comandos de compilación y pruebas conforme avance la Fase 0 y Fase 1).*

```bash
# Clonar el repositorio
git clone [https://github.com/](https://github.com/)<tu-usuario>/<nombre-del-repo>.git
cd <nombre-del-repo>
```

---

## Licencia

Por definir (ej. MIT / Apache-2.0).
