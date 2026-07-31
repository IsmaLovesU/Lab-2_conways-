# Conway's Game of Life

Implementación de El Juego de la Vida de Conway en Rust, usando [raylib](https://www.raylib.com/) (vía [raylib-rs](https://github.com/raylib-rs/raylib-rs)) para renderizar un framebuffer propio en tiempo real.

![Demo](assets/demo.gif)

## Arquitectura

El renderizado se basa en dos primitivas del framebuffer (`src/framebuffer.rs`):

- `point(x, y, color)`: pinta una celda del framebuffer.
- `get_color(x, y)`: lee el color actual de una celda.

Todo el algoritmo de Conway (`src/life.rs`) está construido **únicamente** sobre estas dos funciones: para calcular la siguiente generación, se lee el estado de cada celda y sus 8 vecinas con `get_color`, y se escribe el nuevo estado con `point`. La lectura de vecinos de toda la generación se completa antes de escribir ningún cambio, así que nunca se mezclan celdas viejas con celdas ya actualizadas.

Como cada celda (viva o muerta) se reescribe explícitamente en cada turno, el framebuffer nunca se limpia entre frames — la propia lógica del juego se encarga de "borrar" las células que mueren.

El framebuffer lógico del juego es de **100x100** celdas y se dibuja escalado a una ventana de **800x800** píxeles (factor de escala configurable en `SCALE` dentro de `src/main.rs`).

### Bordes

Las celdas fuera del framebuffer se consideran muertas (borde muerto, no hay wrap-around). Las naves que llegan a una orilla simplemente desaparecen del tablero.

## Patrón inicial

El patrón inicial (`patterns::initial_state()` en `src/patterns.rs`) combina 15 organismos clásicos distribuidos por todo el tablero de 100x100:

- **Still lifes:** Block, Beehive, Loaf, Boat, Tub (dos veces cada uno).
- **Osciladores:** Blinker, Toad, Beacon, Pulsar (periodo 3), Pentadecathlon (periodo 15).
- **Spaceships:** Glider, Lightweight (LWSS), Middleweight (MWSS) y Heavyweight (HWSS) spaceship, formando un escuadrón que cruza el tablero.
- **Gun:** Gosper Glider Gun, disparando un glider nuevo cada 30 generaciones desde la esquina superior izquierda.

Cada patrón (excepto los más triviales) fue verificado con una simulación independiente antes de escribirse en el código, confirmando su periodo y desplazamiento por generación.

## Cómo correrlo

```sh
cargo run --release --bin conway
```

Abre una ventana con la simulación corriendo en tiempo real (10 generaciones por segundo). El contador de generación se muestra en la esquina superior izquierda.

### Generar el GIF de forma headless

`src/record.rs` corre la misma simulación sin abrir ventana y exporta los frames directamente a un GIF (usado para generar `assets/demo.gif`):

```sh
cargo run --release --bin record -- assets/demo.gif
```

## Reglas implementadas

1. Una célula viva con menos de dos vecinas vivas muere (subpoblación).
2. Una célula viva con dos o tres vecinas vivas sobrevive.
3. Una célula viva con más de tres vecinas vivas muere (sobrepoblación).
4. Una célula muerta con exactamente tres vecinas vivas nace (reproducción).
