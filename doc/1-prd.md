# PRD — TinkyNinja

**Nombre provisional:** TinkyNinja  
**Tipo:** Aplicación de escritorio para automatización de entradas de teclado y ratón.  
**Lenguaje:** Rust  
**Plataforma inicial:** Windows 10/11 (64 bits).  
**Objetivo:** Crear una alternativa ligera, moderna y funcional a TinyTask, incorporando un autoclicker configurable en la misma aplicación.

---

# 1. Visión del proyecto

Desarrollar una aplicación de escritorio que permita grabar, reproducir y automatizar acciones del ratón y teclado.

La aplicación tendrá dos funcionalidades principales:

1. **Macro Recorder:** Grabar movimientos del ratón, clics y pulsaciones de teclado para reproducirlos posteriormente.
2. **Autoclicker:** Automatizar clics del ratón con intervalos configurables, opciones de repetición y selección de botones.

Ambas funcionalidades deben estar integradas en una interfaz sencilla, rápida y minimalista.

La prioridad es conseguir una aplicación extremadamente ligera, con bajo consumo de CPU y RAM, sin procesos innecesarios en segundo plano.

# 2. Stack tecnológico

- Lenguaje principal: Rust.
- Interfaz gráfica: egui + eframe.
- API de Windows: windows-rs.
- Simulación de entradas: Windows SendInput.
- Captura de entradas: Windows Raw Input / mecanismos de hooks de Windows según corresponda.
- Serialización: serde + serde_json.
- Configuración: TOML.
- Sistema de compilación: Cargo.

Evitar Electron, Chromium y runtimes pesados.

La lógica de automatización debe estar desacoplada de la interfaz gráfica.

# 3. Funcionalidades principales

## 3.1. Macro Recorder

Permitir grabar las acciones del usuario y reproducirlas posteriormente.

### Grabación

Registrar:

- Movimiento del cursor.
- Clic izquierdo.
- Clic derecho.
- Clic central.
- Rueda del ratón (scroll arriba y abajo).
- Pulsación de teclas.
- Liberación de teclas.
- Intervalos temporales entre eventos.

Requisitos:

- Botón para iniciar grabación.
- Botón para detener grabación.
- Indicador visual de grabación activa.
- Captura de eventos con marcas de tiempo.
- Mantener el orden original de los eventos.
- Evitar registrar entradas sintéticas generadas por la propia aplicación cuando sea posible.
- No capturar entradas fuera de una sesión de grabación explícitamente iniciada.

### Reproducción

Permitir ejecutar una macro grabada.

Opciones:

- Reproducir una vez.
- Reproducir en bucle.
- Repetir una cantidad determinada de veces.
- Repetición infinita.
- Ajustar velocidad de reproducción.
- Detener reproducción inmediatamente.
- Pausar y reanudar.

La reproducción debe respetar los intervalos temporales originales.

### Gestión de macros

- Crear macros.
- Guardar macros.
- Cargar macros.
- Renombrar macros.
- Eliminar macros.
- Mostrar duración y cantidad de eventos.
- Guardar las macros en formato JSON propio.

Las macros deben poder utilizarse sin necesidad de volver a grabarlas.

## 3.2. Autoclicker

El autoclicker debe ser una funcionalidad independiente del sistema de macros.

### Configuración de clics

Permitir configurar:

- Botón izquierdo.
- Botón derecho.
- Botón central.

### Intervalo

Permitir definir:

- Horas.
- Minutos.
- Segundos.
- Milisegundos.

También incluir presets:

- 1 ms.
- 10 ms.
- 50 ms.
- 100 ms.
- 250 ms.
- 500 ms.
- 1 segundo.

El intervalo mínimo real dependerá de las limitaciones del sistema operativo y de la precisión del temporizador.

### Modo de ejecución

- Clic infinito hasta detener manualmente.
- Cantidad específica de clics.
- Detener después de un tiempo determinado.

### Posición del cursor

Ofrecer dos modalidades:

1. Posición actual: hacer clic donde se encuentra el cursor.
2. Posición fija: hacer clic repetidamente en una coordenada X/Y configurada.

Incluir una opción para capturar la posición actual del cursor.

### Tipo de clic

- Clic normal.
- Doble clic.
- Mantener presionado el botón durante un tiempo configurable, cuando sea compatible con el modo seleccionado.

### Controles

- Iniciar.
- Detener.
- Indicador de estado.
- Contador de clics realizados.
- Tiempo de ejecución.

## 3.3. Sistema de hotkeys globales

Permitir controlar la aplicación sin necesidad de abrir su ventana.

Hotkeys predeterminadas:

| Acción | Tecla |
|---|---|
| Iniciar/detener autoclicker | F6 |
| Iniciar grabación | F7 |
| Detener grabación | F8 |
| Reproducir macro | F9 |
| Detener reproducción | F10 |
| Pausar/reanudar | F11 |

Las combinaciones deben ser configurables.

Evitar conflictos con otras aplicaciones.

Incluir una tecla de emergencia configurable para detener inmediatamente todas las acciones automatizadas.

# 4. Interfaz gráfica

## Diseño

La interfaz debe ser minimalista, moderna y compacta.

Inspiración visual:
- TinyTask.
- AutoHotkey.
- PowerToys.
- Aplicaciones modernas de Windows.

### Ventana principal

Organización propuesta:

**Barra superior**
- Nombre de la aplicación.
- Indicador de estado.
- Acceso a configuración.

**Panel principal**
- Pestaña Macro Recorder.
- Pestaña Autoclicker.

**Panel inferior**
- Estado de ejecución.
- Atajos disponibles.
- Indicadores de actividad.

### Pestaña Macro Recorder

Controles visibles:

- Grabar.
- Detener.
- Reproducir.
- Pausar.
- Repeticiones.
- Velocidad.
- Guardar.
- Cargar.

### Pestaña Autoclicker

Controles visibles:

- Selector de botón.
- Configuración de intervalo.
- Modo de ejecución.
- Cantidad de clics.
- Posición del cursor.
- Iniciar.
- Detener.
- Contador de clics.

### Configuración

- Personalización de hotkeys.
- Inicio minimizado.
- Tema claro/oscuro.
- Carpeta de almacenamiento.
- Configuración de seguridad.
- Comportamiento al cerrar la ventana.

# 5. Arquitectura del proyecto

Arquitectura hexagonal (puertos y adaptadores). Las dependencias van siempre hacia dentro: `adapters` usa `application`, y esta usa `domain`.

- **domain:** tipos y reglas (macros, autoclicker, hotkeys, configuración). No conoce Windows, archivos ni interfaz.
- **application:** casos de uso y puertos, es decir, los traits que describen lo que necesita del exterior.
- **adapters:** implementación de los puertos (Windows y archivos) y la interfaz gráfica.
- **main.rs:** elige los adaptadores y los conecta.

Estructura:

```
tinkyninja/
├── Cargo.toml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── domain/
│   │   ├── clicker.rs
│   │   ├── hotkeys.rs
│   │   ├── input.rs
│   │   ├── macros.rs
│   │   ├── playback.rs
│   │   └── settings.rs
│   ├── application/
│   │   ├── ports.rs
│   │   ├── core.rs
│   │   ├── clicker.rs
│   │   ├── player.rs
│   │   └── control.rs
│   └── adapters/
│       ├── windows/   (captura, ratón, teclado, hotkeys)
│       ├── storage/   (macros en JSON, configuración en TOML)
│       └── ui/        (ventana y pestañas con egui)
└── tests/
```

La arquitectura debe mantener separadas la interfaz, la captura de eventos y la ejecución de automatizaciones.

# 6. Rendimiento

Objetivos:

- Bajo consumo de memoria.
- CPU prácticamente inactiva cuando no se está ejecutando ninguna automatización.
- No bloquear el hilo principal de la interfaz.
- Ejecutar grabación y reproducción en tareas independientes.
- Evitar bucles ocupados (busy waiting).
- Utilizar temporizadores y mecanismos de espera adecuados.
- Minimizar asignaciones innecesarias.
- Gestionar correctamente el cierre de hilos y tareas.

No sacrificar estabilidad para conseguir intervalos de clic artificialmente bajos.

# 7. Seguridad y estabilidad

- Detener automáticamente las automatizaciones al cerrar la aplicación.
- Implementar un mecanismo de parada de emergencia.
- Evitar que dos motores de automatización se ejecuten accidentalmente de forma simultánea.
- Validar los intervalos y cantidades de clics.
- No registrar entradas fuera de una sesión de grabación.
- No enviar información de entrada a Internet.
- No requerir permisos de administrador salvo que una funcionalidad específica lo justifique.
- Manejar errores de captura y reproducción sin bloquear la interfaz.

La aplicación no debe intentar evadir mecanismos anticheat ni restricciones de seguridad de otras aplicaciones.

# 8. Formato de almacenamiento

Utilizar JSON para almacenar macros.

Cada macro deberá incluir:

- Nombre.
- Versión del formato.
- Fecha de creación.
- Duración.
- Lista de eventos.

Cada evento deberá incluir:

- Tipo de evento.
- Datos específicos.
- Marca de tiempo relativa al inicio de la grabación.

El formato debe permitir futuras migraciones y compatibilidad entre versiones.

# 9. Roadmap de desarrollo

## Fase 1 — Fundamentos
- Crear proyecto Rust.
- Configurar egui.
- Construir ventana principal.
- Implementar arquitectura modular.
- Crear sistema de configuración.

## Fase 2 — Autoclicker
- Implementar simulación de clics.
- Configurar botones.
- Configurar intervalos.
- Implementar posición actual y fija.
- Implementar repeticiones.
- Implementar hotkeys.
- Implementar parada de emergencia.

## Fase 3 — Macro Recorder
- Capturar movimientos.
- Capturar clics.
- Capturar teclado.
- Guardar marcas de tiempo.
- Reproducir eventos.
- Implementar pausas y repeticiones.

## Fase 4 — Gestión de macros
- Guardar y cargar JSON.
- Crear biblioteca de macros.
- Renombrar y eliminar.
- Validar archivos.

## Fase 5 — Pulido
- Mejorar interfaz.
- Añadir configuración.
- Optimizar rendimiento.
- Pruebas de estabilidad.
- Generar ejecutable Windows.
- Crear instalador opcional.

# 10. Criterios de aceptación

El MVP se considerará funcional cuando:

1. Se pueda iniciar y detener el autoclicker mediante una hotkey global.
2. Se puedan configurar intervalos de clic.
3. Se pueda seleccionar el botón del ratón.
4. Se pueda seleccionar entre posición actual y posición fija.
5. Se puedan establecer cantidades de clics.
6. Se puedan grabar movimientos, clics, scroll y pulsaciones de teclado.
7. Se puedan reproducir las grabaciones respetando sus tiempos.
8. Se puedan repetir macros.
9. Se puedan guardar y cargar macros.
10. Se pueda detener cualquier automatización inmediatamente.
11. La interfaz siga respondiendo durante la ejecución.
12. La aplicación no genere actividad innecesaria cuando está inactiva.

# 11. Fuera del alcance del MVP

No implementar inicialmente:

- Editor visual avanzado de macros.
- Automatización mediante reconocimiento de imágenes.
- OCR.
- Automatización de ventanas específicas.
- Sistema de plugins.
- Sincronización en la nube.
- Grabación de pantalla.
- Editor de scripts.
- Sistema de condiciones y variables.

Estas funcionalidades podrán evaluarse en futuras versiones.

# 12. Filosofía del proyecto

La aplicación debe priorizar simplicidad, rendimiento y fiabilidad.

No añadir funcionalidades innecesarias.

Cada módulo debe tener una responsabilidad clara.

La interfaz debe permitir que un usuario nuevo entienda cómo utilizar el programa en pocos segundos.

El resultado debe sentirse como una herramienta pequeña, rápida y profesional, no como un software de automatización empresarial.